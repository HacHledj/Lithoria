//! Lithoria — état de simulation headless (sans wgpu/winit).
//!
//! Ce module isole la vérité du jeu (carte, positions, combat, héros, chat)
//! afin de pouvoir la réutiliser côté serveur/MMO. Aucune dépendance
//! wgpu/winit ici.

use crate::donnees::{Emplacement, Objet, monstre_par_defaut};
use crate::ia::calculer_tour_ia;
use crate::partie::{DELAI_TOUR_MONSTRE, MESSAGE_JEU, Partie};
use crate::pathfinding::pathfinding_a_star;
use crate::personnage::{CHEMIN_SAUVEGARDE, Caracteristiques, Heros, POINTS_PAR_NIVEAU};
use crate::{Contexte, Grille, Position};
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};

// ============================================================
//  Persistance des héros (hors SimState)
// ============================================================

/// Abstraction de la sauvegarde du héros.
///
/// `SimState` ne connaît plus le chemin disque : il appelle ce trait.
/// Le client utilise l'adaptateur fichier ; les tests et le serveur
/// peuvent utiliser l'adaptateur mémoire.
pub trait PersistanceHeros: Send {
    fn sauvegarder(&self, heros: &Heros) -> Result<(), String>;
}

/// Adaptateur fichier : écrit le héros dans un fichier JSON configurable.
/// Par défaut, `sauvegarde.json` (`CHEMIN_SAUVEGARDE`). Le serveur peut
/// utiliser un chemin dédié (ex. `PersistanceFichier::nouveau("sauvegarde_serveur.json")`).
#[derive(Debug, Clone)]
pub struct PersistanceFichier {
    chemin: String,
}

impl PersistanceFichier {
    /// Crée un adaptateur qui écrit le héros dans `chemin`.
    pub fn nouveau(chemin: impl Into<String>) -> Self {
        PersistanceFichier {
            chemin: chemin.into(),
        }
    }

    /// Chemin du fichier de sauvegarde.
    pub fn chemin(&self) -> &str {
        &self.chemin
    }
}

impl Default for PersistanceFichier {
    fn default() -> Self {
        PersistanceFichier::nouveau(CHEMIN_SAUVEGARDE)
    }
}

impl PersistanceHeros for PersistanceFichier {
    fn sauvegarder(&self, heros: &Heros) -> Result<(), String> {
        heros.sauvegarder(&self.chemin)
    }
}

/// Adaptateur mémoire : conserve les appels en mémoire, sans disque.
/// Sert de no-op pour le serveur et de double de test pour compter les appels.
#[derive(Debug, Default, Clone)]
pub struct PersistanceMemoire {
    sauvegardes: Arc<Mutex<Vec<Heros>>>,
}

impl PersistanceMemoire {
    pub fn nouvelle() -> Self {
        Self::default()
    }

    /// Nombre d'appels reçus par `sauvegarder`.
    pub fn nombre_sauvegardes(&self) -> usize {
        self.sauvegardes
            .lock()
            .map(|v| v.len())
            .unwrap_or_else(|e| e.into_inner().len())
    }
}

impl PersistanceHeros for PersistanceMemoire {
    fn sauvegarder(&self, heros: &Heros) -> Result<(), String> {
        let mut sauvegardes = self.sauvegardes.lock().unwrap_or_else(|e| e.into_inner());
        sauvegardes.push(heros.clone());
        Ok(())
    }
}

// ============================================================
//  Types de jeu partagés (extrait de main.rs)
// ============================================================

#[derive(Debug, PartialEq, Eq, Clone, Copy, Serialize, Deserialize)]
pub enum Mode {
    Exploration,
    Combat,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CanalChat {
    Global,
    Map,
    Combat,
    Prive,
}

impl CanalChat {
    pub fn nom(&self) -> &'static str {
        match self {
            CanalChat::Global => "Global",
            CanalChat::Map => "Map",
            CanalChat::Combat => "Combat",
            CanalChat::Prive => "Privé",
        }
    }
    pub fn couleur(&self) -> [f32; 4] {
        match self {
            CanalChat::Global => [0.4, 0.8, 1.0, 1.0],
            CanalChat::Map => [0.4, 1.0, 0.5, 1.0],
            CanalChat::Combat => [1.0, 0.5, 0.4, 1.0],
            CanalChat::Prive => [1.0, 0.85, 0.3, 1.0],
        }
    }
    pub fn depuis_nom(nom: &str) -> Option<CanalChat> {
        match nom {
            "Global" => Some(CanalChat::Global),
            "Map" => Some(CanalChat::Map),
            "Combat" => Some(CanalChat::Combat),
            "Privé" | "Prive" => Some(CanalChat::Prive),
            _ => None,
        }
    }
}

pub const CANAUX_CHAT: [CanalChat; 4] = [
    CanalChat::Global,
    CanalChat::Map,
    CanalChat::Combat,
    CanalChat::Prive,
];

#[derive(Clone)]
pub struct MessageChat {
    pub canal: CanalChat,
    pub expediteur: String,
    pub texte: String,
    pub seq: u64,
}

// ============================================================
//  Commandes (actions acceptées par la simulation)
// ============================================================

/// Action demandée par un joueur (ou par le client réseau plus tard).
/// Sérialisable pour le futur transit réseau.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Commande {
    Deplacer(Position),
    LancerSort(Position),
    FinDeTour,
    ChoisirSort(String),
    Equiper(usize),
    Retirer(Emplacement),
    RepartirPoints(Caracteristiques),
}

// ============================================================
//  SimState
// ============================================================

pub struct SimState {
    // Carte et exploration.
    pub carte: Grille,
    /// Chemin du fichier de la carte actuelle (mis à jour sur une sortie).
    pub carte_chemin: String,
    pub pos_joueur: Position,
    pub hero_visuel: (f32, f32),
    pub chemin_anim: Vec<Position>,
    pub etape_anim: usize,
    pub progression_anim: f32,
    pub anim_en_cours: bool,
    pub cible_en_attente: Option<Position>,
    pub monstre_pos: Option<Position>,
    /// Secondes écoulées depuis la mort du monstre de la carte.
    pub absence_monstre: f32,
    pub pos_spawn: Position,
    pub monstre_visuel: (f32, f32),
    pub monstre_chemin_anim: Vec<Position>,
    pub fin_tour_demandee: bool,
    pub monstre_etape_anim: usize,
    pub monstre_progression_anim: f32,
    pub monstre_anim_en_cours: bool,
    pub monstre_nouvelle_pos: Option<Position>,
    // Combat.
    pub partie: Partie,
    // Héros et objets.
    pub heros: Heros,
    pub objets: Vec<Objet>,
    // Historique du chat.
    pub chat_messages: Vec<MessageChat>,
    pub chat_dernier_seq: u64,
    pub chat_seq_counter: u64,
    pub chat_canaux_actifs: [bool; 4],
    pub chat_texte_saisi: String,
    pub chat_saisie_active: bool,
    pub chat_notif: [u32; 4],
    pub mode: Mode,
    /// Vrai si cette simulation fait autorité (solo / serveur). Faux pour un
    /// client réseau : l'IA du monstre et les timers sont pilotés par le serveur.
    pub autorite_locale: bool,
    pub monstre_attente: f32,
    pub combat_retourne: bool,
    pub message_jeu: String,
    // Compte à rebours de la phase de placement.
    pub placement_timer: f32,
    pub placement_timer_actif: bool,
    /// Sauvegarde du héros (fichier côté client, mémoire en test/serveur).
    pub persistance: Box<dyn PersistanceHeros>,
}

