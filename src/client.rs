//! Lithoria — client réseau du jeu (connexion au serveur, état reçu, commandes).
//!
//! Le client se connecte au serveur, envoie `Rejoindre`, puis lit les messages
//! du serveur dans un fil séparé. La boucle de jeu consulte `mettre_a_jour()`
//! à chaque image (sans bloquer) : l'état affiché vient toujours du serveur.

use crate::reseau::{
    ADRESSE_LOCALE, EtatSim, MessageClient, MessageServeur, ecrire_message, lire_message,
};
use crate::sim::Commande;
use std::io::BufReader;
use std::net::{Shutdown, TcpStream};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver};
use std::thread;

/// Client connecté au serveur de jeu.
pub struct ClientReseau {
    /// Flux d'écriture vers le serveur.
    flux: TcpStream,
    /// Messages reçus du serveur (remplis par le fil de lecture).
    reception: Receiver<MessageServeur>,
    /// Vrai quand le fil de lecture s'est arrêté (serveur fermé).
    deconnecte: Arc<AtomicBool>,
    /// Identifiant attribué par le serveur.
    pub mon_id: Option<u32>,
    /// Dernier instantané autoritaire reçu du serveur.
    pub etat: Option<EtatSim>,
    /// Dernier refus reçu du serveur (effacé au message suivant).
    pub refus: Option<String>,
    /// Faux quand la connexion est fermée.
    pub connecte: bool,
    /// Messages de chat reçus du serveur : (canal, expediteur, texte, seq).
    pub chat_recus: Vec<(String, String, String, u64)>,
}

impl ClientReseau {
    /// Se connecte à `adresse` (ex. « 127.0.0.1:7878 ») et se présente sous le
    /// nom `nom`.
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
                    self.etat = Some(*etat);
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

    /// Envoie une commande au serveur (le serveur décide si elle est valide).
    pub fn envoyer_commande(&mut self, commande: Commande) -> std::io::Result<()> {
        if !self.connecte {
            return Err(std::io::Error::new(
                std::io::ErrorKind::NotConnected,
                "Connexion fermée.",
            ));
        }
        ecrire_message(&mut self.flux, &MessageClient::Commande(commande))
    }

    /// Ferme la connexion au serveur.
    pub fn quitter(&mut self) {
        self.connecte = false;
        let _ = self.flux.shutdown(Shutdown::Both);
    }
}

// ============================================================
//  TESTS (vrai client réseau contre un vrai serveur)
// ============================================================
#[cfg(all(test, feature = "server"))]
mod tests {
    use super::*;
    use crate::personnage::Heros;
    use crate::serveur;
    use crate::sim::{PersistanceMemoire, SimState};
    use crate::{Grille, Mode, Position, TypeCase};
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
    fn client_recoit_l_etat_autoritaire_et_envoie_des_commandes() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let adresse = listener.local_addr().unwrap().to_string();
        thread::spawn(move || {
            let sim =
                serveur::sim_serveur_avec_persistance(Box::new(PersistanceMemoire::nouvelle()));
            let _ = serveur::servir_avec_sim(listener, sim);
        });

        let mut client = ClientReseau::connecter(&adresse, "Joueur").unwrap();
        attendre(&mut client, |c| {
            c.mon_id == Some(1) && c.etat.as_ref().is_some_and(|e| e.mode == Mode::Exploration)
        });
        let etat = client.etat.as_ref().unwrap();
        assert_eq!(etat.heros, crate::personnage::Heros::par_defaut());
        assert_eq!(etat.pos_joueur, Position::nouveau(0, 0));
        assert_eq!(etat.carte_chemin, "data/map_depart.json");
        assert!(etat.monstre_pos.is_some());

        // Déplacement : le serveur l'applique et renvoie la nouvelle position.
        client
            .envoyer_commande(Commande::Deplacer(Position::nouveau(1, 0)))
            .unwrap();
        attendre(&mut client, |c| {
            c.etat
                .as_ref()
                .is_some_and(|e| e.pos_joueur == Position::nouveau(1, 0))
        });

