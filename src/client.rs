//! Lithoria — client réseau du jeu (connexion au serveur, état reçu, commandes).
//!
//! Le client se connecte au serveur, envoie son identification, puis lit les
//! messages du serveur dans un fil séparé. La boucle de jeu consulte
//! `mettre_a_jour()` à chaque image (sans bloquer) : l'état affiché vient
//! toujours du serveur.

use crate::reseau::{
    ADRESSE_LOCALE, EtatSim, JoueurVisible, LONGUEUR_MAX_MOT_DE_PASSE, LONGUEUR_MAX_NOM,
    MessageClient, MessageServeur, ecrire_message, lire_message,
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
    /// Vrai quand le serveur a vérifié le compte.
    pub authentifie: bool,
    /// Identifiant attribué par le serveur.
    pub mon_id: Option<u32>,
    /// Dernier instantané autoritaire reçu du serveur.
    pub etat: Option<EtatSim>,
    /// Autres joueurs visibles sur la carte.
    pub autres: Vec<JoueurVisible>,
    /// Dernier refus reçu du serveur (effacé au message suivant).
    pub refus: Option<String>,
    /// Faux quand la connexion est fermée.
    pub connecte: bool,
    /// Messages de chat reçus du serveur : (canal, expediteur, texte, seq).
    pub chat_recus: Vec<(String, String, String, u64)>,
}