/// Vitesse des animations de déplacement (cases par seconde).
pub const VITESSE_ANIMATION: f32 = 4.0;
/// Délai (secondes) avant le retour d'un monstre vaincu.
pub const DELAI_REAPPARITION_MONSTRE: f32 = 30.0;

impl SimState {
    /// État de jeu neuf en exploration : héros et carte donnés, monstre sur la
    /// case de spawn du monstre. Sert au serveur et aux tests.
    pub fn nouveau(
        heros: Heros,
        carte: Grille,
        persistance: Box<dyn PersistanceHeros>,
    ) -> SimState {
        let partie = Partie::avec_heros(&heros);
        let pos_spawn = Position::nouveau(0, 0);
        let monstre_pos = Some(carte.position_spawn_monstre());
        SimState {
            carte,
            carte_chemin: String::new(),
            pos_joueur: pos_spawn,
            hero_visuel: (pos_spawn.x as f32, pos_spawn.y as f32),
            chemin_anim: Vec::new(),
            etape_anim: 0,
            progression_anim: 0.0,
            anim_en_cours: false,
            cible_en_attente: None,
            monstre_pos,
            absence_monstre: 0.0,
            pos_spawn,
            monstre_visuel: (0.0, 0.0),
            monstre_chemin_anim: Vec::new(),
            fin_tour_demandee: false,
            monstre_etape_anim: 0,
            monstre_progression_anim: 0.0,
            monstre_anim_en_cours: false,
            monstre_nouvelle_pos: None,
            partie,
            heros,
            objets: Vec::new(),
            chat_messages: Vec::new(),
            chat_dernier_seq: 0,
            chat_seq_counter: 0,
            chat_canaux_actifs: [true; 4],
            chat_texte_saisi: String::new(),
            chat_saisie_active: false,
            chat_notif: [0; 4],
            mode: Mode::Exploration,
            autorite_locale: true,
            monstre_attente: 0.0,
            combat_retourne: false,
            message_jeu: "Explore la carte. Approche le monstre pour combattre !".to_string(),
            placement_timer: 30.0,
            placement_timer_actif: true,
            persistance,
        }
    }

    /// Applique une commande de jeu et retourne une erreur si elle est refusée.
    pub fn appliquer(&mut self, commande: Commande) -> Result<(), String> {
        let resultat = match commande {
            Commande::Deplacer(pos) => self.appliquer_deplacement(pos),
            Commande::LancerSort(pos) => self.appliquer_lancer_sort(pos),
            Commande::FinDeTour => self.appliquer_fin_de_tour(),
            Commande::ChoisirSort(nom) => self.choisir_sort(&nom),
            Commande::Equiper(index) => self.equiper(index).map(drop),
            Commande::Retirer(emplacement) => self.retirer(emplacement).map(drop),
            Commande::RepartirPoints(points) => self.repartir_points(points),
        };
        // Synchronise le chat même en cas de refus (set_message a pu être appelé).
        self.synchroniser_chat_combat();
        resultat
    }

    /// Sélectionne le sort que `LancerSort` utilisera.
    pub fn choisir_sort(&mut self, nom: &str) -> Result<(), String> {
        if self.mode != Mode::Combat {
            return Err("Aucun combat en cours.".to_string());
        }
        let Some(sort) = self.partie.sorts.iter().find(|s| s.nom == nom).cloned() else {
            return Err("Sort inconnu.".to_string());
        };
        self.partie.carac_lanceur = self
            .heros
            .stats()
            .caracteristiques
            .get(sort.caracteristique);
        self.partie.sort = sort;
        Ok(())
    }

    pub fn equiper(&mut self, index: usize) -> Result<String, String> {
        self.verifier_heros_modifiable()?;
        let message = self.heros.equiper(index)?;
        self.heros_modifie();
        Ok(message)
    }

    pub fn retirer(&mut self, emplacement: Emplacement) -> Result<String, String> {
        self.verifier_heros_modifiable()?;
        let message = self.heros.retirer(emplacement)?;
        self.heros_modifie();
        Ok(message)
    }

    /// Équipement et caractéristiques ne changent qu'en exploration ou pendant
    /// la phase de placement.
    fn verifier_heros_modifiable(&self) -> Result<(), String> {
        if self.mode == Mode::Combat
            && (self.partie.placement_termine || self.partie.combat_termine)
        {
            return Err("Impossible pendant le combat.".to_string());
        }
        Ok(())
    }

    fn heros_modifie(&mut self) {
        if self.mode == Mode::Combat {
            self.partie.actualiser_heros(&self.heros);
        }
        self.sauvegarder_heros();
    }

    /// Remplace la répartition des points de caractéristiques, dans la limite
    /// des points acquis.
    pub fn repartir_points(&mut self, points: Caracteristiques) -> Result<(), String> {
        self.verifier_heros_modifiable()?;
        let total = |c: &Caracteristiques| {
            [
                c.force,
                c.agilite,
                c.intelligence,
                c.chance,
                c.vitalite,
                c.sagesse,
            ]
            .iter()
            .map(|&v| u64::from(v))
            .sum::<u64>()
        };
        let disponibles = total(&self.heros.points_repartis) + u64::from(self.heros.points_carac);
        let Some(restants) = disponibles.checked_sub(total(&points)) else {
            return Err("Pas assez de points de caractéristiques.".to_string());
        };
        self.heros.points_carac = restants as u32;
        self.heros.points_repartis = points;
        self.heros_modifie();
        Ok(())
    }

    fn sauvegarder_heros(&self) {
        if let Err(e) = self.persistance.sauvegarder(&self.heros) {
            eprintln!("Sauvegarde du héros impossible : {}", e);
        }
    }

    fn appliquer_deplacement(&mut self, pos: Position) -> Result<(), String> {
        match self.mode {
            Mode::Exploration => {
                if !self.carte.est_dans(&pos) {
                    self.message_jeu = "Hors de la carte.".to_string();
                    return Err("Hors de la carte.".to_string());
                }
                // Si un déplacement est en cours, on mémorise la nouvelle cible :
                // le changement de chemin attend l'arrivée à la prochaine case.
                if self.anim_en_cours {
                    self.cible_en_attente = Some(pos);
                    return Ok(());
                }
                let chemin =
                    pathfinding_a_star(&self.carte, &self.pos_joueur, &pos, &Contexte::Exploration)
                        .unwrap_or_default();
                if chemin.is_empty() {
                    self.message_jeu = "Case inaccessible (mur/eau).".to_string();
                    return Err("Case inaccessible (mur/eau).".to_string());
                }
                if chemin.len() >= 2 {
                    self.chemin_anim = chemin;
                    self.etape_anim = 0;
                    self.progression_anim = 0.0;
                    self.anim_en_cours = true;
                    self.message_jeu = format!("Déplacement vers ({}, {}).", pos.x, pos.y);
                }
                Ok(())
            }
            Mode::Combat => {
                if self.partie.combat_termine {
                    return Err("Déplacement indisponible.".to_string());
                }
                // Phase de placement : repositionnement du héros sans coût.
                if !self.partie.placement_termine {
                    if !self.carte.est_dans(&pos) {
                        self.partie
                            .set_message("Clic hors de la carte !".to_string());
                        return Err("Clic hors de la carte !".to_string());
                    }
                    if self.partie.placer_heros(&self.carte, &pos) {
                        self.partie
                            .set_message("Position de départ mise à jour.".to_string());
                        return Ok(());
                    } else {
                        self.partie
                            .set_message("Case de placement invalide.".to_string());
                        return Err("Case de placement invalide.".to_string());
                    }
                }
                if !self.partie.etat.est_tour_joueur() {
                    self.partie.set_message("Attends ton tour !".to_string());
                    return Err("Attends ton tour !".to_string());
                }
                if !self.carte.est_dans(&pos) {
                    self.partie
                        .set_message("Clic hors de la carte !".to_string());
                    return Err("Clic hors de la carte !".to_string());
                }
                if self.anim_en_cours {
                    if self.partie.cases_de_deplacement(&self.carte).contains(&pos) {
                        self.cible_en_attente = Some(pos);
                        Ok(())
                    } else {
                        self.partie.set_message("Case inaccessible.".to_string());
                        Err("Case inaccessible.".to_string())
                    }
                } else {
                    let chemin_ok = self.partie.demander_deplacement(&self.carte, &pos);
                    let path = self.partie.chemin.clone();
                    if path.len() >= 2 {
                        self.chemin_anim = path;
                        self.etape_anim = 0;
                        self.progression_anim = 0.0;
                        self.anim_en_cours = true;
                        self.partie
                            .set_message(format!("Déplacement vers ({}, {}).", pos.x, pos.y));
                        Ok(())
                    } else if !chemin_ok && pos != self.partie.pos_heros {
                        self.partie.set_message("Case inaccessible.".to_string());
                        Err("Case inaccessible.".to_string())
                    } else {
                        Ok(())
                    }
                }
            }
        }
    }

