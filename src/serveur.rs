//! Lithoria — serveur autoritaire du multijoueur (TCP, messages JSON par ligne).
//!
//! Un seul salon pour l'instant : les deux premiers joueurs qui rejoignent
//! s'affrontent, les suivants sont refusés. Le serveur valide chaque action
//! et diffuse le même état à tous les clients.

use crate::reseau::{
    EtatPartie, MessageClient, MessageServeur, Salon, ecrire_message, lire_message,
};
use std::io::BufReader;
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::thread;

/// Adresse d'écoute par défaut (réseau local uniquement).
pub const ADRESSE_DEFAUT: &str = "127.0.0.1:7878";

/// Verrouille un mutex en récupérant le verrou empoisonné plutôt que de paniquer.
fn deverrouiller<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

struct Partage {
    salon: Mutex<Salon>,
    clients: Mutex<Vec<(u32, TcpStream)>>,
    chat_seq: Mutex<u64>,
}

/// Démarre le serveur sur `adresse` (ex. « 127.0.0.1:7878 ») et bloque.
pub fn lancer(adresse: &str) -> std::io::Result<()> {
    let listener = TcpListener::bind(adresse)?;
    println!("Serveur Lithoria à l'écoute sur {}", listener.local_addr()?);
    servir(listener)
}

/// Boucle d'acceptation des connexions (une partie = un salon).
pub fn servir(listener: TcpListener) -> std::io::Result<()> {
    let partage = Arc::new(Partage {
        salon: Mutex::new(Salon::nouvelle()),
        clients: Mutex::new(Vec::new()),
        chat_seq: Mutex::new(0),
    });

    for flux in listener.incoming() {
        match flux {
            Ok(flux) => {
                let partage = Arc::clone(&partage);
                thread::spawn(move || gerer_client(flux, partage));
            }
            Err(e) => eprintln!("Connexion refusée : {}", e),
        }
    }
    Ok(())
}

/// Envoie un message à un seul client.
fn envoyer_a(partage: &Partage, id: u32, message: &MessageServeur) {
    let mut clients = deverrouiller(&partage.clients);
    if let Some((_, flux)) = clients.iter_mut().find(|(cid, _)| *cid == id)
        && ecrire_message(flux, message).is_err()
    {
        clients.retain(|(cid, _)| *cid != id);
    }
}

/// Envoie l'état courant du salon à tous les clients connectés.
fn diffuser(partage: &Partage) {
    let etat: EtatPartie = deverrouiller(&partage.salon).etat();
    let message = MessageServeur::Etat(etat);
    let mut clients = deverrouiller(&partage.clients);
    clients.retain_mut(|(_, flux)| ecrire_message(flux, &message).is_ok());
}

/// Diffuse un message de chat à tous les clients connectés.
fn diffuser_chat(partage: &Partage, canal: &str, expediteur: &str, texte: &str) {
    let mut seq = deverrouiller(&partage.chat_seq);
    *seq += 1;
    let seq = *seq;
    let message = MessageServeur::Chat {
        canal: canal.to_string(),
        expediteur: expediteur.to_string(),
        texte: texte.to_string(),
        seq,
    };
    let mut clients = deverrouiller(&partage.clients);
    clients.retain_mut(|(_, flux)| ecrire_message(flux, &message).is_ok());
}