impl ClientReseau {
    /// Se connecte à `adresse` (ex. « 127.0.0.1:7878 ») et envoie
    /// l'identification (`Connexion` ou `Inscription`).
    pub fn connecter(
        adresse: &str,
        identification: &MessageClient,
    ) -> std::io::Result<ClientReseau> {
        let mut flux = TcpStream::connect(adresse)?;
        // Sans chiffrement, le mot de passe ne doit pas quitter la machine.
        if !flux.peer_addr()?.ip().is_loopback() {
            return Err(std::io::Error::new(
                std::io::ErrorKind::PermissionDenied,
                "Connexion chiffrée indisponible : seul un serveur local est accepté.",
            ));
        }
        flux.set_nodelay(true)?;
        ecrire_message(&mut flux, identification)?;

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
            authentifie: false,
            mon_id: None,
            etat: None,
            autres: Vec::new(),
            refus: None,
            connecte: true,
            chat_recus: Vec::new(),
        })
    }

    /// Lit tous les messages arrivés et met à jour l'état local.
    pub fn mettre_a_jour(&mut self) {
        // Lu avant la file pour ne pas perdre les derniers messages.
        let ferme = self.deconnecte.load(Ordering::SeqCst);
        while let Ok(message) = self.reception.try_recv() {
            match message {
                MessageServeur::Authentifie => {
                    self.authentifie = true;
                    self.refus = None;
                }
                MessageServeur::Bienvenue { id } => {
                    self.mon_id = Some(id);
                    self.refus = None;
                }
                MessageServeur::Refus { raison } => self.refus = Some(raison),
                MessageServeur::Etat(etat) => {
                    let fin_de_combat = etat.combat.as_ref().is_some_and(|c| c.combat_termine);
                    self.etat = Some(*etat);
                    self.refus = None;
                    // Affiché avant l'état suivant, pour ne pas perdre le
                    // dernier message du combat.
                    if fin_de_combat {
                        return;
                    }
                }
                MessageServeur::Joueurs(autres) => self.autres = autres,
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
        if ferme {
            self.connecte = false;
        }
    }

    /// Demande à entrer dans le monde, une fois identifié.
    pub fn entrer_en_jeu(&mut self) -> std::io::Result<()> {
        self.envoyer(&MessageClient::Entrer)
    }

    /// Envoie un message de chat au serveur.
    pub fn envoyer_chat(&mut self, canal: &str, texte: &str) -> std::io::Result<()> {
        self.envoyer(&MessageClient::Chat {
            canal: canal.to_string(),
            texte: texte.to_string(),
        })
    }

    /// Envoie une commande au serveur (le serveur décide si elle est valide).
    pub fn envoyer_commande(&mut self, commande: Commande) -> std::io::Result<()> {
        self.envoyer(&MessageClient::Commande(commande))
    }

    fn envoyer(&mut self, message: &MessageClient) -> std::io::Result<()> {
        if !self.connecte {
            return Err(std::io::Error::new(
                std::io::ErrorKind::NotConnected,
                "Connexion fermée.",
            ));
        }
        ecrire_message(&mut self.flux, message)
    }

    /// Ferme la connexion au serveur.
    pub fn quitter(&mut self) {
        self.connecte = false;
        let _ = self.flux.shutdown(Shutdown::Both);
    }
}

// ============================================================
//  ÉCRANS D'ENTRÉE (titre avec connexion, serveurs, jeu)
// ============================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ecran {
    Titre,
    Serveurs,
    EnJeu,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Champ {
    Pseudo,
    MotDePasse,
}

#[derive(Debug, Clone)]
pub struct EtatEntree {
    pub ecran: Ecran,
    pub serveurs: Vec<(String, String)>,
    pub selection: usize,
    pub pseudo: String,
    pub mot_de_passe: String,
    /// Champ de saisie actif.
    pub champ: Champ,
    pub en_connexion: bool,
    pub erreur: Option<String>,
}

impl Default for EtatEntree {
    fn default() -> Self {
        Self {
            ecran: Ecran::Titre,
            serveurs: vec![("Serveur local".to_string(), ADRESSE_LOCALE.to_string())],
            selection: 0,
            pseudo: String::new(),
            mot_de_passe: String::new(),
            champ: Champ::Pseudo,
            en_connexion: false,
            erreur: None,
        }
    }
}

impl EtatEntree {
    /// Compte vérifié : on passe au choix du serveur.
    pub fn authentification_reussie(&mut self) {
        self.aller(Ecran::Serveurs);
    }

    /// Retour à l'écran titre, prêt à se (re)connecter.
    pub fn retour_titre(&mut self) {
        self.aller(Ecran::Titre);
    }

    /// Demande d'entrée sur le serveur choisi ; faux si elle est déjà en cours.
    pub fn demander_entree(&mut self) -> bool {
        if self.en_connexion {
            return false;
        }
        self.en_connexion = true;
        self.erreur = None;
        true
    }

    fn aller(&mut self, ecran: Ecran) {
        self.ecran = ecran;
        self.champ = if self.pseudo.is_empty() {
            Champ::Pseudo
        } else {
            Champ::MotDePasse
        };
        self.mot_de_passe.clear();
        self.erreur = None;
        self.en_connexion = false;
    }

    pub fn adresse_selectionnee(&self) -> Option<String> {
        self.serveurs.get(self.selection).map(|s| s.1.clone())
    }

    fn champ_actif(&mut self) -> (&mut String, usize) {
        match self.champ {
            Champ::Pseudo => (&mut self.pseudo, LONGUEUR_MAX_NOM),
            Champ::MotDePasse => (&mut self.mot_de_passe, LONGUEUR_MAX_MOT_DE_PASSE),
        }
    }

    pub fn saisir(&mut self, texte: &str) {
        if self.en_connexion {
            return;
        }
        let (valeur, max) = self.champ_actif();
        for c in texte.chars().filter(|c| !c.is_control()) {
            if valeur.chars().count() < max {
                valeur.push(c);
            }
        }
    }

    pub fn effacer(&mut self) {
        if !self.en_connexion {
            self.champ_actif().0.pop();
        }
    }

    pub fn champ_suivant(&mut self) {
        self.champ = match self.champ {
            Champ::Pseudo => Champ::MotDePasse,
            Champ::MotDePasse => Champ::Pseudo,
        };
    }

    /// Message d'identification à envoyer, ou `None` (avec une erreur
    /// affichée) si la saisie est incomplète ou une demande déjà en cours.
    pub fn identifiants(&mut self, creer: bool) -> Option<MessageClient> {
        if self.en_connexion {
            return None;
        }
        let pseudo = self.pseudo.trim().to_string();
        if pseudo.is_empty() || self.mot_de_passe.is_empty() {
            self.erreur = Some("Saisis un pseudo et un mot de passe.".to_string());
            return None;
        }
        self.en_connexion = true;
        self.erreur = None;
        let mot_de_passe = self.mot_de_passe.clone();
        Some(if creer {
            MessageClient::Inscription {
                pseudo,
                mot_de_passe,
            }
        } else {
            MessageClient::Connexion {
                pseudo,
                mot_de_passe,
            }
        })
    }

    pub fn connexion_reussie(&mut self) {
        self.aller(Ecran::EnJeu);
    }

    /// Refus ou serveur injoignable : retour à l'écran titre, saisie conservée.
    pub fn connexion_echouee(&mut self, raison: String) {
        self.ecran = Ecran::Titre;
        self.en_connexion = false;
        self.erreur = Some(raison);
    }

    /// Connexion perdue en jeu : retour à l'écran titre.
    pub fn deconnexion(&mut self, raison: String) {
        self.aller(Ecran::Titre);
        self.erreur = Some(raison);
    }
}

// ============================================================
//  TESTS
// ============================================================
#[cfg(test)]
mod tests_ecran {
    use super::*;

    #[test]
    fn transitions_jusqu_au_jeu_puis_deconnexion() {
        let mut e = EtatEntree::default();
        assert_eq!(e.ecran, Ecran::Titre);

        assert!(e.identifiants(false).is_none());
        assert!(e.erreur.is_some());
        e.saisir("Alice");
        e.champ_suivant();
        e.saisir("secret12");
        e.effacer();
        assert!(matches!(
            e.identifiants(true),
            Some(MessageClient::Inscription { pseudo, mot_de_passe })
                if pseudo == "Alice" && mot_de_passe == "secret1"
        ));
        // Pas de double envoi pendant la demande.
        assert!(e.identifiants(false).is_none());

        e.connexion_echouee("refus".to_string());
        assert_eq!(e.ecran, Ecran::Titre);
        assert_eq!(e.erreur.as_deref(), Some("refus"));
        assert!(e.identifiants(false).is_some());
        e.authentification_reussie();
        assert_eq!(e.ecran, Ecran::Serveurs);
        assert!(e.mot_de_passe.is_empty());
        assert!(e.demander_entree());
        assert!(!e.demander_entree());
        e.connexion_reussie();
        assert_eq!(e.ecran, Ecran::EnJeu);
        e.deconnexion("perdu".to_string());
        assert_eq!(e.ecran, Ecran::Titre);
        assert_eq!(e.erreur.as_deref(), Some("perdu"));
    }
}

/// Vrai client réseau contre un vrai serveur.
#[cfg(all(test, feature = "server"))]
mod tests {
    use super::*;
    use crate::personnage::Heros;
    use crate::serveur;
    use crate::serveur::tests::comptes_temporaires;
    use crate::sim::{PersistanceMemoire, SimState};
    use crate::{Grille, Position, TypeCase};
    use std::net::TcpListener;
    use std::time::{Duration, Instant};

    /// Attend qu'une condition soit vraie sur le client (max 10 s).
    fn attendre<F: Fn(&ClientReseau) -> bool>(client: &mut ClientReseau, condition: F) {
        let debut = Instant::now();
        while debut.elapsed() < Duration::from_secs(10) {
            client.mettre_a_jour();
            if condition(client) {
                return;
            }
            thread::sleep(Duration::from_millis(5));
        }
        assert!(condition(client), "délai dépassé");
    }

    fn inscription(pseudo: &str) -> MessageClient {
        MessageClient::Inscription {
            pseudo: pseudo.to_string(),
            mot_de_passe: "secret1".to_string(),
        }
    }

    /// Crée le compte et entre dans le monde.
    fn inscrit(adresse: &str, pseudo: &str) -> ClientReseau {
        let mut client = ClientReseau::connecter(adresse, &inscription(pseudo)).unwrap();
        attendre(&mut client, |c| c.authentifie);
        client.entrer_en_jeu().unwrap();
        attendre(&mut client, |c| c.etat.is_some());
        client
    }

    #[test]
    fn chaque_joueur_a_son_heros_et_le_chat_est_partage() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let adresse = listener.local_addr().unwrap().to_string();
        thread::spawn(move || {
            let _ = serveur::servir(listener, comptes_temporaires());
        });

        let mut alice = inscrit(&adresse, "Alice");
        let mut bob = inscrit(&adresse, "Bob");

        let depart = Position::nouveau(0, 0);
        let cible = Position::nouveau(2, 0);
        alice.envoyer_commande(Commande::Deplacer(cible)).unwrap();
        attendre(&mut alice, |c| {
            c.etat.as_ref().is_some_and(|e| e.pos_joueur == cible)
        });
        alice.envoyer_chat("Global", "salut").unwrap();
        attendre(&mut bob, |c| !c.chat_recus.is_empty());
        assert_eq!(bob.chat_recus[0].1, "Alice");
        let etat_bob = bob.etat.as_ref().unwrap();
        assert_eq!(etat_bob.pos_joueur, depart);
        assert_eq!(etat_bob.heros.nom, "Bob");

        // Bob voit Alice à sa nouvelle position, et Alice voit Bob.
        attendre(&mut bob, |c| {
            c.autres.len() == 1 && c.autres[0].pseudo == "Alice" && c.autres[0].visuel == (2.0, 0.0)
        });
        attendre(&mut alice, |c| {
            c.autres.len() == 1 && c.autres[0].pseudo == "Bob"
        });
        alice.quitter();
        attendre(&mut bob, |c| c.autres.is_empty());
    }

    #[test]
    fn la_fin_d_un_combat_n_est_pas_ecrasee_par_l_etat_suivant() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let adresse = listener.local_addr().unwrap().to_string();
        thread::spawn(move || {
            let (mut flux, _) = listener.accept().unwrap();
            let mut lecture = BufReader::new(flux.try_clone().unwrap());
            let _: Option<MessageClient> = lire_message(&mut lecture).unwrap();
            let mut sim = SimState::nouveau(
                Heros::par_defaut(),
                Grille::nouvelle(8, 8, TypeCase::Herbe),
                Box::new(PersistanceMemoire::nouvelle()),
            );
            let heros = sim.heros.clone();
            sim.partie
                .demarrer_combat(&heros, Position::nouveau(0, 0), Position::nouveau(5, 5));
            sim.mode = crate::Mode::Combat;
            sim.partie.combat_termine = true;
            let fin = EtatSim::depuis(&sim);
            sim.mode = crate::Mode::Exploration;
            for etat in [fin, EtatSim::depuis(&sim)] {
                ecrire_message(&mut flux, &MessageServeur::Etat(Box::new(etat))).unwrap();
            }
        });

        let mut client = ClientReseau::connecter(&adresse, &inscription("Alice")).unwrap();
        thread::sleep(Duration::from_millis(300));
        client.mettre_a_jour();
        assert!(client.etat.as_ref().is_some_and(|e| e.combat.is_some()));
        attendre(&mut client, |c| {
            c.etat.as_ref().is_some_and(|e| e.combat.is_none())
        });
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

        let mut client = ClientReseau::connecter(&adresse, &inscription("Joueur")).unwrap();
        attendre(&mut client, |c| c.etat.is_some() && !c.connecte);
        assert!(client.envoyer_commande(Commande::FinDeTour).is_err());
    }
}
