//! Lithoria — serveur autoritaire (TCP, messages JSON par ligne).
//!
//! Le serveur instancie et pilote un `SimState` (héros, carte, exploration,
//! combats contre monstres, XP, butin). Il applique les `Commande` reçues avec
//! `SimState::appliquer` et diffuse l'instantané de l'état (`EtatSim`) à tous
//! les clients connectés. Les refus sont renvoyés au seul demandeur.

use crate::cartes::{CARTE_DEPART, charger_map};
use crate::personnage::Heros;
use crate::reseau::{
    EtatSim, LONGUEUR_MAX_CHAT, LONGUEUR_MAX_NOM, MessageClient, MessageServeur,
    TAILLE_MAX_MESSAGE_CLIENT, assainir_texte, ecrire_message, lire_message_borne,
};
use crate::sim::{PersistanceFichier, PersistanceHeros, SimState};
use crate::{Grille, TypeCase};
use std::io::BufReader;
use std::net::{TcpListener, TcpStream};
use std::path::Path;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::thread;
use std::time::Duration;

/// Adresse d'écoute par défaut (réseau local uniquement).
pub const ADRESSE_DEFAUT: &str = crate::reseau::ADRESSE_LOCALE;

/// Fichier de sauvegarde dédié au serveur (séparé de la sauvegarde du client).
pub const CHEMIN_SAUVEGARDE_SERVEUR: &str = if cfg!(feature = "dev") {
    "sauvegarde_serveur_dev.json"
} else {
    "sauvegarde_serveur.json"
};

/// Verrouille un mutex en récupérant le verrou empoisonné plutôt que de paniquer.
fn deverrouiller<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// Un client connecté au serveur.
struct ClientConnecte {
    id: u32,
    nom: String,
    flux: TcpStream,
}

struct Partage {
    sim: Mutex<SimState>,
    clients: Mutex<Vec<ClientConnecte>>,
    chat_seq: Mutex<u64>,
    prochain_id: AtomicU32,
}

/// Construit l'état de jeu du serveur : carte de départ, héros rechargé depuis
/// `CHEMIN_SAUVEGARDE_SERVEUR` et sauvegarde disque dans ce même fichier.
pub fn sim_serveur() -> Result<SimState, String> {
    sim_serveur_depuis(CHEMIN_SAUVEGARDE_SERVEUR)
}

fn sim_serveur_depuis(chemin: &str) -> Result<SimState, String> {
    // Seul un fichier absent donne un héros neuf : une sauvegarde illisible
    // ne doit jamais être écrasée à la victoire suivante.
    let heros = match Path::new(chemin).try_exists() {
        Ok(false) => Heros::nouveau_joueur(),
        _ => Heros::charger(chemin)
            .map_err(|e| format!("Sauvegarde « {} » illisible. {}", chemin, e))?,
    };
    Ok(construire_sim(
        heros,
        Box::new(PersistanceFichier::nouveau(chemin)),
    ))
}

/// Construit l'état de jeu du serveur avec un héros neuf et une persistance
/// donnée (les tests passent `PersistanceMemoire` pour éviter le disque).
pub fn sim_serveur_avec_persistance(persistance: Box<dyn PersistanceHeros>) -> SimState {
    construire_sim(Heros::par_defaut(), persistance)
}

fn construire_sim(heros: Heros, persistance: Box<dyn PersistanceHeros>) -> SimState {
    let carte =
        charger_map(CARTE_DEPART).unwrap_or_else(|_| Grille::nouvelle(8, 8, TypeCase::Herbe));
    let mut sim = SimState::nouveau(heros, carte, persistance);
    sim.carte_chemin = CARTE_DEPART.to_string();
    sim.objets = crate::donnees::charger_objets();
    sim
}

/// Démarre le serveur sur `adresse` (ex. « 127.0.0.1:7878 ») et bloque.
pub fn lancer(adresse: &str) -> std::io::Result<()> {
    let listener = TcpListener::bind(adresse)?;
    let sim = sim_serveur().map_err(std::io::Error::other)?;
    println!("Serveur Lithoria à l'écoute sur {}", listener.local_addr()?);
    servir_avec_sim(listener, sim)
}

