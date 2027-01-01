//! Lithoria — client réseau du jeu (connexion au serveur, état reçu, actions).
//!
//! Le client se connecte au serveur, envoie `Rejoindre`, puis lit les messages
//! du serveur dans un fil séparé. La boucle de jeu consulte `mettre_a_jour()`
//! à chaque image (sans bloquer) : l'état affiché vient toujours du serveur.

use crate::reseau::{
    Action, EtatPartie, MessageClient, MessageServeur, ecrire_message, lire_message,
};
use std::io::BufReader;
use std::net::{Shutdown, TcpStream};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver};
use std::thread;

/// Client connecté à un serveur de combat.
pub struct ClientReseau {
    /// Flux d'écriture vers le serveur.
    flux: TcpStream,
    /// Messages reçus du serveur (remplis par le fil de lecture).
    reception: Receiver<MessageServeur>,
    /// Vrai quand le fil de lecture s'est arrêté (serveur fermé).
    deconnecte: Arc<AtomicBool>,
    /// Identifiant attribué par le serveur.
    pub mon_id: Option<u32>,
    /// Dernier état complet reçu du serveur.
    pub etat: Option<EtatPartie>,
    /// Dernier refus reçu du serveur (effacé au message suivant).
    pub refus: Option<String>,
    /// Faux quand la connexion est fermée.
    pub connecte: bool,
    /// Messages de chat reçus du serveur : (canal, expediteur, texte, seq).
    pub chat_recus: Vec<(String, String, String, u64)>,
}

impl ClientReseau {
    /// Se connecte à `adresse` (ex. « 127.0.0.1:7878 ») et demande à entrer
    /// dans le salon sous le nom `nom`.
    pub fn connecter(adresse: &str, nom: &str) -> std::io::Result<ClientReseau> {
        let mut flux = TcpStream::connect(adresse)?;
        flux.set_nodelay(true)?;
        ecrire_message(
            &mut flux,
            &MessageClient::Rejoindre {
                nom: nom.to_string(),
            },
        )?;

        let flux_lecture = flux.try_clone()?;
        let (envoi, reception) = mpsc::channel();
        let deconnecte = Arc::new(AtomicBool::new(false));
        let drapeau = Arc::clone(&deconnecte);
        thread::spawn(move || {
            let mut lecture = BufReader::new(flux_lecture);
            // S'arrête quand le serveur ferme la connexion ou si le client est parti.
            while let Ok(Some(message)) = lire_message::<_, MessageServeur>(&mut lecture) {
                if envoi.send(message).is_err() {
                    break;
                }
            }
            drapeau.store(true, Ordering::SeqCst);
        });

        Ok(ClientReseau {
            flux,
            reception,
            deconnecte,
            mon_id: None,
            etat: None,
            refus: None,
            connecte: true,
            chat_recus: Vec::new(),
        })
    }

    /// Lit tous les messages arrivés et met à jour l'état local.
    pub fn mettre_a_jour(&mut self) {
        while let Ok(message) = self.reception.try_recv() {
            match message {
                MessageServeur::Bienvenue { id } => {
                    self.mon_id = Some(id);
                    self.refus = None;
                }
                MessageServeur::Refus { raison } => self.refus = Some(raison),
                MessageServeur::Etat(etat) => {
                    self.etat = Some(etat);
                    self.refus = None;
                }
                MessageServeur::Chat {
                    canal,
                    expediteur,
                    texte,
                    seq,
                } => {
                    self.chat_recus.push((canal, expediteur, texte, seq));
                }
            }
        }
        // Le fil de lecture s'arrête quand le serveur ferme la connexion.
        if self.deconnecte.load(Ordering::SeqCst) {
            self.connecte = false;
        }
    }

    /// Envoie un message de chat au serveur.
    pub fn envoyer_chat(&mut self, canal: &str, texte: &str) -> std::io::Result<()> {
        if !self.connecte {
            return Err(std::io::Error::new(
                std::io::ErrorKind::NotConnected,
                "Connexion fermée.",
            ));
        }
        ecrire_message(
            &mut self.flux,
            &MessageClient::Chat {
                canal: canal.to_string(),
                texte: texte.to_string(),
            },
        )
    }

