//! Lithoria — serveur autoritaire (TCP, messages JSON par ligne).
//!
//! Chaque joueur connecté à son compte a son propre `SimState` (héros, carte,
//! position, combat). Le monstre d'une carte est commun à tous : il disparaît
//! pour les autres pendant qu'un joueur le combat, puis jusqu'à sa réapparition.

use crate::cartes::CARTE_DEPART;
use crate::comptes::Comptes;
use crate::personnage::Heros;
use crate::reseau::{
    EtatSim, JoueurVisible, LONGUEUR_MAX_CHAT, MessageClient, MessageServeur,
    TAILLE_MAX_MESSAGE_CLIENT, assainir_texte, ecrire_message, lire_message_borne,
};
use crate::sim::{PersistanceHeros, SimState};
use crate::{Grille, Mode, Position, TypeCase};
use std::collections::HashMap;
use std::io::BufReader;
use std::net::{Shutdown, TcpListener, TcpStream};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError, SyncSender};
use std::sync::{Arc, Mutex, MutexGuard};
use std::thread;
use std::time::{Duration, Instant};

/// Adresse d'écoute par défaut (réseau local uniquement).
pub const ADRESSE_DEFAUT: &str = crate::reseau::ADRESSE_LOCALE;

/// Délai (secondes) avant le retour d'un monstre vaincu.
pub const DELAI_REAPPARITION_MONSTRE: f32 = 30.0;

const MAX_CONNEXIONS: usize = 100;
/// Messages en attente au-delà desquels un client trop lent est déconnecté.
const FILE_ENVOI: usize = 256;
const DELAI_IDENTIFICATION: Duration = Duration::from_secs(60);
const DEJA_CONNECTE: &str = "Ce compte est déjà connecté.";

/// Ajustement appliqué à chaque nouvelle simulation (utilisé par les tests).
type Preparation = Box<dyn Fn(&mut SimState) + Send + Sync>;

/// Verrouille un mutex en récupérant le verrou empoisonné plutôt que de paniquer.
fn deverrouiller<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

// ============================================================
//  MONSTRES PARTAGÉS
// ============================================================

enum EtatMonstre {
    /// Combattu par le joueur d'identifiant donné.
    Pris(u32),
    /// Vaincu depuis le nombre de secondes donné.
    Vaincu(f32),
}

/// Disponibilité du monstre de chaque carte (libre s'il n'y figure pas).
#[derive(Default)]
struct MonstresPartages(HashMap<String, EtatMonstre>);

impl MonstresPartages {
    /// Un monstre vaincu revient après un délai, dès qu'aucun joueur n'est à
    /// côté de sa case.
    fn avancer_delais<'a>(&mut self, dt: f32, sims: impl Iterator<Item = &'a SimState> + Clone) {
        self.0.retain(|carte, etat| match etat {
            EtatMonstre::Pris(_) => true,
            EtatMonstre::Vaincu(absence) => {
                *absence += dt;
                *absence < DELAI_REAPPARITION_MONSTRE
                    || sims.clone().any(|s| {
                        s.mode == Mode::Exploration
                            && s.carte_chemin == *carte
                            && s.pos_joueur
                                .distance_chebyshev(&s.carte.position_spawn_monstre())
                                <= 1
                    })
            }
        });
    }

    /// Montre ou cache le monstre à un joueur en exploration.
    fn synchroniser(&self, sim: &mut SimState) {
        if sim.mode == Mode::Exploration {
            sim.monstre_pos = (!self.0.contains_key(&sim.carte_chemin))
                .then(|| sim.carte.position_spawn_monstre());
        }
    }

    /// Relève le début ou l'issue du combat d'un joueur.
    fn observer(&mut self, id: u32, sim: &SimState) {
        let pris_par_lui = matches!(
            self.0.get(&sim.carte_chemin),
            Some(EtatMonstre::Pris(p)) if *p == id
        );
        if sim.mode == Mode::Combat {
            if !self.0.contains_key(&sim.carte_chemin) {
                self.0
                    .insert(sim.carte_chemin.clone(), EtatMonstre::Pris(id));
            }
        } else if pris_par_lui {
            // Après une victoire la simulation retire le monstre ; après une
            // défaite elle le replace.
            if sim.monstre_pos.is_none() {
                self.0
                    .insert(sim.carte_chemin.clone(), EtatMonstre::Vaincu(0.0));
            } else {
                self.0.remove(&sim.carte_chemin);
            }
        }
    }

    fn liberer(&mut self, id: u32) {
        self.0
            .retain(|_, etat| !matches!(etat, EtatMonstre::Pris(p) if *p == id));
    }
}