    fn appliquer_lancer_sort(&mut self, pos: Position) -> Result<(), String> {
        if self.mode != Mode::Combat || self.partie.combat_termine {
            return Err("Aucun combat en cours.".to_string());
        }
        if !self.partie.placement_termine {
            let refus = "Phase de placement : cliquez sur Prêt.";
            self.partie.set_message(refus.to_string());
            return Err(refus.to_string());
        }
        if !self.partie.etat.est_tour_joueur() {
            let refus = "Attends ton tour !";
            self.partie.set_message(refus.to_string());
            return Err(refus.to_string());
        }
        if let Some(refus) = self.partie.refus_de_lancer(&self.carte, &pos) {
            self.partie.set_message(refus.clone());
            return Err(refus);
        }
        // Un sort lancé interrompt l'animation de déplacement en cours :
        // on recale le héros visuel sur sa position de combat.
        if self.anim_en_cours {
            self.anim_en_cours = false;
            self.progression_anim = 0.0;
            self.chemin_anim.clear();
            self.hero_visuel = (
                self.partie.pos_heros.x as f32,
                self.partie.pos_heros.y as f32,
            );
        }
        self.partie.lancer_sort(&self.carte, &pos);
        Ok(())
    }

    fn appliquer_fin_de_tour(&mut self) -> Result<(), String> {
        if self.mode != Mode::Combat || self.partie.combat_termine {
            return Err("Aucun combat en cours.".to_string());
        }
        if !self.partie.placement_termine {
            self.partie.placement_termine = true;
            self.partie
                .set_message("Prêt ! Le combat commence.".to_string());
            return Ok(());
        }
        if !self.partie.etat.est_tour_joueur() {
            return Err("Attends ton tour !".to_string());
        }
        if self.anim_en_cours {
            // On laisse le déplacement se terminer avant de passer le tour.
            self.fin_tour_demandee = true;
        } else {
            self.cible_en_attente = None;
            self.partie.terminer_tour_joueur();
            self.monstre_attente = 0.0;
        }
        Ok(())
    }

    /// Si le héros se tient sur une sortie (en exploration, hors animation),
    /// charge la carte de destination et met à jour carte, position, spawn et
    /// monstre. Retourne vrai si la carte a changé.
    pub fn verifier_sortie(&mut self) -> bool {
        if self.mode != Mode::Exploration || self.anim_en_cours {
            return false;
        }
        let Some((dest, spawn)) = self.carte.transition_sortie(&self.pos_joueur) else {
            return false;
        };
        match crate::cartes::charger_map(&dest) {
            Ok(nc) => {
                let monstre_pos = Some(nc.position_spawn_monstre());
                self.carte = nc;
                self.carte_chemin = dest.clone();
                self.pos_joueur = spawn;
                self.pos_spawn = spawn;
                self.hero_visuel = (spawn.x as f32, spawn.y as f32);
                self.chemin_anim.clear();
                self.etape_anim = 0;
                self.progression_anim = 0.0;
                self.anim_en_cours = false;
                self.cible_en_attente = None;
                self.monstre_pos = monstre_pos;
                self.monstre_visuel = (0.0, 0.0);
                self.monstre_chemin_anim.clear();
                self.monstre_etape_anim = 0;
                self.monstre_progression_anim = 0.0;
                self.monstre_anim_en_cours = false;
                self.monstre_nouvelle_pos = None;
                self.message_jeu = format!("Nouvelle zone : {}.", dest);
                true
            }
            Err(e) => {
                self.message_jeu = format!("Erreur chargement carte : {}", e);
                false
            }
        }
    }

    /// Avance la simulation d'un pas de temps (logique pure, sans rendu).
    pub fn tick(&mut self, dt: f32) {
        // Compte à rebours de la phase de placement (autorité locale uniquement).
        if self.autorite_locale
            && self.mode == Mode::Combat
            && !self.partie.combat_termine
            && !self.partie.placement_termine
            && self.placement_timer_actif
        {
            self.placement_timer -= dt;
            if self.placement_timer <= 0.0 {
                self.placement_timer = 0.0;
                self.partie.placement_termine = true;
                self.partie
                    .set_message("Temps écoulé : le combat commence.".to_string());
            }
        }
        // Réinitialise le timer à l'entrée d'un nouveau combat.
        if self.mode != Mode::Combat {
            self.placement_timer = 30.0;
        }

        // Garde la sauvegarde du joueur à jour pendant son tour.
        if self.mode == Mode::Combat && self.partie.etat.est_tour_joueur() {
            self.partie.etat_joueur = self.partie.etat.clone();
        }

        if self.autorite_locale
            && self.mode == Mode::Combat
            && !self.partie.combat_termine
            && self.partie.placement_termine
            && !self.partie.etat.est_tour_joueur()
        {
            if !self.partie.monstre_a_joue {
                let tour = calculer_tour_ia(
                    &self.carte,
                    &self.partie.pos_monstre,
                    &self.partie.pos_heros,
                    self.partie.pm_monstre,
                    self.partie.degats_monstre,
                );
                self.partie.pv_heros = (self.partie.pv_heros - tour.degats_infliges as i32).max(0);
                if self.partie.pv_heros == 0 {
                    self.partie.pv_heros = 0;
                    self.partie.combat_termine = true;
                    self.partie.set_message("TU AS ÉTÉ VAINCU...".to_string());
                } else {
                    self.partie.set_message(tour.message.clone());
                }
                self.partie.monstre_a_joue = true;
                if tour.chemin.len() >= 2 {
                    self.monstre_chemin_anim = tour.chemin.clone();
                    self.monstre_etape_anim = 0;
                    self.monstre_progression_anim = 0.0;
                    self.monstre_anim_en_cours = true;
                    self.monstre_nouvelle_pos = Some(tour.nouvelle_position);
                    self.monstre_visuel = (
                        self.partie.pos_monstre.x as f32,
                        self.partie.pos_monstre.y as f32,
                    );
                } else {
                    self.partie.pos_monstre = tour.nouvelle_position;
                    self.monstre_visuel = (
                        tour.nouvelle_position.x as f32,
                        tour.nouvelle_position.y as f32,
                    );
                }
                self.monstre_attente = 0.0;
            } else {
                self.monstre_attente += dt;
                if self.monstre_attente >= DELAI_TOUR_MONSTRE {
                    self.partie.fin_tour_monstre();
                }
            }
        }
        if self.mode == Mode::Combat && self.partie.combat_termine {
            self.combat_retourne = true;
        }
        self.avancer_animations(dt);
        // Le changement de carte sur une sortie est décidé par la simulation
        // (serveur comme client local), après l'arrivée sur la case.
        if self.mode == Mode::Exploration {
            self.verifier_sortie();
        }
        self.faire_reapparaitre_monstre(dt);
        // Synchronise le chat de combat en fin de tick (capture aussi les
        // messages posés pendant le tick : IA monstre, timer, animations).
        self.synchroniser_chat_combat();
    }