    /// Envoie une action au serveur (le serveur décide si elle est valide).
    pub fn envoyer(&mut self, action: Action) -> std::io::Result<()> {
        if !self.connecte {
            return Err(std::io::Error::new(
                std::io::ErrorKind::NotConnected,
                "Connexion fermée.",
            ));
        }
        ecrire_message(&mut self.flux, &MessageClient::Action(action))
    }

    /// Vrai si c'est mon tour de jouer (combat en cours et `id_actif` = moi).
    pub fn est_mon_tour(&self) -> bool {
        match (&self.etat, self.mon_id) {
            (Some(etat), Some(id)) => !etat.termine && etat.id_actif == Some(id),
            _ => false,
        }
    }

    /// Ferme la connexion au serveur.
    pub fn quitter(&mut self) {
        self.connecte = false;
        let _ = self.flux.shutdown(Shutdown::Both);
    }
}

// ============================================================
//  TESTS (deux vrais clients réseau contre un vrai serveur)
// ============================================================
#[cfg(all(test, feature = "server"))]
mod tests {
    use super::*;
    use crate::serveur;
    use std::net::TcpListener;
    use std::time::{Duration, Instant};

    /// Attend qu'une condition soit vraie sur le client (max 5 s).
    fn attendre<F: Fn(&ClientReseau) -> bool>(client: &mut ClientReseau, condition: F) {
        let debut = Instant::now();
        while debut.elapsed() < Duration::from_secs(5) {
            client.mettre_a_jour();
            if condition(client) {
                return;
            }
            thread::sleep(Duration::from_millis(5));
        }
        panic!("délai dépassé");
    }

    #[test]
    fn deux_clients_voient_le_meme_etat_et_agissent() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let adresse = listener.local_addr().unwrap().to_string();
        thread::spawn(move || {
            let _ = serveur::servir(listener);
        });

        // Premier joueur : reçu, salon en attente.
        let mut alice = ClientReseau::connecter(&adresse, "Joueur").unwrap();
        attendre(&mut alice, |c| {
            c.mon_id == Some(1) && c.etat.as_ref().is_some_and(|e| e.en_attente)
        });

        // Deuxième joueur : le combat démarre.
        let mut bob = ClientReseau::connecter(&adresse, "Joueur").unwrap();
        attendre(&mut bob, |c| {
            c.mon_id == Some(2) && c.etat.as_ref().is_some_and(|e| !e.en_attente)
        });
        attendre(&mut alice, |c| {
            c.etat.as_ref().is_some_and(|e| !e.en_attente)
        });
        attendre(&mut alice, |c| c.est_mon_tour());
        assert!(!bob.est_mon_tour());

        // Déplacement d'Alice : les deux clients voient la nouvelle case.
        alice.envoyer(Action::Deplacer { x: 1, y: 0 }).unwrap();
        let a_bouge = |c: &ClientReseau| {
            c.etat
                .as_ref()
                .and_then(|e| e.combattants.first())
                .is_some_and(|p| p.x == 1 && p.y == 0)
        };
        attendre(&mut alice, a_bouge);
        attendre(&mut bob, a_bouge);

        // Sort d'Alice sur Bob (4,0) : Bob perd 12 PV chez les deux clients.
        alice.envoyer(Action::Sort { x: 4, y: 0 }).unwrap();
        let bob_touche = |c: &ClientReseau| {
            c.etat
                .as_ref()
                .and_then(|e| e.combattants.get(1))
                .is_some_and(|p| p.pv == p.pv_max - 9)
        };
        attendre(&mut bob, bob_touche);
        attendre(&mut alice, bob_touche);

        // Bob joue hors de son tour : refus clair, état inchangé.
        bob.envoyer(Action::FinDeTour).unwrap();
        attendre(&mut bob, |c| {
            c.refus.as_deref() == Some("Ce n'est pas ton tour.")
        });

        // Fin de tour d'Alice : la main passe à Bob chez les deux clients.
        alice.envoyer(Action::FinDeTour).unwrap();
        attendre(&mut bob, |c| {
            c.etat.as_ref().is_some_and(|e| e.id_actif == Some(2))
        });
        attendre(&mut alice, |c| {
            c.etat.as_ref().is_some_and(|e| e.id_actif == Some(2))
        });
        assert!(bob.est_mon_tour());