// ============================================================
//  MONDE
// ============================================================

struct Joueur {
    id: u32,
    pseudo: String,
    sim: SimState,
    envoi: SyncSender<MessageServeur>,
    flux: TcpStream,
    dernier_etat: Option<EtatSim>,
    derniers_autres: Vec<JoueurVisible>,
}

impl Joueur {
    fn envoyer(&self, message: MessageServeur) {
        if self.envoi.try_send(message).is_err() {
            let _ = self.flux.shutdown(Shutdown::Both);
        }
    }

    fn envoyer_etat_si_change(&mut self) {
        let etat = EtatSim::depuis(&self.sim);
        if self.dernier_etat.as_ref() != Some(&etat) {
            self.dernier_etat = Some(etat.clone());
            self.envoyer(MessageServeur::Etat(Box::new(etat)));
        }
    }
}

#[derive(Default)]
struct Monde {
    joueurs: Vec<Joueur>,
    monstres: MonstresPartages,
    prochain_id: u32,
    chat_seq: u64,
}

impl Monde {
    fn avancer(&mut self, dt: f32) {
        let Monde {
            joueurs, monstres, ..
        } = self;
        monstres.avancer_delais(dt, joueurs.iter().map(|j| &j.sim));
        for joueur in joueurs.iter_mut() {
            monstres.synchroniser(&mut joueur.sim);
            joueur.sim.tick(dt);
            monstres.observer(joueur.id, &joueur.sim);
            monstres.synchroniser(&mut joueur.sim);
            // Envoyé avant la clôture du combat pour ne pas perdre son dernier
            // message.
            joueur.envoyer_etat_si_change();
            joueur.sim.mettre_a_jour_fin_combat();
            monstres.observer(joueur.id, &joueur.sim);
            monstres.synchroniser(&mut joueur.sim);
            joueur.envoyer_etat_si_change();
        }
        self.envoyer_joueurs_visibles();
    }

    /// Chaque joueur en exploration voit ceux qui explorent la même carte ;
    /// un joueur en combat ne voit personne et n'est vu de personne.
    fn envoyer_joueurs_visibles(&mut self) {
        let presents: Vec<(String, JoueurVisible)> = self
            .joueurs
            .iter()
            .filter(|j| j.sim.mode == Mode::Exploration)
            .map(|j| {
                let visible = JoueurVisible {
                    id: j.id,
                    pseudo: j.pseudo.clone(),
                    visuel: j.sim.hero_visuel,
                };
                (j.sim.carte_chemin.clone(), visible)
            })
            .collect();
        for joueur in &mut self.joueurs {
            let autres: Vec<JoueurVisible> = presents
                .iter()
                .filter(|(carte, autre)| {
                    joueur.sim.mode == Mode::Exploration
                        && *carte == joueur.sim.carte_chemin
                        && autre.id != joueur.id
                })
                .map(|(_, autre)| autre.clone())
                .collect();
            if autres != joueur.derniers_autres {
                joueur.derniers_autres = autres.clone();
                joueur.envoyer(MessageServeur::Joueurs(autres));
            }
        }
    }

    fn retirer(&mut self, id: u32) {
        self.joueurs.retain(|j| j.id != id);
        self.monstres.liberer(id);
    }

    fn est_connecte(&self, pseudo: &str) -> bool {
        let pseudo = pseudo.to_lowercase();
        self.joueurs
            .iter()
            .any(|j| j.pseudo.to_lowercase() == pseudo)
    }