    /// Le monstre vaincu revient sur sa case après un délai, dès que le héros
    /// n'est pas à côté de celle-ci.
    fn faire_reapparaitre_monstre(&mut self, dt: f32) {
        if self.monstre_pos.is_some() {
            self.absence_monstre = 0.0;
        } else if self.autorite_locale && self.mode == Mode::Exploration {
            self.absence_monstre += dt;
            let spawn = self.carte.position_spawn_monstre();
            if self.absence_monstre >= DELAI_REAPPARITION_MONSTRE
                && self.pos_joueur.distance_chebyshev(&spawn) > 1
            {
                self.monstre_pos = Some(spawn);
            }
        }
    }

    /// Ajoute un message à l'historique du chat (borné) et signale le canal
    /// s'il est masqué.
    pub fn ajouter_message_chat(&mut self, canal: CanalChat, expediteur: String, texte: String) {
        self.chat_seq_counter += 1;
        self.chat_messages.push(MessageChat {
            canal,
            expediteur,
            texte,
            seq: self.chat_seq_counter,
        });
        let i = CANAUX_CHAT.iter().position(|x| *x == canal).unwrap_or(0);
        if !self.chat_canaux_actifs[i] {
            self.chat_notif[i] += 1;
        }
        if self.chat_messages.len() > 200 {
            let excess = self.chat_messages.len() - 200;
            self.chat_messages.drain(0..excess);
        }
    }

    /// Synchronise le dernier message de combat vers l'historique du chat.
    /// N'empile que lorsque la séquence avance (pas de doublon sur les
    /// broadcasts identiques), mais ne déduplique pas par tour/texte : deux
    /// actions identiques dans le même tour donnent deux lignes.
    pub fn synchroniser_chat_combat(&mut self) {
        if self.partie.message_seq != self.chat_dernier_seq {
            if !self.partie.message.is_empty() && self.partie.message != MESSAGE_JEU {
                let texte = self.partie.message.clone();
                self.ajouter_message_chat(CanalChat::Combat, String::new(), texte);
            }
            self.chat_dernier_seq = self.partie.message_seq;
        }
    }

    /// Avance les animations de déplacement, les rencontres et la fin de tour
    /// reportée. Appelée par `tick` : le client et le serveur partagent la même
    /// logique, sans rendu.
    fn avancer_animations(&mut self, dt: f32) {
        match self.mode {
            Mode::Exploration => self.avancer_exploration(dt),
            Mode::Combat => self.avancer_combat(dt),
        }
    }