        // Bob déconnecté : Alice reçoit l'état « adversaire parti ».
        bob.quitter();
        attendre(&mut alice, |c| {
            c.etat
                .as_ref()
                .is_some_and(|e| e.termine && e.gagnant == Some(1))
        });
    }

    #[test]
    fn revanche_acceptee_par_les_deux_clients() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let adresse = listener.local_addr().unwrap().to_string();
        thread::spawn(move || {
            let _ = serveur::servir(listener);
        });

        let mut alice = ClientReseau::connecter(&adresse, "Joueur").unwrap();
        attendre(&mut alice, |c| c.mon_id == Some(1));
        let mut bob = ClientReseau::connecter(&adresse, "Joueur").unwrap();
        attendre(&mut bob, |c| c.mon_id == Some(2));
        attendre(&mut alice, |c| c.est_mon_tour());

        // Alice tire tant qu'elle a des PA, puis les deux passent leur tour,
        // jusqu'à ce que Bob tombe à 0 PV.
        let debut = Instant::now();
        while !alice.etat.as_ref().unwrap().termine {
            assert!(debut.elapsed() < Duration::from_secs(5), "combat trop long");
            attendre(&mut alice, |c| c.est_mon_tour());
            loop {
                let pa = alice
                    .etat
                    .as_ref()
                    .and_then(|e| e.combattants.first())
                    .map(|p| p.pa)
                    .unwrap_or(0);
                if pa < 3 {
                    break;
                }
                alice.envoyer(Action::Sort { x: 4, y: 0 }).unwrap();
                let avant = pa;
                attendre(&mut alice, |c| {
                    c.etat
                        .as_ref()
                        .and_then(|e| e.combattants.first())
                        .is_some_and(|p| p.pa < avant)
                        || c.etat.as_ref().is_some_and(|e| e.termine)
                });
                if alice.etat.as_ref().unwrap().termine {
                    break;
                }
            }
            if alice.etat.as_ref().unwrap().termine {
                break;
            }
            alice.envoyer(Action::FinDeTour).unwrap();
            attendre(&mut bob, |c| c.est_mon_tour());
            bob.envoyer(Action::FinDeTour).unwrap();
            attendre(&mut alice, |c| c.est_mon_tour());
        }
        attendre(&mut bob, |c| c.etat.as_ref().is_some_and(|e| e.termine));

        // Alice seule demande la revanche : le combat reste terminé.
        let nom = alice
            .etat
            .as_ref()
            .map(|e| e.combattants[0].nom.clone())
            .unwrap_or_default();
        alice.envoyer(Action::Revanche).unwrap();
        let attente_message = format!("{} demande une revanche. R = accepter.", nom);
        attendre(&mut bob, |c| {
            c.etat
                .as_ref()
                .is_some_and(|e| e.message == attente_message)
        });
        assert!(bob.etat.as_ref().unwrap().termine);

        // Bob accepte : nouvelle partie, les deux clients voient la remise à zéro.
        bob.envoyer(Action::Revanche).unwrap();
        let relance = |c: &ClientReseau| {
            c.etat.as_ref().is_some_and(|e| {
                !e.termine
                    && e.tour == 1
                    && e.gagnant.is_none()
                    && e.combattants.len() == 2
                    && e.combattants.iter().all(|p| p.pv == p.pv_max)
            })
        };
        attendre(&mut alice, relance);
        attendre(&mut bob, relance);
        let etat = alice.etat.as_ref().unwrap();
        // Les deux joueurs ont un nom distinct, et le perdant ouvre la revanche.
        assert_eq!(etat.combattants[0].nom, "Joueur");
        assert_eq!(etat.combattants[1].nom, "Joueur 2");
        assert_eq!(etat.id_actif, Some(2));
        assert_eq!(etat.message, "Revanche ! Au tour de Joueur 2.");
        assert_eq!((etat.combattants[1].x, etat.combattants[1].y), (4, 0));
        assert!(bob.est_mon_tour());
        assert!(!alice.est_mon_tour());
    }
}
