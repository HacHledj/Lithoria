//! Lithoria — état de simulation headless (sans wgpu/winit).
//!
//! Ce module isole la vérité du jeu (carte, positions, combat, héros, chat)
//! afin de pouvoir la réutiliser côté serveur/MMO. Aucune dépendance
//! wgpu/winit ici.

use crate::donnees::{Objet, monstre_par_defaut};
use crate::ia::calculer_tour_ia;
use crate::partie::{DELAI_TOUR_MONSTRE, MESSAGE_JEU, Partie};
use crate::personnage::{CHEMIN_SAUVEGARDE, Heros, POINTS_PAR_NIVEAU};
use crate::{Grille, Position};
use std::sync::{Arc, Mutex};

// ============================================================
//  Persistance des héros (hors SimState)
// ============================================================

/// Abstraction de la sauvegarde du héros.
///
/// `SimState` ne connaît plus le chemin disque : il appelle ce trait.
/// Le client utilise l'adaptateur fichier ; les tests et le serveur
/// peuvent utiliser l'adaptateur mémoire.
pub trait PersistanceHeros {
    fn sauvegarder(&self, heros: &Heros) -> Result<(), String>;
}

/// Adaptateur fichier local : écrit `sauvegarde.json` via `CHEMIN_SAUVEGARDE`.
#[derive(Debug, Default, Clone, Copy)]
pub struct PersistanceFichier;

impl PersistanceHeros for PersistanceFichier {
    fn sauvegarder(&self, heros: &Heros) -> Result<(), String> {
        heros.sauvegarder(CHEMIN_SAUVEGARDE)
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

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum Mode {
    Exploration,
    Combat,
    Multijoueur,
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
//  SimState
// ============================================================

pub struct SimState {
    // Carte et exploration.
    pub carte: Grille,
    pub pos_joueur: Position,
    pub hero_visuel: (f32, f32),
    pub chemin_anim: Vec<Position>,
    pub etape_anim: usize,
    pub progression_anim: f32,
    pub anim_en_cours: bool,
    pub cible_en_attente: Option<Position>,
    pub monstre_pos: Option<Position>,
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
    pub monstre_attente: f32,
    pub combat_retourne: bool,
    pub message_jeu: String,
    // Compte à rebours de la phase de placement.
    pub placement_timer: f32,
    pub placement_timer_actif: bool,
    /// Sauvegarde du héros (fichier côté client, mémoire en test/serveur).
    pub persistance: Box<dyn PersistanceHeros>,
}

impl SimState {
    /// Avance la simulation d'un pas de temps (logique pure, sans rendu).
    pub fn tick(&mut self, dt: f32) {
        // Synchronise le dernier message de combat vers l'historique du chat.
        if self.partie.message_seq != self.chat_dernier_seq {
            if !self.partie.message.is_empty() && self.partie.message != MESSAGE_JEU {
                self.chat_seq_counter += 1;
                self.chat_messages.push(MessageChat {
                    canal: CanalChat::Combat,
                    expediteur: String::new(),
                    texte: self.partie.message.clone(),
                    seq: self.chat_seq_counter,
                });
                let ci = 2; // index Combat
                if !self.chat_canaux_actifs[ci] {
                    self.chat_notif[ci] += 1;
                }
                if self.chat_messages.len() > 200 {
                    let excess = self.chat_messages.len() - 200;
                    self.chat_messages.drain(0..excess);
                }
            }
            self.chat_dernier_seq = self.partie.message_seq;
        }

        // Compte à rebours de la phase de placement.
        if self.mode == Mode::Combat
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

        if self.mode == Mode::Combat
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
    }

    /// Gère le retour automatique après la fin d'un combat (butin, XP, sauvegarde).
    pub fn mettre_a_jour_fin_combat(&mut self) {
        if self.mode == Mode::Combat && self.partie.combat_termine && self.combat_retourne {
            if self.partie.pv_monstre <= 0 {
                self.pos_joueur = self.partie.pos_heros;
                self.monstre_pos = None;
                self.mode = Mode::Exploration;
                let monstre = monstre_par_defaut();
                let butin = self.heros.recevoir_butin(&monstre.butin, &self.objets);
                let niveaux = self.heros.gagner_experience(monstre.experience);
                let _ = self.persistance.sauvegarder(&self.heros);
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
            pos_joueur: Position::nouveau(0, 0),
            hero_visuel: (0.0, 0.0),
            chemin_anim: Vec::new(),
            etape_anim: 0,
            progression_anim: 0.0,
            anim_en_cours: false,
            cible_en_attente: None,
            monstre_pos: None,
            pos_spawn: Position::nouveau(0, 0),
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
            monstre_attente: 0.0,
            combat_retourne: true,
            message_jeu: String::new(),
            placement_timer: 30.0,
            placement_timer_actif: true,
            persistance: Box::new(persistance),
        }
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
}