    fn avancer_exploration(&mut self, dt: f32) {
        if !self.anim_en_cours {
            self.hero_visuel = (self.pos_joueur.x as f32, self.pos_joueur.y as f32);
            return;
        }
        self.progression_anim += VITESSE_ANIMATION * dt;
        'anim: while self.anim_en_cours && self.progression_anim >= 1.0 {
            if self.etape_anim + 1 >= self.chemin_anim.len() {
                self.anim_en_cours = false;
                self.progression_anim = 0.0;
                if let Some(cible) = self.cible_en_attente.take() {
                    let chemin = pathfinding_a_star(
                        &self.carte,
                        &self.pos_joueur,
                        &cible,
                        &Contexte::Exploration,
                    )
                    .unwrap_or_default();
                    if chemin.is_empty() {
                        self.message_jeu = "Case inaccessible (mur/eau).".to_string();
                    } else if chemin.len() >= 2 {
                        self.chemin_anim = chemin;
                        self.etape_anim = 0;
                        self.progression_anim = 0.0;
                        self.anim_en_cours = true;
                        self.message_jeu = format!("Déplacement vers ({}, {}).", cible.x, cible.y);
                    }
                }
                break 'anim;
            }
            let suivant = self.chemin_anim[self.etape_anim + 1];
            self.pos_joueur = suivant;
            self.etape_anim += 1;
            self.progression_anim -= 1.0;
            if self.autorite_locale
                && let Some(mp) = self.monstre_pos
                && self.pos_joueur.distance_chebyshev(&mp) <= 1
            {
                self.partie
                    .demarrer_combat(&self.heros, self.pos_joueur, mp);
                self.partie.placer_heros_aleatoire(&self.carte);
                self.partie.placer_monstre_placement(&self.carte);
                self.pos_joueur = self.partie.pos_heros;
                self.monstre_pos = Some(self.partie.pos_monstre);
                self.placement_timer = 30.0;
                self.mode = Mode::Combat;
                self.anim_en_cours = false;
                self.progression_anim = 0.0;
                self.cible_en_attente = None;
                self.hero_visuel = (
                    self.partie.pos_heros.x as f32,
                    self.partie.pos_heros.y as f32,
                );
                break 'anim;
            }
            // Une sortie de carte arrête le déplacement : `verifier_sortie`
            // charge la nouvelle carte à la fin du tick.
            if self.carte.sortie_a(&self.pos_joueur).is_some() {
                self.anim_en_cours = false;
                self.progression_anim = 0.0;
                self.cible_en_attente = None;
                self.hero_visuel = (self.pos_joueur.x as f32, self.pos_joueur.y as f32);
                break 'anim;
            }
            if let Some(cible) = self.cible_en_attente.take() {
                let chemin = pathfinding_a_star(
                    &self.carte,
                    &self.pos_joueur,
                    &cible,
                    &Contexte::Exploration,
                )
                .unwrap_or_default();
                if chemin.is_empty() {
                    self.message_jeu = "Case inaccessible (mur/eau).".to_string();
                } else if chemin.len() >= 2 {
                    self.chemin_anim = chemin;
                    self.etape_anim = 0;
                    self.progression_anim = 0.0;
                    self.anim_en_cours = true;
                    self.message_jeu = format!("Déplacement vers ({}, {}).", cible.x, cible.y);
                }
            }
            if self.etape_anim + 1 >= self.chemin_anim.len() {
                self.anim_en_cours = false;
                self.progression_anim = 0.0;
            }
        }
        if self.mode == Mode::Exploration
            && self.anim_en_cours
            && self.etape_anim + 1 < self.chemin_anim.len()
        {
            let a = self.chemin_anim[self.etape_anim];
            let b = self.chemin_anim[self.etape_anim + 1];
            let t = self.progression_anim.clamp(0.0, 1.0);
            self.hero_visuel = (
                a.x as f32 + (b.x as f32 - a.x as f32) * t,
                a.y as f32 + (b.y as f32 - a.y as f32) * t,
            );
        } else if self.mode == Mode::Exploration {
            self.hero_visuel = (self.pos_joueur.x as f32, self.pos_joueur.y as f32);
        }
    }

    fn avancer_combat(&mut self, dt: f32) {
        if self.anim_en_cours {
            self.progression_anim += VITESSE_ANIMATION * dt;
            'anim: while self.anim_en_cours && self.progression_anim >= 1.0 {
                if self.etape_anim + 1 >= self.chemin_anim.len() {
                    self.anim_en_cours = false;
                    self.progression_anim = 0.0;
                    if let Some(cible) = self.cible_en_attente.take() {
                        let chemin_ok = self.partie.demander_deplacement(&self.carte, &cible);
                        let path = self.partie.chemin.clone();
                        if path.len() >= 2 {
                            self.chemin_anim = path;
                            self.etape_anim = 0;
                            self.progression_anim = 0.0;
                            self.anim_en_cours = true;
                            self.partie.set_message(format!(
                                "Déplacement vers ({}, {}).",
                                cible.x, cible.y
                            ));
                        } else if !chemin_ok && cible != self.partie.pos_heros {
                            self.partie.set_message("Case inaccessible.".to_string());
                        }
                    }
                    break 'anim;
                }
                let depuis = self.chemin_anim[self.etape_anim];
                let vers = self.chemin_anim[self.etape_anim + 1];
                if !self.partie.avancer_sur(&self.carte, &depuis, &vers) {
                    self.anim_en_cours = false;
                    self.progression_anim = 0.0;
                    self.chemin_anim.clear();
                    self.cible_en_attente = None;
                    break 'anim;
                }
                self.etape_anim += 1;
                self.progression_anim -= 1.0;
                if let Some(cible) = self.cible_en_attente.take() {
                    let chemin_ok = self.partie.demander_deplacement(&self.carte, &cible);
                    let path = self.partie.chemin.clone();
                    if path.len() >= 2 {
                        self.chemin_anim = path;
                        self.etape_anim = 0;
                        self.progression_anim = 0.0;
                        self.anim_en_cours = true;
                        self.partie
                            .set_message(format!("Déplacement vers ({}, {}).", cible.x, cible.y));
                    } else if !chemin_ok && cible != self.partie.pos_heros {
                        self.partie.set_message("Case inaccessible.".to_string());
                    }
                }
                if self.etape_anim + 1 >= self.chemin_anim.len() {
                    self.anim_en_cours = false;
                    self.progression_anim = 0.0;
                }
            }
            if self.anim_en_cours && self.etape_anim + 1 < self.chemin_anim.len() {
                let a = self.chemin_anim[self.etape_anim];
                let b = self.chemin_anim[self.etape_anim + 1];
                let t = self.progression_anim.clamp(0.0, 1.0);
                self.hero_visuel = (
                    a.x as f32 + (b.x as f32 - a.x as f32) * t,
                    a.y as f32 + (b.y as f32 - a.y as f32) * t,
                );
            } else {
                self.hero_visuel = (
                    self.partie.pos_heros.x as f32,
                    self.partie.pos_heros.y as f32,
                );
            }
        } else {
            let cible = (
                self.partie.pos_heros.x as f32,
                self.partie.pos_heros.y as f32,
            );
            let dx = cible.0 - self.hero_visuel.0;
            let dz = cible.1 - self.hero_visuel.1;
            let t = (10.0 * dt).min(1.0);
            self.hero_visuel.0 += dx * t;
            self.hero_visuel.1 += dz * t;
            // Animation du monstre (déplacement case par case).
            if self.monstre_anim_en_cours {
                self.monstre_progression_anim += VITESSE_ANIMATION * dt;
                'manim: while self.monstre_anim_en_cours && self.monstre_progression_anim >= 1.0 {
                    if self.monstre_etape_anim + 1 >= self.monstre_chemin_anim.len() {
                        self.monstre_anim_en_cours = false;
                        self.monstre_progression_anim = 0.0;
                        if let Some(pos) = self.monstre_nouvelle_pos.take() {
                            self.partie.pos_monstre = pos;
                        }
                        self.monstre_chemin_anim.clear();
                        break 'manim;
                    }
                    self.monstre_etape_anim += 1;
                    self.monstre_progression_anim -= 1.0;
                }
                if self.monstre_anim_en_cours
                    && self.monstre_etape_anim + 1 < self.monstre_chemin_anim.len()
                {
                    let a = self.monstre_chemin_anim[self.monstre_etape_anim];
                    let b = self.monstre_chemin_anim[self.monstre_etape_anim + 1];
                    let tt = self.monstre_progression_anim.clamp(0.0, 1.0);
                    self.monstre_visuel = (
                        a.x as f32 + (b.x as f32 - a.x as f32) * tt,
                        a.y as f32 + (b.y as f32 - a.y as f32) * tt,
                    );
                } else if !self.monstre_anim_en_cours {
                    self.monstre_visuel = (
                        self.partie.pos_monstre.x as f32,
                        self.partie.pos_monstre.y as f32,
                    );
                }
            } else {
                self.monstre_visuel = (
                    self.partie.pos_monstre.x as f32,
                    self.partie.pos_monstre.y as f32,
                );
            }
        }
        // Fin de tour demandée pendant l'animation : appliquée une seule fois,
        // quand le déplacement est terminé.
        if !self.anim_en_cours && self.fin_tour_demandee {
            self.fin_tour_demandee = false;
            self.cible_en_attente = None;
            if let Err(refus) = self.appliquer(Commande::FinDeTour) {
                eprintln!("Commande refusée : {}", refus);
            }
        }
    }

    /// Gère le retour automatique après la fin d'un combat (butin, XP, sauvegarde).
    pub fn mettre_a_jour_fin_combat(&mut self) {
        // Un client connecté ne distribue ni XP ni butin : le serveur le fait.
        // La défaite n'est traitée qu'une fois le monstre arrivé à l'écran.
        if self.autorite_locale
            && self.mode == Mode::Combat
            && self.partie.combat_termine
            && self.combat_retourne
            && !self.monstre_anim_en_cours
        {
            if self.partie.pv_monstre <= 0 {
                self.pos_joueur = self.partie.pos_heros;
                self.monstre_pos = None;
                self.mode = Mode::Exploration;
                let monstre = monstre_par_defaut();
                let butin = self.heros.recevoir_butin(&monstre.butin, &self.objets);
                let niveaux = self.heros.gagner_experience(monstre.experience);
                self.sauvegarder_heros();
                let tb = if butin.is_empty() {
                    String::new()
                } else {
                    format!(", butin : {}", butin.join(", "))
                };
                let tn = if niveaux == 0 {
                    String::new()
                } else {
                    format!(
                        " | Niveau {} ! +{} points",
                        self.heros.niveau,
                        niveaux * POINTS_PAR_NIVEAU
                    )
                };
                self.message_jeu = format!(
                    "Monstre vaincu ! +{} XP{}{}. C = fiche | I = inventaire",
                    monstre.experience, tb, tn
                );
            } else {
                self.retour_spawn_apres_mort();
            }
            self.combat_retourne = false;
        }
    }

    pub fn retour_spawn_apres_mort(&mut self) {
        self.mode = Mode::Exploration;
        self.partie.reinitialiser_apres_defaite(&self.heros);
        self.pos_joueur = self.pos_spawn;
        self.hero_visuel = (self.pos_spawn.x as f32, self.pos_spawn.y as f32);
        self.chemin_anim.clear();
        self.etape_anim = 0;
        self.progression_anim = 0.0;
        self.anim_en_cours = false;
        self.cible_en_attente = None;
        self.monstre_pos = Some(self.carte.position_spawn_monstre());
        self.monstre_chemin_anim.clear();
        self.monstre_etape_anim = 0;
        self.monstre_progression_anim = 0.0;
        self.monstre_anim_en_cours = false;
        self.monstre_nouvelle_pos = None;
        self.monstre_attente = 0.0;
        self.combat_retourne = false;
        self.message_jeu = "Tu as été vaincu... Retour au point de départ.".to_string();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::TypeCase;

    fn sim_pour_test(persistance: PersistanceMemoire) -> SimState {
        let heros = Heros::par_defaut();
        let partie = Partie::avec_heros(&heros);
        SimState {
            carte: Grille::nouvelle(8, 8, TypeCase::Herbe),
            carte_chemin: String::new(),
            pos_joueur: Position::nouveau(0, 0),
            hero_visuel: (0.0, 0.0),
            chemin_anim: Vec::new(),
            etape_anim: 0,
            progression_anim: 0.0,
            anim_en_cours: false,
            cible_en_attente: None,
            monstre_pos: None,
            pos_spawn: Position::nouveau(0, 0),
            absence_monstre: 0.0,
            monstre_visuel: (0.0, 0.0),
            monstre_chemin_anim: Vec::new(),
            fin_tour_demandee: false,
            monstre_etape_anim: 0,
            monstre_progression_anim: 0.0,
            monstre_anim_en_cours: false,
            monstre_nouvelle_pos: None,
            partie,
            heros,
            objets: Vec::new(),
            chat_messages: Vec::new(),
            chat_dernier_seq: 0,
            chat_seq_counter: 0,
            chat_canaux_actifs: [true; 4],
            chat_texte_saisi: String::new(),
            chat_saisie_active: false,
            chat_notif: [0; 4],
            mode: Mode::Combat,
            autorite_locale: true,
            monstre_attente: 0.0,
            combat_retourne: true,
            message_jeu: String::new(),
            placement_timer: 30.0,
            placement_timer_actif: true,
            persistance: Box::new(persistance),
        }
    }

    #[test]
    fn client_connecte_ne_distribue_ni_xp_ni_sauvegarde() {
        let persistance = PersistanceMemoire::nouvelle();
        let mut sim = sim_pour_test(persistance.clone());
        sim.autorite_locale = false;
        sim.partie.combat_termine = true;
        sim.partie.pv_monstre = 0;

        sim.mettre_a_jour_fin_combat();
        assert_eq!(persistance.nombre_sauvegardes(), 0);
        assert_eq!(sim.heros.experience, 0);
    }

    #[test]
    fn repartir_points_refuse_plus_que_les_points_acquis() {
        let persistance = PersistanceMemoire::nouvelle();
        let mut sim = sim_pour_test(persistance.clone());
        sim.heros.points_carac = 5;
        let trop = Caracteristiques {
            force: 6,
            ..Default::default()
        };
        assert!(sim.repartir_points(trop).is_err());

        let ok = Caracteristiques {
            force: 2,
            ..Default::default()
        };
        assert!(sim.repartir_points(ok).is_ok());
        assert_eq!(sim.heros.points_carac, 3);
        assert_eq!(persistance.nombre_sauvegardes(), 1);
    }

    #[test]
    fn heros_modifiable_au_placement_mais_plus_apres_pret() {
        let mut sim = sim_pour_test(PersistanceMemoire::nouvelle());
        sim.heros.points_carac = 10;
        sim.partie.placement_termine = false;
        let vitalite = |valeur| Caracteristiques {
            vitalite: valeur,
            ..Default::default()
        };

        sim.repartir_points(vitalite(5)).unwrap();
        assert_eq!(sim.partie.pv_heros_max, sim.heros.stats().pv_max);
        assert_eq!(sim.partie.pv_heros, sim.partie.pv_heros_max);

        sim.partie.placement_termine = true;
        assert!(sim.repartir_points(vitalite(0)).is_err());
        assert!(sim.equiper(0).is_err());
        assert!(sim.retirer(Emplacement::Torse).is_err());
        assert_eq!(sim.heros.points_repartis, vitalite(5));
    }

    #[test]
    fn sort_refuse_derriere_un_mur_meme_a_portee() {
        let mut sim = sim_pour_test(PersistanceMemoire::nouvelle());
        sim.partie.placement_termine = true;
        sim.partie.pos_heros = Position::nouveau(0, 0);
        sim.partie.pos_monstre = Position::nouveau(2, 0);
        for y in 0..8 {
            sim.carte.set_case(&Position::nouveau(1, y), TypeCase::Mur);
        }

        let resultat = sim.appliquer(Commande::LancerSort(Position::nouveau(2, 0)));
        assert!(resultat.is_err());
        assert_eq!(sim.partie.pv_monstre, sim.partie.pv_monstre_max);
    }

    #[test]
    fn sort_choisi_est_celui_qui_est_lance() {
        let mut sim = sim_pour_test(PersistanceMemoire::nouvelle());
        let mut heros = Heros::par_defaut();
        heros.sorts.push("Blizzard".to_string());
        sim.partie = Partie::avec_heros(&heros);
        sim.appliquer(Commande::ChoisirSort("Blizzard".to_string()))
            .unwrap();
        assert_eq!(sim.partie.sort.nom, "Blizzard");
        assert!(
            sim.appliquer(Commande::ChoisirSort("Inconnu".to_string()))
                .is_err()
        );
    }

    #[test]
    fn monstre_reapparait_apres_le_delai() {
        let mut sim = sim_pour_test(PersistanceMemoire::nouvelle());
        sim.mode = Mode::Exploration;
        sim.monstre_pos = None;
        sim.tick(DELAI_REAPPARITION_MONSTRE - 1.0);
        assert_eq!(sim.monstre_pos, None);
        sim.tick(2.0);
        assert_eq!(sim.monstre_pos, Some(sim.carte.position_spawn_monstre()));
    }

    #[test]
    fn victoire_sauvegarde_une_seule_fois() {
        let persistance = PersistanceMemoire::nouvelle();
        let mut sim = sim_pour_test(persistance.clone());
        sim.partie.combat_termine = true;
        sim.partie.pv_monstre = 0;

        sim.mettre_a_jour_fin_combat();
        assert_eq!(persistance.nombre_sauvegardes(), 1);
        assert_eq!(sim.mode, Mode::Exploration);
        assert!(!sim.combat_retourne);

        // Un second appel ne doit rien sauvegarder de plus.
        sim.mettre_a_jour_fin_combat();
        assert_eq!(persistance.nombre_sauvegardes(), 1);
    }

    #[test]
    fn defaite_ne_sauvegarde_pas() {
        let persistance = PersistanceMemoire::nouvelle();
        let mut sim = sim_pour_test(persistance.clone());
        sim.partie.combat_termine = true;
        sim.partie.pv_monstre = 5;
        sim.partie.pv_heros = 0;

        sim.mettre_a_jour_fin_combat();
        assert_eq!(persistance.nombre_sauvegardes(), 0);
        assert_eq!(sim.mode, Mode::Exploration);
        assert!(!sim.combat_retourne);

        sim.mettre_a_jour_fin_combat();
        assert_eq!(persistance.nombre_sauvegardes(), 0);
    }

    #[test]
    fn combat_non_retourne_ne_sauvegarde_pas() {
        let persistance = PersistanceMemoire::nouvelle();
        let mut sim = sim_pour_test(persistance.clone());
        sim.partie.combat_termine = true;
        sim.partie.pv_monstre = 0;
        sim.combat_retourne = false;

        sim.mettre_a_jour_fin_combat();
        assert_eq!(persistance.nombre_sauvegardes(), 0);
        assert_eq!(sim.mode, Mode::Combat);
    }

    #[test]
    fn deplacer_exploration_valide() {
        let persistance = PersistanceMemoire::nouvelle();
        let mut sim = sim_pour_test(persistance.clone());
        sim.mode = Mode::Exploration;
        sim.partie.combat_termine = false;

        let cible = Position::nouveau(2, 0);
        let resultat = sim.appliquer(Commande::Deplacer(cible));
        assert!(resultat.is_ok());
        assert!(sim.anim_en_cours);
        assert!(sim.chemin_anim.len() >= 2);
        assert_eq!(sim.chemin_anim.first(), Some(&Position::nouveau(0, 0)));
        assert_eq!(sim.chemin_anim.last(), Some(&cible));
        assert_eq!(sim.message_jeu, "Déplacement vers (2, 0).");
        assert_eq!(persistance.nombre_sauvegardes(), 0);
    }

    #[test]
    fn deplacer_exploration_hors_carte_invalide() {
        let mut sim = sim_pour_test(PersistanceMemoire::nouvelle());
        sim.mode = Mode::Exploration;

        let resultat = sim.appliquer(Commande::Deplacer(Position::nouveau(99, 99)));
        assert!(resultat.is_err());
        assert!(!sim.anim_en_cours);
        assert_eq!(sim.message_jeu, "Hors de la carte.");
    }

    #[test]
    fn deplacer_exploration_case_inaccessible() {
        let mut sim = sim_pour_test(PersistanceMemoire::nouvelle());
        sim.mode = Mode::Exploration;
        let mur = Position::nouveau(1, 0);
        sim.carte.set_case(&mur, TypeCase::Mur);

        let resultat = sim.appliquer(Commande::Deplacer(mur));
        assert!(resultat.is_err());
        assert!(!sim.anim_en_cours);
        assert_eq!(sim.message_jeu, "Case inaccessible (mur/eau).");
    }

    #[test]
    fn fin_de_tour_valide_la_phase_de_placement() {
        let mut sim = sim_pour_test(PersistanceMemoire::nouvelle());
        sim.partie.placement_termine = false;

        let resultat = sim.appliquer(Commande::FinDeTour);
        assert!(resultat.is_ok());
        assert!(sim.partie.placement_termine);
        assert_eq!(sim.partie.message, "Prêt ! Le combat commence.");
    }

    #[test]
    fn fin_de_tour_passe_la_main_au_monstre() {
        let mut sim = sim_pour_test(PersistanceMemoire::nouvelle());
        sim.partie.placement_termine = true;
        assert!(sim.partie.etat.est_tour_joueur());

        let resultat = sim.appliquer(Commande::FinDeTour);
        assert!(resultat.is_ok());
        assert_eq!(sim.partie.etat.camp_actif, crate::combat::Camp::Monstre);
        assert!(!sim.fin_tour_demandee);
        assert_eq!(sim.monstre_attente, 0.0);
        assert_eq!(sim.partie.message, "Tour du monstre...");
    }

    #[test]
    fn fin_de_tour_differee_pendant_une_animation() {
        let mut sim = sim_pour_test(PersistanceMemoire::nouvelle());
        sim.partie.placement_termine = true;
        sim.anim_en_cours = true;

        let resultat = sim.appliquer(Commande::FinDeTour);
        assert!(resultat.is_ok());
        assert!(sim.fin_tour_demandee);
        assert!(sim.partie.etat.est_tour_joueur());
    }

    #[test]
    fn fin_de_tour_hors_combat_invalide() {
        let mut sim = sim_pour_test(PersistanceMemoire::nouvelle());
        sim.mode = Mode::Exploration;

        let resultat = sim.appliquer(Commande::FinDeTour);
        assert!(resultat.is_err());
    }

    #[test]
    fn lancer_sort_valide() {
        let persistance = PersistanceMemoire::nouvelle();
        let mut sim = sim_pour_test(persistance.clone());
        sim.partie.placement_termine = true;
        sim.partie.pos_monstre = Position::nouveau(3, 0);
        sim.partie.etat.pa_restants = sim.partie.etat.pa_max;
        let pa_avant = sim.partie.etat.pa_restants;
        let pv_avant = sim.partie.pv_monstre;
        let cout = sim.partie.sort.cout_pa;

        let resultat = sim.appliquer(Commande::LancerSort(Position::nouveau(3, 0)));
        assert!(resultat.is_ok());
        assert_eq!(sim.partie.etat.pa_restants, pa_avant - cout);
        assert!(sim.partie.pv_monstre < pv_avant);
        assert_eq!(persistance.nombre_sauvegardes(), 0);
    }

    #[test]
    fn lancer_sort_hors_portee_invalide() {
        let mut sim = sim_pour_test(PersistanceMemoire::nouvelle());
        sim.partie.placement_termine = true;
        let pa_avant = sim.partie.etat.pa_restants;

        let resultat = sim.appliquer(Commande::LancerSort(Position::nouveau(7, 7)));
        assert!(resultat.is_err());
        assert_eq!(sim.partie.etat.pa_restants, pa_avant);
        assert!(sim.partie.message.starts_with("Hors portée"));
    }

    #[test]
    fn lancer_sort_sans_pa_invalide() {
        let mut sim = sim_pour_test(PersistanceMemoire::nouvelle());
        sim.partie.placement_termine = true;
        sim.partie.etat.pa_restants = 0;

        let resultat = sim.appliquer(Commande::LancerSort(Position::nouveau(3, 0)));
        assert_eq!(resultat.unwrap_err(), "Pas assez de PA pour ce sort !");
        assert_eq!(sim.partie.etat.pa_restants, 0);
    }

    #[test]
    fn lancer_sort_hors_tour_invalide() {
        let mut sim = sim_pour_test(PersistanceMemoire::nouvelle());
        sim.partie.placement_termine = true;
        sim.partie.etat.camp_actif = crate::combat::Camp::Monstre;
        let pa_avant = sim.partie.etat.pa_restants;

        let resultat = sim.appliquer(Commande::LancerSort(Position::nouveau(3, 0)));
        assert_eq!(resultat.unwrap_err(), "Attends ton tour !");
        assert_eq!(sim.partie.etat.pa_restants, pa_avant);
    }

    #[test]
    fn deplacer_combat_hors_tour_invalide() {
        let mut sim = sim_pour_test(PersistanceMemoire::nouvelle());
        sim.partie.placement_termine = true;
        sim.partie.etat.camp_actif = crate::combat::Camp::Monstre;

        let resultat = sim.appliquer(Commande::Deplacer(Position::nouveau(1, 0)));
        assert!(resultat.is_err());
        assert!(!sim.anim_en_cours);
    }

    #[test]
    fn nouveau_place_le_heros_et_le_monstre_en_exploration() {
        let carte = Grille::nouvelle(8, 8, TypeCase::Herbe);
        let sim = SimState::nouveau(
            Heros::par_defaut(),
            carte,
            Box::new(PersistanceMemoire::nouvelle()),
        );
        assert_eq!(sim.mode, Mode::Exploration);
        assert_eq!(sim.pos_joueur, Position::nouveau(0, 0));
        assert!(sim.monstre_pos.is_some());
        assert_eq!(sim.heros, Heros::par_defaut());
    }

    #[test]
    fn deplacement_exploration_au_dela_de_3_cases() {
        let mut sim = sim_pour_test(PersistanceMemoire::nouvelle());
        sim.mode = Mode::Exploration;
        sim.monstre_pos = None;
        let cible = Position::nouveau(6, 0);
        assert!(sim.appliquer(Commande::Deplacer(cible)).is_ok());
        for _ in 0..1000 {
            sim.tick(0.016);
            if !sim.anim_en_cours {
                break;
            }
        }
        assert!(!sim.anim_en_cours);
        assert_eq!(sim.pos_joueur, cible);
        assert_eq!(sim.hero_visuel, (6.0, 0.0));
    }

    #[test]
    fn tick_termine_le_deplacement_exploration() {
        let mut sim = sim_pour_test(PersistanceMemoire::nouvelle());
        sim.mode = Mode::Exploration;
        sim.monstre_pos = None;
        assert!(
            sim.appliquer(Commande::Deplacer(Position::nouveau(2, 0)))
                .is_ok()
        );
        for _ in 0..200 {
            sim.tick(0.016);
            if !sim.anim_en_cours {
                break;
            }
        }
        assert!(!sim.anim_en_cours);
        assert_eq!(sim.pos_joueur, Position::nouveau(2, 0));
        assert_eq!(sim.hero_visuel, (2.0, 0.0));
    }

    #[test]
    fn tick_change_de_carte_sur_une_sortie() {
        let mut sim = sim_pour_test(PersistanceMemoire::nouvelle());
        sim.mode = Mode::Exploration;
        sim.monstre_pos = None;
        sim.carte = Grille::nouvelle(3, 3, TypeCase::Herbe);
        sim.carte.sorties.push(crate::Sortie {
            x: 1,
            y: 0,
            destination: "data/map_2.json".to_string(),
            spawn_x: 2,
            spawn_y: 3,
        });
        assert!(
            sim.appliquer(Commande::Deplacer(Position::nouveau(1, 0)))
                .is_ok()
        );
        for _ in 0..200 {
            sim.tick(0.016);
            if !sim.carte_chemin.is_empty() {
                break;
            }
        }
        let attendue = crate::cartes::charger_map("data/map_2.json").unwrap();
        assert_eq!(sim.carte, attendue);
        assert_eq!(sim.carte_chemin, "data/map_2.json");
        assert_eq!(sim.pos_joueur, Position::nouveau(2, 3));
        assert_eq!(sim.pos_spawn, Position::nouveau(2, 3));
        assert_eq!(sim.monstre_pos, Some(attendue.position_spawn_monstre()));
        assert!(!sim.anim_en_cours);
        assert_eq!(sim.mode, Mode::Exploration);
        assert_eq!(sim.message_jeu, "Nouvelle zone : data/map_2.json.");
    }

    #[test]
    fn verifier_sortie_sans_sortie_ne_change_rien() {
        let mut sim = sim_pour_test(PersistanceMemoire::nouvelle());
        sim.mode = Mode::Exploration;
        let carte = sim.carte.clone();
        assert!(!sim.verifier_sortie());
        assert_eq!(sim.carte, carte);
        assert_eq!(sim.pos_joueur, Position::nouveau(0, 0));
    }

    #[test]
    fn persistance_fichier_ecrit_au_chemin_configure() {
        let chemin = std::env::temp_dir().join(format!(
            "lithoria_test_persistance_{}.json",
            std::process::id()
        ));
        let chemin_str = chemin.to_string_lossy().to_string();
        let persistance = PersistanceFichier::nouveau(chemin_str.clone());
        assert_eq!(persistance.chemin(), chemin_str);
        let heros = Heros::par_defaut();
        persistance.sauvegarder(&heros).unwrap();
        let relu = Heros::charger(&chemin_str).unwrap();
        assert_eq!(relu, heros);
        let _ = std::fs::remove_file(&chemin);
    }

    #[test]
    fn tick_applique_la_fin_de_tour_reportee() {
        let mut sim = sim_pour_test(PersistanceMemoire::nouvelle());
        sim.partie.placement_termine = true;
        sim.anim_en_cours = false;
        sim.fin_tour_demandee = true;

        sim.tick(0.016);
        assert!(!sim.fin_tour_demandee);
        assert_eq!(sim.partie.etat.camp_actif, crate::combat::Camp::Monstre);
    }

    #[test]
    fn tour_monstre_ne_produit_pas_de_spam_chat() {
        use crate::combat::Camp;
        let mut sim = sim_pour_test(PersistanceMemoire::nouvelle());
        sim.mode = Mode::Combat;
        sim.partie.placement_termine = true;
        sim.partie.pos_heros = Position::nouveau(1, 0);
        sim.partie.pos_monstre = Position::nouveau(0, 0);
        sim.partie.pv_heros = 100;
        sim.partie.pv_heros_max = 100;
        sim.partie.etat.camp_actif = Camp::Monstre;
        sim.partie.monstre_a_joue = false;
        sim.partie
            .set_message("Le monstre te frappe au corps à corps ! -8 PV".to_string());
        // Simule plusieurs frames consécutives (comme des broadcasts).
        for _ in 0..10 {
            sim.tick(0.016);
        }
        let nb = sim
            .chat_messages
            .iter()
            .filter(|m| m.texte.contains("frappe au corps"))
            .count();
        assert!(nb <= 1, "spam chat détecté : {} messages", nb);
    }

    #[test]
    fn deux_boules_de_feu_meme_tour_deux_messages() {
        let mut sim = sim_pour_test(PersistanceMemoire::nouvelle());
        sim.partie.placement_termine = true;
        sim.partie.pos_monstre = Position::nouveau(3, 0);
        sim.partie.pv_monstre = 1000;
        sim.partie.pv_monstre_max = 1000;
        sim.partie.etat.pa_restants = sim.partie.etat.pa_max;
        let _ = sim.appliquer(Commande::LancerSort(Position::nouveau(3, 0)));
        sim.partie.etat.pa_restants = sim.partie.etat.pa_max;
        let _ = sim.appliquer(Commande::LancerSort(Position::nouveau(3, 0)));
        sim.tick(0.016);
        let nb = sim
            .chat_messages
            .iter()
            .filter(|m| m.texte.contains("Boule de Feu"))
            .count();
        assert_eq!(
            nb, 2,
            "deux boules de feu doivent donner deux messages, obtenu {}",
            nb
        );
    }

    #[test]
    fn deux_case_inaccessible_deux_messages() {
        let mut sim = sim_pour_test(PersistanceMemoire::nouvelle());
        sim.partie.placement_termine = true;
        let _ = sim.appliquer(Commande::Deplacer(Position::nouveau(7, 7)));
        let _ = sim.appliquer(Commande::Deplacer(Position::nouveau(7, 7)));
        sim.tick(0.016);
        let nb = sim
            .chat_messages
            .iter()
            .filter(|m| m.texte == "Case inaccessible.")
            .count();
        assert_eq!(
            nb, 2,
            "deux clics Case inaccessible. doivent donner deux messages, obtenu {}",
            nb
        );
    }

    #[test]
    fn repetition_meme_message_seq_pas_de_doublon() {
        let mut sim = sim_pour_test(PersistanceMemoire::nouvelle());
        sim.partie.message = "foo".to_string();
        sim.partie.message_seq = 7;
        sim.chat_dernier_seq = 7;
        let avant = sim.chat_messages.len();
        for _ in 0..5 {
            sim.tick(0.016);
        }
        assert_eq!(sim.chat_messages.len(), avant);
    }
}