fn gerer_client(flux: TcpStream, partage: Arc<Partage>) {
    let Ok(mut ecriture) = flux.try_clone() else {
        return;
    };
    let mut lecture = BufReader::new(flux);
    let mut mon_id: Option<u32> = None;

    loop {
        let message = match lire_message::<_, MessageClient>(&mut lecture) {
            Ok(Some(m)) => m,
            Ok(None) => break,
            Err(e) => {
                eprintln!("Message invalide : {}", e);
                break;
            }
        };
        match message {
            MessageClient::Rejoindre { nom } => {
                if mon_id.is_some() {
                    let refus = MessageServeur::Refus {
                        raison: "Tu as déjà rejoint le salon.".to_string(),
                    };
                    let _ = ecrire_message(&mut ecriture, &refus);
                    continue;
                }
                let resultat = deverrouiller(&partage.salon).ajouter_joueur(nom);
                match resultat {
                    Ok(id) => {
                        mon_id = Some(id);
                        if let Ok(clone) = ecriture.try_clone() {
                            deverrouiller(&partage.clients).push((id, clone));
                        }
                        envoyer_a(&partage, id, &MessageServeur::Bienvenue { id });
                        diffuser(&partage);
                    }
                    Err(raison) => {
                        let refus = MessageServeur::Refus { raison };
                        let _ = ecrire_message(&mut ecriture, &refus);
                        break;
                    }
                }
            }
            MessageClient::Action(action) => {
                let Some(id) = mon_id else {
                    let refus = MessageServeur::Refus {
                        raison: "Rejoins le salon d'abord.".to_string(),
                    };
                    let _ = ecrire_message(&mut ecriture, &refus);
                    continue;
                };
                let resultat = match action.vers_commande() {
                    Some(commande) => {
                        deverrouiller(&partage.salon).appliquer_commande(id, commande)
                    }
                    None => deverrouiller(&partage.salon).appliquer(id, action),
                };
                match resultat {
                    Ok(()) => diffuser(&partage),
                    Err(raison) => {
                        envoyer_a(&partage, id, &MessageServeur::Refus { raison });
                    }
                }
            }
            MessageClient::Chat { canal, texte } => {
                let Some(id) = mon_id else {
                    let refus = MessageServeur::Refus {
                        raison: "Rejoins le salon d'abord.".to_string(),
                    };
                    let _ = ecrire_message(&mut ecriture, &refus);
                    continue;
                };
                if texte.trim().is_empty() {
                    continue;
                }
                // Seuls les canaux Global et Map sont diffusés en multijoueur.
                if canal != "Global" && canal != "Map" {
                    continue;
                }
                let expediteur = deverrouiller(&partage.salon)
                    .combattants
                    .iter()
                    .find(|c| c.id == id)
                    .map(|c| c.nom.clone())
                    .unwrap_or_else(|| format!("Joueur {}", id));
                diffuser_chat(&partage, &canal, &expediteur, &texte);
            }
        }
    }

    // Déconnexion : on retire le joueur et on prévient les autres.
    if let Some(id) = mon_id {
        deverrouiller(&partage.clients).retain(|(cid, _)| *cid != id);
        deverrouiller(&partage.salon).abandonner(id);
        diffuser(&partage);
    }
}

// ============================================================
//  TEST DE BOUT EN BOUT (deux vrais clients TCP)
// ============================================================
#[cfg(test)]
mod tests {
    use super::*;
    use crate::Position;
    use crate::reseau::Action;
    use crate::sim::Commande;
    use std::time::Duration;

    fn connecter(adresse: &str) -> (TcpStream, BufReader<TcpStream>) {
        let flux = TcpStream::connect(adresse).unwrap();
        flux.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
        let lecture = BufReader::new(flux.try_clone().unwrap());
        (flux, lecture)
    }

    fn lire(lecture: &mut BufReader<TcpStream>) -> MessageServeur {
        lire_message(lecture).unwrap().expect("message du serveur")
    }

    fn lire_etat(lecture: &mut BufReader<TcpStream>) -> EtatPartie {
        match lire(lecture) {
            MessageServeur::Etat(e) => e,
            autre => panic!("état attendu, reçu {:?}", autre),
        }
    }

    #[test]
    fn deux_clients_jouent_et_restent_synchronises() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let adresse = listener.local_addr().unwrap().to_string();
        thread::spawn(move || {
            let _ = servir(listener);
        });

        // Alice rejoint : le salon attend encore un adversaire.
        let (mut c1, mut l1) = connecter(&adresse);
        ecrire_message(
            &mut c1,
            &MessageClient::Rejoindre {
                nom: "Alice".to_string(),
            },
        )
        .unwrap();
        assert_eq!(lire(&mut l1), MessageServeur::Bienvenue { id: 1 });
        let etat = lire_etat(&mut l1);
        assert!(etat.en_attente);
        assert_eq!(etat.combattants.len(), 1);

        // Bob rejoint : le combat démarre, les deux reçoivent le même état.
        let (mut c2, mut l2) = connecter(&adresse);
        ecrire_message(
            &mut c2,
            &MessageClient::Rejoindre {
                nom: "Bob".to_string(),
            },
        )
        .unwrap();
        assert_eq!(lire(&mut l2), MessageServeur::Bienvenue { id: 2 });
        let etat_alice = lire_etat(&mut l1);
        let etat_bob = lire_etat(&mut l2);
        assert_eq!(etat_alice, etat_bob);
        assert!(!etat_alice.en_attente);
        assert_eq!(etat_alice.id_actif, Some(1));
        assert_eq!(etat_alice.tour, 1);

        // Bob essaie de jouer hors de son tour : refus, rien ne change.
        ecrire_message(&mut c2, &MessageClient::Action(Action::FinDeTour)).unwrap();
        match lire(&mut l2) {
            MessageServeur::Refus { raison } => assert_eq!(raison, "Ce n'est pas ton tour."),
            autre => panic!("refus attendu, reçu {:?}", autre),
        }