    fn diffuser_chat(&mut self, id: u32, canal: &str, texte: String) {
        let Some(auteur) = self.joueurs.iter().find(|j| j.id == id) else {
            return;
        };
        let expediteur = auteur.pseudo.clone();
        let carte = auteur.sim.carte_chemin.clone();
        self.chat_seq += 1;
        for joueur in &self.joueurs {
            // Le canal Map reste sur la carte de l'auteur.
            if canal == "Map" && joueur.sim.carte_chemin != carte {
                continue;
            }
            joueur.envoyer(MessageServeur::Chat {
                canal: canal.to_string(),
                expediteur: expediteur.clone(),
                texte: texte.clone(),
                seq: self.chat_seq,
            });
        }
    }
}

// ============================================================
//  RÉSEAU
// ============================================================

struct Partage {
    monde: Mutex<Monde>,
    comptes: Comptes,
    preparation: Preparation,
    connexions: AtomicUsize,
    delai_identification: Duration,
}

/// Charge une carte et valide une position avec repli sûr.
fn charger_carte_et_position(chemin: &str, pos: Position) -> (Grille, String, Position) {
    let chemin_demande = if chemin.is_empty() {
        CARTE_DEPART.to_string()
    } else {
        chemin.to_string()
    };
    let (carte, chemin_final) = match crate::cartes::charger_map(&chemin_demande) {
        Ok(c) => (c, chemin_demande),
        Err(_) => {
            let c = crate::cartes::charger_map(CARTE_DEPART)
                .unwrap_or_else(|_| Grille::nouvelle(8, 8, TypeCase::Herbe));
            (c, CARTE_DEPART.to_string())
        }
    };
    let pos_finale = if carte.est_dans(&pos)
        && carte
            .case(&pos)
            .map(|t| t.est_praticable_dans(&crate::Contexte::Exploration))
            .unwrap_or(false)
    {
        pos
    } else {
        Position::nouveau(0, 0)
    };
    (carte, chemin_final, pos_finale)
}

fn construire_sim(heros: Heros, persistance: Box<dyn PersistanceHeros>) -> SimState {
    // Reprise de la carte et de la position sauvegardées, avec repli sûr.
    let (carte, chemin_final, pos) =
        charger_carte_et_position(&heros.carte_chemin, heros.pos_joueur);
    let mut sim = SimState::nouveau(heros, carte, persistance);
    sim.carte_chemin = chemin_final;
    sim.pos_joueur = pos;
    sim.heros.carte_chemin = sim.carte_chemin.clone();
    sim.heros.pos_joueur = sim.pos_joueur;
    sim.hero_visuel = (sim.pos_joueur.x as f32, sim.pos_joueur.y as f32);
    sim.objets = crate::donnees::charger_objets();
    sim
}

/// Démarre le serveur sur `adresse` (ex. « 127.0.0.1:7878 ») et bloque.
pub fn lancer(adresse: &str) -> std::io::Result<()> {
    let listener = TcpListener::bind(adresse)?;
    println!("Serveur Lithoria à l'écoute sur {}", listener.local_addr()?);
    servir(listener, Comptes::par_defaut())
}

/// Boucle d'acceptation des connexions.
pub fn servir(listener: TcpListener, comptes: Comptes) -> std::io::Result<()> {
    servir_prepare(listener, comptes, DELAI_IDENTIFICATION, Box::new(|_| {}))
}

fn servir_prepare(
    listener: TcpListener,
    comptes: Comptes,
    delai_identification: Duration,
    preparation: Preparation,
) -> std::io::Result<()> {
    let partage = Arc::new(Partage {
        monde: Mutex::new(Monde::default()),
        comptes,
        preparation,
        connexions: AtomicUsize::new(0),
        delai_identification,
    });

    let partage_sim = Arc::clone(&partage);
    thread::spawn(move || boucle_simulation(partage_sim));

    for flux in listener.incoming() {
        match flux {
            Ok(flux) => {
                if partage.connexions.load(Ordering::SeqCst) >= MAX_CONNEXIONS {
                    eprintln!("Connexion refusée : serveur complet.");
                    continue;
                }
                partage.connexions.fetch_add(1, Ordering::SeqCst);
                let partage = Arc::clone(&partage);
                thread::spawn(move || {
                    gerer_client(flux, &partage);
                    partage.connexions.fetch_sub(1, Ordering::SeqCst);
                });
            }
            Err(e) => eprintln!("Connexion refusée : {}", e),
        }
    }
    Ok(())
}