        // Commande refusée (sort hors combat) : refus clair, état inchangé.
        client
            .envoyer_commande(Commande::LancerSort(Position::nouveau(3, 0)))
            .unwrap();
        attendre(&mut client, |c| {
            c.refus.as_deref() == Some("Aucun combat en cours.")
        });
        assert_eq!(client.etat.as_ref().unwrap().mode, Mode::Exploration);
    }

    #[test]
    fn deux_clients_partagent_l_etat_du_serveur() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let adresse = listener.local_addr().unwrap().to_string();
        thread::spawn(move || {
            let _ = serveur::servir(listener);
        });

        let mut alice = ClientReseau::connecter(&adresse, "Alice").unwrap();
        attendre(&mut alice, |c| c.mon_id == Some(1));
        let mut bob = ClientReseau::connecter(&adresse, "Bob").unwrap();
        attendre(&mut bob, |c| c.mon_id == Some(2) && c.etat.is_some());

        // Alice se déplace : Bob voit la même position autoritaire.
        alice
            .envoyer_commande(Commande::Deplacer(Position::nouveau(2, 0)))
            .unwrap();
        let arrive = |c: &ClientReseau| {
            c.etat
                .as_ref()
                .is_some_and(|e| e.pos_joueur == Position::nouveau(2, 0))
        };
        attendre(&mut bob, arrive);
        attendre(&mut alice, arrive);
        assert_eq!(
            alice.etat.as_ref().map(|e| e.pos_joueur),
            bob.etat.as_ref().map(|e| e.pos_joueur)
        );
    }

    #[test]
    fn client_detecte_la_deconnexion_du_serveur() {
        // Serveur minimal : envoie Bienvenue et un Etat, puis ferme la connexion.
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let adresse = listener.local_addr().unwrap().to_string();
        thread::spawn(move || {
            let (mut flux, _) = listener.accept().unwrap();
            let mut lecture = BufReader::new(flux.try_clone().unwrap());
            let _: Option<MessageClient> = lire_message(&mut lecture).unwrap();
            let sim = SimState::nouveau(
                Heros::par_defaut(),
                Grille::nouvelle(4, 4, TypeCase::Herbe),
                Box::new(PersistanceMemoire::nouvelle()),
            );
            let etat = EtatSim::depuis(&sim);
            ecrire_message(&mut flux, &MessageServeur::Bienvenue { id: 1 }).unwrap();
            ecrire_message(&mut flux, &MessageServeur::Etat(Box::new(etat))).unwrap();
        });

        let mut client = ClientReseau::connecter(&adresse, "Joueur").unwrap();
        attendre(&mut client, |c| c.etat.is_some());
        // Le serveur ferme le flux : le client passe en état déconnecté sans
        // effacer le dernier état autoritaire reçu.
        attendre(&mut client, |c| !c.connecte);
        let etat = client.etat.as_ref().unwrap();
        assert!(etat.monstre_pos.is_some());
        assert!(client.envoyer_commande(Commande::FinDeTour).is_err());
    }
}

// ============================================================
//  ÉCRAN D'ENTRÉE (titre, connexion serveur, jeu)
// ============================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ecran {
    Titre,
    Serveurs,
    EnJeu,
}

#[derive(Debug, Clone)]
pub struct EtatEntree {
    pub ecran: Ecran,
    pub serveurs: Vec<(String, String)>,
    pub selection: usize,
    pub en_connexion: bool,
    pub erreur: Option<String>,
    pub deconnecte: bool,
}

impl Default for EtatEntree {
    fn default() -> Self {
        Self {
            ecran: Ecran::Titre,
            serveurs: vec![("Serveur local".to_string(), ADRESSE_LOCALE.to_string())],
            selection: 0,
            en_connexion: false,
            erreur: None,
            deconnecte: false,
        }
    }
}

impl EtatEntree {
    pub fn jouer(&mut self) {
        self.ecran = Ecran::Serveurs;
        self.erreur = None;
        self.en_connexion = false;
        self.deconnecte = false;
    }

    pub fn retour_titre(&mut self) {
        self.ecran = Ecran::Titre;
        self.erreur = None;
        self.en_connexion = false;
        self.deconnecte = false;
    }

    pub fn selectionner(&mut self, index: usize) {
        if index < self.serveurs.len() {
            self.selection = index;
        }
    }

    pub fn adresse_selectionnee(&self) -> Option<String> {
        self.serveurs.get(self.selection).map(|s| s.1.clone())
    }

    pub fn connecter(&mut self) {
        self.en_connexion = true;
        self.erreur = None;
        self.deconnecte = false;
    }

    pub fn connexion_reussie(&mut self) {
        self.en_connexion = false;
        self.erreur = None;
        self.deconnecte = false;
        self.ecran = Ecran::EnJeu;
    }

    pub fn connexion_echouee(&mut self, raison: String) {
        self.en_connexion = false;
        self.erreur = Some(raison);
        self.deconnecte = true;
        self.ecran = Ecran::Serveurs;
    }

    pub fn deconnexion(&mut self, raison: String) {
        self.en_connexion = false;
        self.erreur = Some(raison);
        self.deconnecte = true;
        self.ecran = Ecran::Serveurs;
    }
}

#[cfg(test)]
mod tests_ecran {
    use super::*;

    #[test]
    fn transition_titre_serveurs_enjeu_deconnexion() {
        let mut e = EtatEntree::default();
        assert_eq!(e.ecran, Ecran::Titre);
        e.jouer();
        assert_eq!(e.ecran, Ecran::Serveurs);
        e.connecter();
        assert!(e.en_connexion);
        e.connexion_reussie();
        assert_eq!(e.ecran, Ecran::EnJeu);
        assert!(!e.en_connexion);
        e.deconnexion("perdu".to_string());
        assert_eq!(e.ecran, Ecran::Serveurs);
        assert!(e.deconnecte);
        assert_eq!(e.erreur.as_deref(), Some("perdu"));
    }
}