/// Boucle d'acceptation des connexions (état de jeu par défaut du serveur).
pub fn servir(listener: TcpListener) -> std::io::Result<()> {
    let sim = sim_serveur().map_err(std::io::Error::other)?;
    servir_avec_sim(listener, sim)
}

/// Boucle d'acceptation des connexions avec un `SimState` fourni.
pub fn servir_avec_sim(listener: TcpListener, sim: SimState) -> std::io::Result<()> {
    let partage = Arc::new(Partage {
        sim: Mutex::new(sim),
        clients: Mutex::new(Vec::new()),
        chat_seq: Mutex::new(0),
        prochain_id: AtomicU32::new(1),
    });

    // Fil de simulation : avance SimState et diffuse chaque changement d'état.
    let partage_sim = Arc::clone(&partage);
    thread::spawn(move || boucle_simulation(partage_sim));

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

/// Avance la simulation en continu et diffuse l'état dès qu'il change.
fn boucle_simulation(partage: Arc<Partage>) {
    const PAS: Duration = Duration::from_millis(16);
    const DT: f32 = 0.016;
    let mut dernier: Option<EtatSim> = None;
    loop {
        thread::sleep(PAS);
        let etat = {
            let mut sim = deverrouiller(&partage.sim);
            sim.tick(DT);
            sim.mettre_a_jour_fin_combat();
            EtatSim::depuis(&sim)
        };
        if dernier.as_ref() != Some(&etat) {
            dernier = Some(etat.clone());
            diffuser_etat(&partage, &etat);
        }
    }
}

/// Envoie un message à un seul client.
fn envoyer_a(partage: &Partage, id: u32, message: &MessageServeur) {
    let mut clients = deverrouiller(&partage.clients);
    if let Some(client) = clients.iter_mut().find(|c| c.id == id)
        && ecrire_message(&mut client.flux, message).is_err()
    {
        clients.retain(|c| c.id != id);
    }
}

/// Envoie un instantané de l'état à tous les clients connectés.
fn diffuser_etat(partage: &Partage, etat: &EtatSim) {
    let message = MessageServeur::Etat(Box::new(etat.clone()));
    let mut clients = deverrouiller(&partage.clients);
    clients.retain_mut(|c| ecrire_message(&mut c.flux, &message).is_ok());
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
    clients.retain_mut(|c| ecrire_message(&mut c.flux, &message).is_ok());
}

fn gerer_client(flux: TcpStream, partage: Arc<Partage>) {
    // Un client qui ne lit plus ne doit pas bloquer la diffusion aux autres.
    if flux
        .set_write_timeout(Some(Duration::from_secs(2)))
        .is_err()
    {
        return;
    }
    let Ok(mut ecriture) = flux.try_clone() else {
        return;
    };
    let mut lecture = BufReader::new(flux);
    let mut mon_id: Option<u32> = None;

    loop {
        let message =
            match lire_message_borne::<_, MessageClient>(&mut lecture, TAILLE_MAX_MESSAGE_CLIENT) {
                Ok(Some(m)) => m,
                Ok(None) => break,
                Err(e) => {
                    eprintln!("Message invalide : {}", e);
                    break;
                }
            };
        match message {
            MessageClient::Rejoindre { nom } => {
                if let Some(id) = mon_id {
                    let refus = MessageServeur::Refus {
                        raison: "Tu as déjà rejoint le serveur.".to_string(),
                    };
                    envoyer_a(&partage, id, &refus);
                    continue;
                }
                let id = partage.prochain_id.fetch_add(1, Ordering::SeqCst);
                let nom = match assainir_texte(&nom, LONGUEUR_MAX_NOM) {
                    nom if nom.is_empty() => format!("Joueur {}", id),
                    nom => nom,
                };
                let Ok(clone) = ecriture.try_clone() else {
                    break;
                };
                deverrouiller(&partage.clients).push(ClientConnecte {
                    id,
                    nom,
                    flux: clone,
                });
                mon_id = Some(id);
                envoyer_a(&partage, id, &MessageServeur::Bienvenue { id });
                let etat = EtatSim::depuis(&deverrouiller(&partage.sim));
                envoyer_a(&partage, id, &MessageServeur::Etat(Box::new(etat)));
            }
            MessageClient::Commande(commande) => {
                let Some(id) = mon_id else {
                    let refus = MessageServeur::Refus {
                        raison: "Rejoins le serveur d'abord.".to_string(),
                    };
                    let _ = ecrire_message(&mut ecriture, &refus);
                    continue;
                };
                let (resultat, etat) = {
                    let mut sim = deverrouiller(&partage.sim);
                    let resultat = sim.appliquer(commande);
                    let etat = if resultat.is_ok() {
                        Some(EtatSim::depuis(&sim))
                    } else {
                        None
                    };
                    (resultat, etat)
                };
                if let Err(raison) = resultat {
                    envoyer_a(&partage, id, &MessageServeur::Refus { raison });
                } else if let Some(etat) = etat {
                    diffuser_etat(&partage, &etat);
                }
            }
            MessageClient::Chat { canal, texte } => {
                let Some(id) = mon_id else {
                    let refus = MessageServeur::Refus {
                        raison: "Rejoins le serveur d'abord.".to_string(),
                    };
                    let _ = ecrire_message(&mut ecriture, &refus);
                    continue;
                };
                let texte = assainir_texte(&texte, LONGUEUR_MAX_CHAT);
                if texte.is_empty() {
                    continue;
                }
                // Seuls les canaux Global et Map sont diffusés en multijoueur.
                if canal != "Global" && canal != "Map" {
                    continue;
                }
                let expediteur = {
                    let clients = deverrouiller(&partage.clients);
                    clients
                        .iter()
                        .find(|c| c.id == id)
                        .map(|c| c.nom.clone())
                        .unwrap_or_else(|| format!("Joueur {}", id))
                };
                diffuser_chat(&partage, &canal, &expediteur, &texte);
            }
        }
    }

    // Déconnexion : on retire le joueur de la liste des clients.
    if let Some(id) = mon_id {
        deverrouiller(&partage.clients).retain(|c| c.id != id);
    }
}

// ============================================================
//  TESTS DE BOUT EN BOUT (vrai client TCP contre le serveur)
// ============================================================
#[cfg(test)]
mod tests {
    use super::*;
    use crate::Position;
    use crate::reseau::lire_message;
    use crate::sim::Commande;
    use std::time::{Duration, Instant};

    fn connecter(adresse: &str) -> (TcpStream, BufReader<TcpStream>) {
        let flux = TcpStream::connect(adresse).unwrap();
        flux.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
        let lecture = BufReader::new(flux.try_clone().unwrap());
        (flux, lecture)
    }

    fn lire(lecture: &mut BufReader<TcpStream>) -> MessageServeur {
        lire_message(lecture).unwrap().expect("message du serveur")
    }

    fn demarrer_serveur() -> String {
        let sim =
            sim_serveur_avec_persistance(Box::new(crate::sim::PersistanceMemoire::nouvelle()));
        demarrer_serveur_avec(sim)
    }

    fn demarrer_serveur_avec(sim: SimState) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let adresse = listener.local_addr().unwrap().to_string();
        thread::spawn(move || {
            let _ = servir_avec_sim(listener, sim);
        });
        adresse
    }

    fn carte_avec_sortie() -> Grille {
        let mut carte = Grille::nouvelle(3, 3, TypeCase::Herbe);
        carte.sorties.push(crate::Sortie {
            x: 1,
            y: 0,
            destination: "data/map_2.json".to_string(),
            spawn_x: 2,
            spawn_y: 3,
        });
        carte
    }

    #[test]
    fn serveur_pilote_simstate_et_renvoie_l_etat() {
        let adresse = demarrer_serveur();
        let (mut flux, mut lecture) = connecter(&adresse);
        ecrire_message(
            &mut flux,
            &MessageClient::Rejoindre {
                nom: "Alice".to_string(),
            },
        )
        .unwrap();
        assert_eq!(lire(&mut lecture), MessageServeur::Bienvenue { id: 1 });
        let etat = match lire(&mut lecture) {
            MessageServeur::Etat(e) => *e,
            autre => panic!("état attendu, reçu {:?}", autre),
        };
        assert_eq!(etat.mode, crate::Mode::Exploration);
        assert_eq!(etat.pos_joueur, Position::nouveau(0, 0));
        assert_eq!(etat.heros, Heros::par_defaut());
        assert!(etat.combat.is_none());

        // Le serveur applique la commande via SimState et renvoie la position.
        ecrire_message(
            &mut flux,
            &MessageClient::Commande(Commande::Deplacer(Position::nouveau(1, 0))),
        )
        .unwrap();
        let debut = Instant::now();
        loop {
            assert!(
                debut.elapsed() < Duration::from_secs(5),
                "déplacement trop long"
            );
            if let MessageServeur::Etat(e) = lire(&mut lecture)
                && e.pos_joueur == Position::nouveau(1, 0)
            {
                break;
            }
        }

        // Commande invalide : refus clair, état inchangé.
        ecrire_message(
            &mut flux,
            &MessageClient::Commande(Commande::LancerSort(Position::nouveau(3, 0))),
        )
        .unwrap();
        let mut refus = None;
        while refus.is_none() {
            if let MessageServeur::Refus { raison } = lire(&mut lecture) {
                refus = Some(raison);
            }
        }
        assert_eq!(refus.as_deref(), Some("Aucun combat en cours."));
    }

    #[test]
    fn serveur_diffuse_le_changement_de_carte_sur_sortie() {
        let mut sim = SimState::nouveau(
            Heros::par_defaut(),
            carte_avec_sortie(),
            Box::new(crate::sim::PersistanceMemoire::nouvelle()),
        );
        sim.monstre_pos = None;
        let adresse = demarrer_serveur_avec(sim);
        let (mut flux, mut lecture) = connecter(&adresse);
        ecrire_message(
            &mut flux,
            &MessageClient::Rejoindre {
                nom: "Alice".to_string(),
            },
        )
        .unwrap();
        assert_eq!(lire(&mut lecture), MessageServeur::Bienvenue { id: 1 });
        let etat = match lire(&mut lecture) {
            MessageServeur::Etat(e) => *e,
            autre => panic!("état attendu, reçu {:?}", autre),
        };
        assert_eq!(etat.carte, carte_avec_sortie());

        // Le déplacement vers la sortie fait charger la carte de destination.
        ecrire_message(
            &mut flux,
            &MessageClient::Commande(Commande::Deplacer(Position::nouveau(1, 0))),
        )
        .unwrap();
        let attendue = charger_map("data/map_2.json").unwrap();
        let debut = Instant::now();
        loop {
            assert!(
                debut.elapsed() < Duration::from_secs(5),
                "changement de carte trop long"
            );
            if let MessageServeur::Etat(e) = lire(&mut lecture)
                && e.carte == attendue
            {
                assert_eq!(e.pos_joueur, Position::nouveau(2, 3));
                assert_eq!(e.carte_chemin, "data/map_2.json");
                assert_eq!(e.monstre_pos, Some(attendue.position_spawn_monstre()));
                assert_eq!(e.hero_visuel, (2.0, 3.0));
                assert_eq!(e.mode, crate::Mode::Exploration);
                assert_eq!(e.message_jeu, "Nouvelle zone : data/map_2.json.");
                break;
            }
        }
    }

    #[test]
    fn serveur_multijoueur_changement_position_placement() {
        use crate::TypeCase;
        let mut sim = SimState::nouveau(
            Heros::par_defaut(),
            Grille::nouvelle(6, 6, TypeCase::Herbe),
            Box::new(crate::sim::PersistanceMemoire::nouvelle()),
        );
        sim.mode = crate::Mode::Combat;
        sim.partie.placement_termine = false;
        sim.partie.pos_heros = Position::nouveau(0, 0);
        sim.partie.pos_heros_depart = Position::nouveau(0, 0);
        sim.partie.pos_monstre = Position::nouveau(4, 4);
        sim.partie.pos_monstre_depart = Position::nouveau(4, 4);
        sim.partie
            .generer_cases_placement(&Grille::nouvelle(6, 6, TypeCase::Herbe));
        let cible_placement = sim.partie.cases_placement_heros[0];
        let adresse = demarrer_serveur_avec(sim);
        let (mut flux, mut lecture) = connecter(&adresse);
        ecrire_message(
            &mut flux,
            &MessageClient::Rejoindre {
                nom: "Alice".to_string(),
            },
        )
        .unwrap();
        assert_eq!(lire(&mut lecture), MessageServeur::Bienvenue { id: 1 });
        let _ = lire(&mut lecture); // état initial

        ecrire_message(
            &mut flux,
            &MessageClient::Commande(Commande::Deplacer(cible_placement)),
        )
        .unwrap();
        let debut = Instant::now();
        loop {
            assert!(
                debut.elapsed() < Duration::from_secs(5),
                "placement trop long"
            );
            if let MessageServeur::Etat(e) = lire(&mut lecture)
                && let Some(c) = e.combat.as_ref()
                && c.pos_heros == cible_placement
                && !c.placement_termine
            {
                break;
            }
        }
    }

    #[test]
    fn serveur_multijoueur_lancement_sort_clic_gauche() {
        use crate::TypeCase;
        let mut sim = SimState::nouveau(
            Heros::par_defaut(),
            Grille::nouvelle(6, 6, TypeCase::Herbe),
            Box::new(crate::sim::PersistanceMemoire::nouvelle()),
        );
        sim.mode = crate::Mode::Combat;
        sim.partie.placement_termine = true;
        sim.partie.pos_heros = Position::nouveau(1, 0);
        sim.partie.pos_monstre = Position::nouveau(3, 0);
        sim.partie.pv_monstre = 20;
        sim.partie.pv_monstre_max = 20;
        sim.partie.etat.camp_actif = crate::combat::Camp::Joueur;
        sim.partie.etat.pa_restants = 10;
        sim.partie.etat.pa_max = 10;
        sim.partie.etat.pm_restants = 10;
        sim.partie.etat.pm_max = 10;
        sim.partie.etat_joueur = sim.partie.etat.clone();
        let pv_initial = sim.partie.pv_monstre;
        let adresse = demarrer_serveur_avec(sim);
        let (mut flux, mut lecture) = connecter(&adresse);
        ecrire_message(
            &mut flux,
            &MessageClient::Rejoindre {
                nom: "Alice".to_string(),
            },
        )
        .unwrap();
        assert_eq!(lire(&mut lecture), MessageServeur::Bienvenue { id: 1 });
        let _ = lire(&mut lecture); // état initial

        // Cible : case du monstre (distance 2), sort par défaut.
        ecrire_message(
            &mut flux,
            &MessageClient::Commande(Commande::LancerSort(Position::nouveau(3, 0))),
        )
        .unwrap();
        let debut = Instant::now();
        let mut ok = false;
        while debut.elapsed() < Duration::from_secs(5) && !ok {
            match lire(&mut lecture) {
                MessageServeur::Refus { raison } => panic!("refus inattendu : {}", raison),
                MessageServeur::Etat(e) => {
                    if let Some(c) = e.combat.as_ref()
                        && (c.pv_monstre != pv_initial || c.message != "combat")
                    {
                        ok = true;
                    }
                }
                _ => {}
            }
        }
        assert!(ok, "aucun effet de sort observé");
    }

    #[test]
    fn serveur_refuse_une_commande_avant_rejoindre() {
        let adresse = demarrer_serveur();
        let (mut flux, mut lecture) = connecter(&adresse);
        ecrire_message(&mut flux, &MessageClient::Commande(Commande::FinDeTour)).unwrap();
        match lire(&mut lecture) {
            MessageServeur::Refus { raison } => {
                assert_eq!(raison, "Rejoins le serveur d'abord.")
            }
            autre => panic!("refus attendu, reçu {:?}", autre),
        }
    }

    #[test]
    fn serveur_applique_fin_de_tour_en_combat() {
        use crate::TypeCase;
        use crate::combat::Camp;
        let mut sim = SimState::nouveau(
            Heros::par_defaut(),
            Grille::nouvelle(6, 6, TypeCase::Herbe),
            Box::new(crate::sim::PersistanceMemoire::nouvelle()),
        );
        sim.mode = crate::Mode::Combat;
        sim.partie.placement_termine = true;
        sim.partie.pos_heros = Position::nouveau(1, 0);
        sim.partie.pos_monstre = Position::nouveau(3, 0);
        sim.partie.etat.camp_actif = Camp::Joueur;
        sim.partie.etat_joueur = sim.partie.etat.clone();
        let adresse = demarrer_serveur_avec(sim);
        let (mut flux, mut lecture) = connecter(&adresse);
        ecrire_message(
            &mut flux,
            &MessageClient::Rejoindre {
                nom: "Alice".to_string(),
            },
        )
        .unwrap();
        assert_eq!(lire(&mut lecture), MessageServeur::Bienvenue { id: 1 });
        let _ = lire(&mut lecture); // état initial

        ecrire_message(&mut flux, &MessageClient::Commande(Commande::FinDeTour)).unwrap();
        let debut = Instant::now();
        let mut ok = false;
        while debut.elapsed() < Duration::from_secs(5) && !ok {
            match lire(&mut lecture) {
                MessageServeur::Refus { raison } => panic!("refus inattendu : {}", raison),
                MessageServeur::Etat(e) => {
                    if let Some(c) = e.combat.as_ref()
                        && c.camp_actif == Camp::Monstre
                    {
                        ok = true;
                    }
                }
                _ => {}
            }
        }
        assert!(ok, "le tour n'est pas passé au monstre");
    }

    fn chemin_temporaire(nom: &str) -> String {
        std::env::temp_dir()
            .join(format!("lithoria_{}_{}.json", nom, std::process::id()))
            .to_string_lossy()
            .to_string()
    }

    #[test]
    fn serveur_a_le_catalogue_d_objets_pour_le_butin() {
        let sim =
            sim_serveur_avec_persistance(Box::new(crate::sim::PersistanceMemoire::nouvelle()));
        let butin = crate::donnees::monstre_par_defaut().butin;
        assert!(butin.iter().all(|n| sim.objets.iter().any(|o| &o.nom == n)));
    }

    #[test]
    fn serveur_recharge_la_sauvegarde_au_demarrage() {
        let chemin = chemin_temporaire("serveur_recharge");
        let _ = std::fs::remove_file(&chemin);
        assert_eq!(sim_serveur_depuis(&chemin).unwrap().heros.experience, 0);

        let mut heros = Heros::par_defaut();
        heros.gagner_experience(160);
        heros.sauvegarder(&chemin).unwrap();

        let sim = sim_serveur_depuis(&chemin).unwrap();
        assert_eq!(sim.heros, heros);
        assert_eq!(sim.partie.pv_heros_max, heros.stats().pv_max);
        let _ = std::fs::remove_file(&chemin);
    }

    #[test]
    fn serveur_refuse_une_sauvegarde_illisible_sans_l_ecraser() {
        let chemin = chemin_temporaire("serveur_illisible");
        std::fs::write(&chemin, "{ abîmé").unwrap();

        assert!(sim_serveur_depuis(&chemin).is_err());
        assert_eq!(std::fs::read_to_string(&chemin).unwrap(), "{ abîmé");
        let _ = std::fs::remove_file(&chemin);
    }
}