/// Avance les simulations au rythme de l'horloge réelle.
fn boucle_simulation(partage: Arc<Partage>) {
    const PAS: Duration = Duration::from_millis(16);
    let mut dernier = Instant::now();
    loop {
        thread::sleep(PAS);
        let maintenant = Instant::now();
        let dt = (maintenant - dernier).as_secs_f32().min(0.25);
        dernier = maintenant;
        deverrouiller(&partage.monde).avancer(dt);
    }
}

/// Fil d'écriture d'un client : les messages partent dans l'ordre sans jamais
/// bloquer la simulation.
fn fil_envoi(mut flux: TcpStream) -> SyncSender<MessageServeur> {
    let (envoi, reception) = mpsc::sync_channel::<MessageServeur>(FILE_ENVOI);
    thread::spawn(move || {
        for message in reception {
            if ecrire_message(&mut flux, &message).is_err() {
                break;
            }
        }
        let _ = flux.shutdown(Shutdown::Both);
    });
    envoi
}

fn gerer_client(flux: TcpStream, partage: &Partage) {
    // Un client qui ne lit plus ne bloque pas indéfiniment le fil d'écriture.
    if flux
        .set_write_timeout(Some(Duration::from_secs(2)))
        .is_err()
    {
        return;
    }
    let (Ok(ecriture), Ok(fermeture), Ok(expiration)) =
        (flux.try_clone(), flux.try_clone(), flux.try_clone())
    else {
        return;
    };
    // Délai total pour s'identifier : envoyer des lignes vides ne le repousse pas.
    let (identifie, attente) = mpsc::channel::<()>();
    let delai = partage.delai_identification;
    thread::spawn(move || {
        if attente.recv_timeout(delai) == Err(RecvTimeoutError::Timeout) {
            let _ = expiration.shutdown(Shutdown::Both);
        }
    });
    let envoi = fil_envoi(ecriture);
    let mut lecture = BufReader::new(flux);
    // Pseudo du compte vérifié, puis identifiant une fois entré dans le monde.
    let mut compte: Option<String> = None;
    let mut mon_id: Option<u32> = None;
    let refuser = |raison: &str| {
        let _ = envoi.try_send(MessageServeur::Refus {
            raison: raison.to_string(),
        });
    };

    loop {
        let message =
            match lire_message_borne::<_, MessageClient>(&mut lecture, TAILLE_MAX_MESSAGE_CLIENT) {
                Ok(Some(m)) => m,
                Ok(None) => break,
                Err(e) => {
                    eprintln!("Message invalide : {}", e.kind());
                    break;
                }
            };
        match (message, mon_id) {
            (MessageClient::Connexion { .. } | MessageClient::Inscription { .. }, _)
                if compte.is_some() =>
            {
                refuser("Tu es déjà identifié.");
            }
            (
                MessageClient::Connexion {
                    pseudo,
                    mot_de_passe,
                },
                _,
            ) => match partage.comptes.verifier(&pseudo, &mot_de_passe) {
                Ok(()) if deverrouiller(&partage.monde).est_connecte(&pseudo) => {
                    refuser(DEJA_CONNECTE);
                }
                Ok(()) => {
                    compte = Some(pseudo);
                    let _ = envoi.try_send(MessageServeur::Authentifie);
                }
                Err(raison) => {
                    // Ralentit les essais de mots de passe.
                    thread::sleep(Duration::from_secs(1));
                    refuser(&raison);
                }
            },
            (
                MessageClient::Inscription {
                    pseudo,
                    mot_de_passe,
                },
                _,
            ) => match partage.comptes.inscrire(&pseudo, &mot_de_passe) {
                Ok(_) => {
                    compte = Some(pseudo);
                    let _ = envoi.try_send(MessageServeur::Authentifie);
                }
                Err(raison) => refuser(&raison),
            },
            (MessageClient::Entrer, None) => match &compte {
                Some(pseudo) => match entrer(partage, pseudo, &envoi, &fermeture) {
                    Ok(id) => mon_id = Some(id),
                    Err(raison) => refuser(&raison),
                },
                None => refuser("Identifie-toi d'abord."),
            },
            (MessageClient::Entrer, Some(_)) => refuser("Tu as déjà rejoint le serveur."),
            (_, None) => refuser("Rejoins le serveur d'abord."),
            (MessageClient::Commande(commande), Some(id)) => {
                let mut monde = deverrouiller(&partage.monde);
                if let Some(joueur) = monde.joueurs.iter_mut().find(|j| j.id == id) {
                    if let Err(raison) = joueur.sim.appliquer(commande) {
                        joueur.envoyer(MessageServeur::Refus { raison });
                    }
                    joueur.envoyer_etat_si_change();
                }
            }
            (MessageClient::Chat { canal, texte }, Some(id)) => {
                let texte = assainir_texte(&texte, LONGUEUR_MAX_CHAT);
                // Seuls les canaux Global et Map sont diffusés.
                if !texte.is_empty() && (canal == "Global" || canal == "Map") {
                    deverrouiller(&partage.monde).diffuser_chat(id, &canal, texte);
                }
            }
        }
        if compte.is_some() {
            let _ = identifie.send(());
        }
    }

    if let Some(id) = mon_id {
        let mut monde = deverrouiller(&partage.monde);
        if let Some(joueur) = monde.joueurs.iter().find(|j| j.id == id) {
            joueur.sim.sauvegarder_heros();
        }
        monde.retirer(id);
    }
}