        // Alice se déplace : les deux clients voient la même chose.
        ecrire_message(
            &mut c1,
            &MessageClient::Action(Action::Deplacer { x: 1, y: 0 }),
        )
        .unwrap();
        let etat_alice = lire_etat(&mut l1);
        let etat_bob = lire_etat(&mut l2);
        assert_eq!(etat_alice, etat_bob);
        assert_eq!(
            (etat_alice.combattants[0].x, etat_alice.combattants[0].y),
            (1, 0)
        );

        // Alice lance son sort sur Bob en (4,0).
        ecrire_message(&mut c1, &MessageClient::Action(Action::Sort { x: 4, y: 0 })).unwrap();
        let etat_alice = lire_etat(&mut l1);
        let etat_bob = lire_etat(&mut l2);
        assert_eq!(etat_alice, etat_bob);
        assert_eq!(
            etat_bob.combattants[1].pv,
            etat_bob.combattants[1].pv_max - 9
        );

        // Fin de tour : la main passe à Bob, puis revient à Alice au tour 2.
        ecrire_message(&mut c1, &MessageClient::Action(Action::FinDeTour)).unwrap();
        let etat_alice = lire_etat(&mut l1);
        let etat_bob = lire_etat(&mut l2);
        assert_eq!(etat_alice, etat_bob);
        assert_eq!(etat_alice.id_actif, Some(2));

        ecrire_message(&mut c2, &MessageClient::Action(Action::FinDeTour)).unwrap();
        let etat_alice = lire_etat(&mut l1);
        let etat_bob = lire_etat(&mut l2);
        assert_eq!(etat_alice, etat_bob);
        assert_eq!(etat_alice.id_actif, Some(1));
        assert_eq!(etat_alice.tour, 2);

        // Un troisième joueur est refusé.
        let (mut c3, mut l3) = connecter(&adresse);
        ecrire_message(
            &mut c3,
            &MessageClient::Rejoindre {
                nom: "Carla".to_string(),
            },
        )
        .unwrap();
        match lire(&mut l3) {
            MessageServeur::Refus { raison } => assert!(raison.starts_with("Salon complet")),
            autre => panic!("refus attendu, reçu {:?}", autre),
        }
    }

    #[test]
    fn commande_aller_retour_serveur() {
        // Aller-retour JSON d'une commande partagée (LancerSort).
        let commande = Commande::LancerSort(Position::nouveau(4, 0));
        let texte = serde_json::to_string(&commande).unwrap();
        let relue: Commande = serde_json::from_str(&texte).unwrap();
        assert_eq!(commande, relue);
        // Le serveur convertit l'action réseau en commande partagée.
        assert_eq!(
            Action::Sort { x: 4, y: 0 }.vers_commande(),
            Some(commande.clone())
        );
        assert_eq!(
            Action::Deplacer { x: 1, y: 0 }.vers_commande(),
            Some(Commande::Deplacer(Position::nouveau(1, 0)))
        );
        assert_eq!(Action::FinDeTour.vers_commande(), Some(Commande::FinDeTour));
        assert_eq!(Action::Revanche.vers_commande(), None);

        // Aller-retour complet par TCP : le client envoie une action, le
        // serveur la traite via Commande et diffuse l'état à jour.
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let adresse = listener.local_addr().unwrap().to_string();
        thread::spawn(move || {
            let _ = servir(listener);
        });
        let (mut c1, mut l1) = connecter(&adresse);
        ecrire_message(
            &mut c1,
            &MessageClient::Rejoindre {
                nom: "Alice".to_string(),
            },
        )
        .unwrap();
        let _ = lire(&mut l1);
        let _ = lire(&mut l1);
        let (mut c2, mut l2) = connecter(&adresse);
        ecrire_message(
            &mut c2,
            &MessageClient::Rejoindre {
                nom: "Bob".to_string(),
            },
        )
        .unwrap();
        let _ = lire(&mut l2);
        let _ = lire_etat(&mut l1);
        let _ = lire_etat(&mut l2);
        ecrire_message(&mut c1, &MessageClient::Action(Action::Sort { x: 4, y: 0 })).unwrap();
        let etat_alice = lire_etat(&mut l1);
        let etat_bob = lire_etat(&mut l2);
        assert_eq!(etat_alice, etat_bob);
        assert_eq!(
            etat_bob.combattants[1].pv,
            etat_bob.combattants[1].pv_max - 9
        );
    }
}