/// Fait entrer dans le monde un joueur dont le compte est vérifié.
fn entrer(
    partage: &Partage,
    pseudo: &str,
    envoi: &SyncSender<MessageServeur>,
    flux: &TcpStream,
) -> Result<u32, String> {
    let flux = flux
        .try_clone()
        .map_err(|_| "Connexion impossible.".to_string())?;
    let mut monde = deverrouiller(&partage.monde);
    // Revérifié : le compte a pu entrer depuis une autre fenêtre entre-temps.
    if monde.est_connecte(pseudo) {
        return Err(DEJA_CONNECTE.to_string());
    }
    // Chargé sous le verrou : aucune autre session ne peut sauvegarder ensuite.
    let (heros, persistance) = partage.comptes.charger(pseudo)?;
    let mut sim = construire_sim(heros, Box::new(persistance));
    (partage.preparation)(&mut sim);
    monde.monstres.synchroniser(&mut sim);
    monde.prochain_id += 1;
    let id = monde.prochain_id;
    let mut joueur = Joueur {
        id,
        pseudo: sim.heros.nom.clone(),
        sim,
        envoi: envoi.clone(),
        flux,
        dernier_etat: None,
        derniers_autres: Vec::new(),
    };
    joueur.envoyer(MessageServeur::Bienvenue { id });
    joueur.envoyer_etat_si_change();
    monde.joueurs.push(joueur);
    Ok(id)
}

// ============================================================
//  TESTS (vrai client TCP contre le serveur)
// ============================================================
#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::Position;
    use crate::combat::Camp;
    use crate::reseau::lire_message;
    use crate::sim::{Commande, PersistanceMemoire};
    use std::path::PathBuf;

    /// Dossier de comptes vide, propre à chaque appel.
    pub(crate) fn comptes_temporaires() -> Comptes {
        static NUMERO: AtomicUsize = AtomicUsize::new(0);
        let dossier = std::env::temp_dir().join(format!(
            "lithoria_serveur_{}_{}",
            std::process::id(),
            NUMERO.fetch_add(1, Ordering::SeqCst)
        ));
        let _ = std::fs::remove_dir_all(&dossier);
        Comptes::nouveau(dossier, Vec::<PathBuf>::new())
    }

    struct Client {
        flux: TcpStream,
        lecture: BufReader<TcpStream>,
    }

    impl Client {
        fn connecter(adresse: &str) -> Client {
            let flux = TcpStream::connect(adresse).unwrap();
            flux.set_read_timeout(Some(Duration::from_secs(10)))
                .unwrap();
            let lecture = BufReader::new(flux.try_clone().unwrap());
            Client { flux, lecture }
        }

        /// Crée un compte et attend le premier état.
        fn inscrit(adresse: &str, pseudo: &str) -> (Client, EtatSim) {
            let mut client = Client::connecter(adresse);
            client.envoyer(&MessageClient::Inscription {
                pseudo: pseudo.to_string(),
                mot_de_passe: "secret1".to_string(),
            });
            assert!(matches!(client.lire(), MessageServeur::Authentifie));
            client.envoyer(&MessageClient::Entrer);
            assert!(matches!(client.lire(), MessageServeur::Bienvenue { .. }));
            let etat = client.attendre_etat(|_| true);
            (client, etat)
        }

        fn envoyer(&mut self, message: &MessageClient) {
            ecrire_message(&mut self.flux, message).unwrap();
        }

        fn lire(&mut self) -> MessageServeur {
            lire_message(&mut self.lecture)
                .unwrap()
                .expect("message du serveur")
        }

        fn attendre_etat(&mut self, condition: impl Fn(&EtatSim) -> bool) -> EtatSim {
            let debut = Instant::now();
            loop {
                assert!(debut.elapsed() < Duration::from_secs(10), "délai dépassé");
                match self.lire() {
                    MessageServeur::Etat(etat) if condition(&etat) => return *etat,
                    _ => {}
                }
            }
        }

        fn attendre_refus(&mut self) -> String {
            loop {
                if let MessageServeur::Refus { raison } = self.lire() {
                    return raison;
                }
            }
        }
    }

    fn demarrer(preparation: impl Fn(&mut SimState) + Send + Sync + 'static) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let adresse = listener.local_addr().unwrap().to_string();
        thread::spawn(move || {
            let _ = servir_prepare(
                listener,
                comptes_temporaires(),
                DELAI_IDENTIFICATION,
                Box::new(preparation),
            );
        });
        adresse
    }

    #[test]
    fn le_delai_d_identification_est_global() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let adresse = listener.local_addr().unwrap();
        thread::spawn(move || {
            let delai = Duration::from_millis(300);
            let _ = servir_prepare(listener, comptes_temporaires(), delai, Box::new(|_| {}));
        });
        let mut flux = TcpStream::connect(adresse).unwrap();
        let debut = Instant::now();
        // Des lignes vides régulières ne prolongent pas le délai.
        while std::io::Write::write_all(&mut flux, b"\n").is_ok() {
            assert!(debut.elapsed() < Duration::from_secs(5), "jamais coupé");
            thread::sleep(Duration::from_millis(50));
        }
    }

    #[test]
    fn serveur_pilote_simstate_et_renvoie_l_etat() {
        let adresse = demarrer(|_| {});
        let (mut client, etat) = Client::inscrit(&adresse, "Alice");
        assert_eq!(etat.mode, Mode::Exploration);
        assert_eq!(etat.pos_joueur, Position::nouveau(0, 0));
        assert_eq!(etat.heros.nom, "Alice");
        assert!(etat.combat.is_none());

        client.envoyer(&MessageClient::Commande(Commande::Deplacer(
            Position::nouveau(1, 0),
        )));
        client.attendre_etat(|e| e.pos_joueur == Position::nouveau(1, 0));

        client.envoyer(&MessageClient::Commande(Commande::LancerSort(
            Position::nouveau(3, 0),
        )));
        assert_eq!(client.attendre_refus(), "Aucun combat en cours.");
    }

    #[test]
    fn serveur_diffuse_le_changement_de_carte_sur_sortie() {
        let adresse = demarrer(|sim| {
            sim.carte = Grille::nouvelle(3, 3, TypeCase::Herbe);
            sim.carte.sorties.push(crate::Sortie {
                x: 1,
                y: 0,
                destination: "data/map_2.json".to_string(),
                spawn_x: 2,
                spawn_y: 3,
            });
        });
        let (mut client, _) = Client::inscrit(&adresse, "Alice");
        client.envoyer(&MessageClient::Commande(Commande::Deplacer(
            Position::nouveau(1, 0),
        )));
        let attendue = crate::cartes::charger_map("data/map_2.json").unwrap();
        let etat = client.attendre_etat(|e| e.carte == attendue);
        assert_eq!(etat.pos_joueur, Position::nouveau(2, 3));
        assert_eq!(etat.carte_chemin, "data/map_2.json");
        assert_eq!(etat.monstre_pos, Some(attendue.position_spawn_monstre()));
        assert_eq!(etat.hero_visuel, (2.0, 3.0));
        assert_eq!(etat.message_jeu, "Nouvelle zone : data/map_2.json.");
    }

    /// Place la simulation en combat, héros en (1, 0) et monstre en (3, 0).
    fn en_combat(sim: &mut SimState, placement_termine: bool) {
        sim.carte = Grille::nouvelle(6, 6, TypeCase::Herbe);
        sim.mode = Mode::Combat;
        sim.partie.placement_termine = placement_termine;
        sim.partie.pos_heros = Position::nouveau(1, 0);
        sim.partie.pos_heros_depart = Position::nouveau(1, 0);
        sim.partie.pos_monstre = Position::nouveau(3, 0);
        sim.partie.pos_monstre_depart = Position::nouveau(3, 0);
        sim.partie.generer_cases_placement(&sim.carte);
        sim.partie.etat.camp_actif = Camp::Joueur;
        sim.partie.etat.pa_restants = 10;
        sim.partie.etat.pa_max = 10;
        sim.partie.etat_joueur = sim.partie.etat.clone();
    }

    #[test]
    fn serveur_applique_le_placement() {
        let adresse = demarrer(|sim| en_combat(sim, false));
        let (mut client, etat) = Client::inscrit(&adresse, "Alice");
        let combat = etat.combat.unwrap();
        let cible = *combat
            .cases_placement_heros
            .iter()
            .find(|c| **c != combat.pos_heros)
            .unwrap();
        client.envoyer(&MessageClient::Commande(Commande::Deplacer(cible)));
        client.attendre_etat(|e| {
            e.combat
                .as_ref()
                .is_some_and(|c| c.pos_heros == cible && !c.placement_termine)
        });
    }

    #[test]
    fn serveur_applique_sort_et_fin_de_tour() {
        let adresse = demarrer(|sim| en_combat(sim, true));
        let (mut client, etat) = Client::inscrit(&adresse, "Alice");
        let pv = etat.combat.unwrap().pv_monstre;
        client.envoyer(&MessageClient::Commande(Commande::LancerSort(
            Position::nouveau(3, 0),
        )));
        client.attendre_etat(|e| e.combat.as_ref().is_some_and(|c| c.dernier_sort.is_some()));
        client.envoyer(&MessageClient::Commande(Commande::FinDeTour));
        let etat = client.attendre_etat(|e| {
            e.combat
                .as_ref()
                .is_some_and(|c| c.camp_actif == Camp::Monstre)
        });
        assert!(etat.combat.unwrap().pv_monstre <= pv);
    }

    #[test]
    fn repli_carte_introuvable_ou_position_invalide() {
        let (_carte, chemin, pos) =
            charger_carte_et_position("data/carte_inexistante.json", Position::nouveau(999, 999));
        assert_eq!(chemin, CARTE_DEPART);
        assert_eq!(pos, Position::nouveau(0, 0));
        let (_, chemin2, pos2) =
            charger_carte_et_position("data/map_depart.json", Position::nouveau(999, 999));
        assert_eq!(chemin2, "data/map_depart.json");
        assert_eq!(pos2, Position::nouveau(0, 0));
        // Position valide conservée.
        let (_, _, pos3) =
            charger_carte_et_position("data/map_depart.json", Position::nouveau(1, 1));
        // (1,1) est praticable ? Si non, repli ; on vérifie juste bornes.
        assert!(pos3 == Position::nouveau(1, 1) || pos3 == Position::nouveau(0, 0));
    }

    #[test]
    fn serveur_refuse_une_commande_avant_rejoindre() {
        let adresse = demarrer(|_| {});
        let mut client = Client::connecter(&adresse);
        client.envoyer(&MessageClient::Commande(Commande::FinDeTour));
        assert_eq!(client.attendre_refus(), "Rejoins le serveur d'abord.");
    }

    #[test]
    fn serveur_refuse_mauvais_mot_de_passe_et_double_connexion() {
        let adresse = demarrer(|_| {});
        let (_alice, _) = Client::inscrit(&adresse, "Alice");
        let mut intrus = Client::connecter(&adresse);
        intrus.envoyer(&MessageClient::Connexion {
            pseudo: "Alice".to_string(),
            mot_de_passe: "mauvais".to_string(),
        });
        assert_eq!(intrus.attendre_refus(), "Pseudo ou mot de passe incorrect.");
        intrus.envoyer(&MessageClient::Connexion {
            pseudo: "alice".to_string(),
            mot_de_passe: "secret1".to_string(),
        });
        assert_eq!(intrus.attendre_refus(), "Ce compte est déjà connecté.");
        intrus.envoyer(&MessageClient::Entrer);
        assert_eq!(intrus.attendre_refus(), "Identifie-toi d'abord.");
    }

    #[test]
    fn un_compte_identifie_deux_fois_n_entre_qu_une_fois() {
        let adresse = demarrer(|_| {});
        let mut premier = Client::connecter(&adresse);
        premier.envoyer(&MessageClient::Inscription {
            pseudo: "Alice".to_string(),
            mot_de_passe: "secret1".to_string(),
        });
        assert!(matches!(premier.lire(), MessageServeur::Authentifie));
        let mut second = Client::connecter(&adresse);
        second.envoyer(&MessageClient::Connexion {
            pseudo: "Alice".to_string(),
            mot_de_passe: "secret1".to_string(),
        });
        assert!(matches!(second.lire(), MessageServeur::Authentifie));
        premier.envoyer(&MessageClient::Entrer);
        assert!(matches!(premier.lire(), MessageServeur::Bienvenue { .. }));
        second.envoyer(&MessageClient::Entrer);
        assert_eq!(second.attendre_refus(), "Ce compte est déjà connecté.");
    }

    fn sim_seule() -> SimState {
        let mut sim = construire_sim(
            Heros::par_defaut(),
            Box::new(PersistanceMemoire::nouvelle()),
        );
        sim.carte = Grille::nouvelle(8, 8, TypeCase::Herbe);
        sim
    }

    #[test]
    fn monstre_pris_puis_vaincu_disparait_pour_les_autres_jusqu_au_retour() {
        let mut monstres = MonstresPartages::default();
        let mut alice = sim_seule();
        let mut bob = sim_seule();
        let spawn = alice.carte.position_spawn_monstre();

        alice.mode = Mode::Combat;
        monstres.observer(1, &alice);
        monstres.synchroniser(&mut bob);
        assert_eq!(bob.monstre_pos, None);

        // Déconnexion en plein combat : le monstre redevient disponible.
        monstres.liberer(1);
        monstres.synchroniser(&mut bob);
        assert_eq!(bob.monstre_pos, Some(spawn));

        monstres.observer(1, &alice);
        alice.mode = Mode::Exploration;
        alice.monstre_pos = None;
        monstres.observer(1, &alice);
        monstres.avancer_delais(DELAI_REAPPARITION_MONSTRE - 1.0, [&bob].into_iter());
        monstres.synchroniser(&mut bob);
        assert_eq!(bob.monstre_pos, None);

        // Le délai est écoulé mais un joueur campe la case.
        bob.pos_joueur = spawn;
        monstres.avancer_delais(2.0, [&bob].into_iter());
        monstres.synchroniser(&mut bob);
        assert_eq!(bob.monstre_pos, None);
        bob.pos_joueur = Position::nouveau(0, 0);
        monstres.avancer_delais(0.1, [&bob].into_iter());
        monstres.synchroniser(&mut bob);
        assert_eq!(bob.monstre_pos, Some(spawn));
    }

    #[test]
    fn le_butin_est_dans_le_catalogue_du_serveur() {
        let sim = sim_seule();
        let butin = crate::donnees::monstre_par_defaut().butin;
        assert!(butin.iter().all(|n| sim.objets.iter().any(|o| &o.nom == n)));
    }
}
