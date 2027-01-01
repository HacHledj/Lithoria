//! Lithoria — Étape 5 : rendu 3D (moteur maison wgpu + winit).
//! Règles de combat dans `partie.rs`, données dans `donnees.rs`.

use glam::Vec3;
use mon_jeu_dragon::client::ClientReseau;
use mon_jeu_dragon::donnees::{Emplacement, charger_objets};
use mon_jeu_dragon::editeur::{charger_map, lister_cartes, sauvegarder_map};
use mon_jeu_dragon::formes;
use mon_jeu_dragon::modules::{
    ActionMenu, Module, ModuleHud, ModulesHud, PreferencesHud, TAILLE_BADGES_MAX, TAILLE_BADGES_MIN,
};
use mon_jeu_dragon::moteur3d::Moteur3D;
use mon_jeu_dragon::partie::Partie;
use mon_jeu_dragon::pathfinding::pathfinding_a_star;
use mon_jeu_dragon::personnage::{CHEMIN_SAUVEGARDE, Heros};
use mon_jeu_dragon::reseau::Action;
use mon_jeu_dragon::sort::cases_dans_zone;
use mon_jeu_dragon::{
    CANAUX_CHAT, CanalChat, Commande, MessageChat, Mode, PersistanceFichier, SimState,
};

use mon_jeu_dragon::{Contexte, Grille, Position, TypeCase};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use std::time::Duration;
use std::time::Instant;
use winit::application::ApplicationHandler;
use winit::event::{ElementState, KeyEvent, WindowEvent};
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::window::Window;
mod carte;
mod mise_a_jour;
mod raccourcis;
mod rendu;
mod rendu_frame;
mod saisie;

#[derive(Clone, Copy)]
enum DragSource {
    Panneau,
    Barre(usize),
}

#[derive(Clone)]
struct DragSort {
    source: DragSource,
    nom: String,
    mx: f32,
    my: f32,
    grab_x: f32,
    grab_y: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OptionsGenerales {
    #[serde(default = "og_zoom_actif_defaut")]
    pub zoom_molette_actif: bool,
    #[serde(default = "og_un")]
    pub zoom_molette_sensibilite: f32,
    #[serde(default = "og_vrai")]
    pub rotation_camera_active: bool,
    #[serde(default = "og_vrai")]
    pub rotation_camera_clic_droit: bool,
    #[serde(default = "og_un")]
    pub rotation_camera_sensibilite: f32,
    #[serde(default)]
    pub rotation_camera_inversee: bool,
}

fn og_zoom_actif_defaut() -> bool {
    true
}
fn og_vrai() -> bool {
    true
}
fn og_un() -> f32 {
    1.0
}

impl Default for OptionsGenerales {
    fn default() -> Self {
        Self {
            zoom_molette_actif: true,
            zoom_molette_sensibilite: 1.0,
            rotation_camera_active: true,
            rotation_camera_clic_droit: true,
            rotation_camera_sensibilite: 1.0,
            rotation_camera_inversee: false,
        }
    }
}

struct App {
    moteur: Option<Moteur3D>,
    window: Option<Arc<Window>>,
    sim: SimState,
    // Carte et exploration.
    carte_chemin: String,
    cartes_dispo: Vec<String>,
    index_carte: usize,
    // Cible de déplacement demandée pendant un déplacement en cours :
    // on attend d'arriver à la prochaine case avant de recalculer le chemin.
    // Case d'apparition du joueur sur la carte (retour après une défaite).
    // Animation du monstre (déplacement case par case).
    mode_editeur: bool,
    type_selectionne: TypeCase,
    cursor: Position,
    ctrl_down: bool,
    shift_down: bool,
    alt_down: bool,
    // Combat.
    // Vrai si un sort est sélectionné (mode lancement de sort).
    sort_selectionne: bool,
    // Héros et objets.
    // Modules du HUD (micro menu et panneaux fiche / sorts / inventaire).
    modules: ModulesHud,
    // Modifications en attente dans la fiche (points a ajouter par caracteristique).
    modif_carac: [i32; 6],
    champ_carac: Option<usize>,
    texte_champ: String,
    champ_nouveau: bool,
    message_panneau: String,
    // Historique du chat (messages par canal, ordre chronologique).
    // Compteur global de messages de chat (ordre chronologique).
    // Canaux actifs (cochés) dans le chat.
    // Texte en cours de saisie dans le chat.
    // Vrai si le champ de saisie du chat a le focus.
    // Temps écoulé pour l'animation du curseur de saisie (clignotement).
    temps_ui: f32,
    // Compteur de nouveaux messages par canal masqué (notification).
    // Défilement vertical du module Chat (pixels depuis le haut du contenu).
    chat_scroll: f32,
    // Vrai si le chat suit automatiquement les nouveaux messages (bas).
    chat_auto_scroll: bool,
    // Vrai pendant le glissement de la barre de défilement du chat.
    chat_scroll_dragging: bool,
    // Décalage de saisie sur la barre lors du glissement (pour éviter le saut).
    chat_scroll_grab_offset: f32,
    // Métriques du dernier rendu du chat (pour la molette et la barre).
    chat_msg_top: f32,
    chat_msg_h: f32,
    chat_max_scroll: f32,
    chat_track_x: f32,
    chat_track_y: f32,
    chat_track_h: f32,
    // Multijoueur.
    client: Option<ClientReseau>,
    // Temps.
    dernier_instant: Option<Instant>,
    mouse_pos: (f32, f32),
    // Zoom de la camera (molette de la souris) : 1.0 par defaut.
    zoom_camera: f32,
    camera_yaw: f32,
    souris_droite_maintenue: bool,
    // Options générales.
    zoom_molette_actif: bool,
    zoom_molette_sensibilite: f32,
    rotation_camera_active: bool,
    rotation_camera_clic_droit: bool,
    rotation_camera_sensibilite: f32,
    rotation_camera_inversee: bool,
    // Glissement en cours des curseurs de sensibilité (Options > Général > Jeu).
    options_slider_zoom_actif: bool,
    options_slider_rotation_actif: bool,
    // Index du sort survolé dans la barre de sorts (infobulle).
    sort_survole: Option<usize>,
    // Index du sort survolé dans le panneau Sorts (infobulle).
    sort_survole_panneau: Option<usize>,
    // Onglet actif du panneau Sorts (0 = classe, 1 = communs).
    sorts_onglet: usize,
    // Index de l'objet survolé dans le sac (infobulle).
    objet_survole: Option<usize>,
    // Emplacement d'équipement survolé (infobulle).
    equipement_survole: Option<Emplacement>,
    // Emplacements de la barre de sorts (12 slots, None = vide) — ligne 1.
    barre_sorts: [Option<String>; 12],
    // Emplacements de la barre de sorts — ligne 2.
    barre_sorts2: [Option<String>; 12],
    // Emplacements de la barre de sorts — ligne 3.
    barre_sorts3: [Option<String>; 12],
    // Emplacements de la barre de sorts — deuxième barre, ligne 4.
    barre_sorts4: [Option<String>; 12],
    // Emplacements de la barre de sorts — deuxième barre, ligne 5.
    barre_sorts5: [Option<String>; 12],
    // Emplacements de la barre de sorts — deuxième barre, ligne 6.
    barre_sorts6: [Option<String>; 12],
    // Glisser-déposer d'un sort en cours.
    drag_sort: Option<DragSort>,
    sort_dragging: bool,
    drag_start: (f32, f32),
    // Dernier clic sur une barre de titre (pour le double-clic).
    dernier_clic_titre: Option<(Instant, Module)>,
    // Menu principal (voile noir + menu central).
    menu_principal_ouvert: bool,
    // Fenêtre Options.
    options_ouvert: bool,
    // Onglet actif de la fenêtre Options (0 = Général, 1 = Raccourcis).
    options_onglet: usize,
    // Défilement vertical du contenu de la fenêtre Options (pixels).
    options_scroll: f32,
    // Hauteur totale du contenu de la fenêtre Options (pour le scroll).
    options_contenu_hauteur: f32,
    // Vrai pendant le glissement de la barre de défilement des Options.
    options_scroll_dragging: bool,
    // Décalage de saisie sur la barre lors du glissement (pour éviter le saut).
    options_scroll_grab_offset: f32,
    // Métriques de la barre de défilement des Options (dernier rendu).
    options_track_x: f32,
    options_track_y: f32,
    options_track_h: f32,
    // Catégories ouvertes (développées) par onglet.
    options_cat_general: [bool; 4],
    options_cat_raccourcis: [bool; 8],
    // Raccourcis des 12 emplacements de la barre rapide — ligne 1.
    options_raccourcis: [String; 12],
    // Raccourcis des 12 emplacements de la barre rapide — ligne 2.
    options_raccourcis2: [String; 12],
    // Raccourcis des 12 emplacements de la barre rapide — ligne 3.
    options_raccourcis3: [String; 12],
    // Raccourcis des 12 emplacements de la barre rapide — deuxième barre, ligne 4.
    options_raccourcis4: [String; 12],
    // Raccourcis des 12 emplacements de la barre rapide — deuxième barre, ligne 5.
    options_raccourcis5: [String; 12],
    // Raccourcis des 12 emplacements de la barre rapide — deuxième barre, ligne 6.
    options_raccourcis6: [String; 12],
    options_raccourci_corps_a_corps: String,
    options_raccourci_fin_de_tour: String,
    options_raccourci_fiche_carac: String,
    options_raccourci_ouvrir_inventaire: String,
    options_raccourci_zoom_avant: String,
    options_raccourci_zoom_arriere: String,
    // Index de l'emplacement en cours d'édition (fenêtre Options).
    options_raccourci_actif: Option<usize>,
    // Texte en cours de saisie pour l'emplacement actif.
    options_texte_raccourci: String,
    // Vrai si l'utilisateur vient d'activer le champ (efface au premier caractère).
    options_raccourci_nouveau: bool,
    // Glissement en cours du curseur « Taille badges » du module Vie.
    curseur_taille_badges_actif: bool,
    // Compte à rebours de la phase de placement (en secondes).
}

impl App {
    /// Exécute une action du menu d'options d'un module.
    fn executer_action_menu(&mut self, module: Module, action: ActionMenu) {
        match action {
            ActionMenu::BasculerVerrou => {
                let m = self.modules.get_mut(module);
                m.verrouille = !m.verrouille;
            }
            ActionMenu::BasculerDeuxiemeBarreSorts => {
                let m = self.modules.get_mut(Module::BarreSortsObjets);
                m.barre_sorts_seconde = !m.barre_sorts_seconde;
                let visible = m.barre_sorts_seconde;
                self.modules.afficher(Module::BarreSortsObjets2, visible);
                self.sauvegarder_preferences();
            }
            ActionMenu::BasculerBarreReduite => {
                let m = self.modules.get_mut(module);
                let old_hb = m.hauteur_barre();
                m.barre_reduite = !m.barre_reduite;
                let new_hb = m.hauteur_barre();
                let delta = new_hb - old_hb;
                let (min_w, min_h) = m.taille_minimale();
                if m.barre_a_gauche() {
                    // Barre verticale : c'est la largeur du module qui varie.
                    m.taille.0 = (m.taille.0 + delta).max(min_w);
                } else {
                    m.taille.1 = (m.taille.1 + delta).max(min_h);
                }
                let (sw, sh) = self
                    .moteur
                    .as_ref()
                    .map(|mt| (mt.size.width as f32, mt.size.height as f32))
                    .unwrap_or((1280.0, 720.0));
                let bottom = m.position.1 + m.taille.1;
                if bottom > sh {
                    m.position.1 = (sh - m.taille.1).max(0.0);
                }
                let right = m.position.0 + m.taille.0;
                if right > sw {
                    m.position.0 = (sw - m.taille.0).max(0.0);
                }
            }
            ActionMenu::ReinitialiserTaille => {
                let m = self.modules.get_mut(module);
                m.taille = m.taille_reinitialisation();
                m.deplace = true;
            }
            ActionMenu::ReinitialiserPosition => {
                let (sw, sh) = self
                    .moteur
                    .as_ref()
                    .map(|m| (m.size.width as f32, m.size.height as f32))
                    .unwrap_or((1280.0, 720.0));
                self.modules.placer_par_defaut(module, sw, sh);
            }
            ActionMenu::Fermer => {
                if module.est_panneau() {
                    self.modules.afficher(module, false);
                    self.message_panneau.clear();
                    self.mettre_a_jour_titre();
                }
            }
        }
    }

    /// Vrai si un panneau du héros est ouvert.
    fn panneau_ouvert(&self) -> bool {
        Module::PANNEAUX
            .iter()
            .any(|m| self.modules.get(*m).visible)
    }

    /// Ouvre ou ferme un panneau du héros. Le centre au premier affichage.
    fn basculer_panneau(&mut self, module: Module) {
        let taille_fenetre = self
            .moteur
            .as_ref()
            .map(|m| (m.size.width as f32, m.size.height as f32));
        let etat = self.modules.get_mut(module);
        let ouverture = !etat.visible;
        if ouverture
            && !etat.positionnee
            && let Some((sw, sh)) = taille_fenetre
        {
            etat.centrer(sw, sh);
        }
        etat.visible = ouverture;
        if ouverture && module == Module::FicheHeros {
            let pr = &self.sim.heros.points_repartis;
            self.modif_carac = [
                pr.vitalite as i32,
                pr.force as i32,
                pr.intelligence as i32,
                pr.chance as i32,
                pr.agilite as i32,
                pr.sagesse as i32,
            ];
            self.champ_carac = None;
            self.texte_champ.clear();
            self.champ_nouveau = false;
        }
        self.message_panneau.clear();
        self.mettre_a_jour_titre();
        self.sauvegarder_preferences();
    }

    /// Ferme tous les panneaux du héros.
    fn fermer_panneaux(&mut self) {
        for m in Module::PANNEAUX {
            self.modules.afficher(m, false);
        }
        self.message_panneau.clear();
        self.mettre_a_jour_titre();
        self.sauvegarder_preferences();
    }

    fn update(&mut self, dt: f32) {
        // Temps écoulé pour le clignotement du curseur de saisie.
        self.temps_ui += dt;
        // Normalise la taille des modules selon la barre de titre (réduite ou non).
        for m in self.modules.iter_mut() {
            let min = m.taille_minimale();
            if m.taille.0 < min.0 {
                m.taille.0 = min.0;
            }
            if m.taille.1 < min.1 {
                m.taille.1 = min.1;
            }
        }
        // Avance la simulation headless (chat combat, placement, tour monstre).
        self.sim.tick(dt);
        // Si le sort sélectionné n'est plus lançable (grisé), on le désélectionne.
        if self.sort_selectionne && !self.sim.partie.sort_lancable(&self.sim.partie.sort) {
            self.sort_selectionne = false;
            self.mettre_a_jour_titre();
        }
        const VITESSE: f32 = 4.0;
        match self.sim.mode {
            Mode::Exploration => {
                if self.sim.anim_en_cours {
                    self.sim.progression_anim += VITESSE * dt;
                    'anim: while self.sim.anim_en_cours && self.sim.progression_anim >= 1.0 {
                        if self.sim.etape_anim + 1 >= self.sim.chemin_anim.len() {
                            self.sim.anim_en_cours = false;
                            self.sim.progression_anim = 0.0;
                            // Arrivé au bout : traiter une cible en attente.
                            if let Some(cible) = self.sim.cible_en_attente.take() {
                                let chemin = pathfinding_a_star(
                                    &self.sim.carte,
                                    &self.sim.pos_joueur,
                                    &cible,
                                    &Contexte::Exploration,
                                )
                                .unwrap_or_default();
                                if chemin.is_empty() {
                                    self.sim.message_jeu =
                                        "Case inaccessible (mur/eau).".to_string();
                                } else if chemin.len() >= 2 {
                                    self.sim.chemin_anim = chemin;
                                    self.sim.etape_anim = 0;
                                    self.sim.progression_anim = 0.0;
                                    self.sim.anim_en_cours = true;
                                    self.sim.message_jeu =
                                        format!("Déplacement vers ({}, {}).", cible.x, cible.y);
                                }
                            }
                            break 'anim;
                        }
                        let suivant = self.sim.chemin_anim[self.sim.etape_anim + 1];
                        self.sim.pos_joueur = suivant;
                        self.sim.etape_anim += 1;
                        self.sim.progression_anim -= 1.0;
                        if let Some(mp) = self.sim.monstre_pos
                            && self.sim.pos_joueur.distance_chebyshev(&mp) <= 1
                        {
                            self.sim.partie.demarrer_combat(
                                &self.sim.heros,
                                self.sim.pos_joueur,
                                mp,
                            );
                            self.sim.partie.placer_heros_aleatoire(&self.sim.carte);
                            self.sim.partie.placer_monstre_placement(&self.sim.carte);
                            self.sim.pos_joueur = self.sim.partie.pos_heros;
                            self.sim.monstre_pos = Some(self.sim.partie.pos_monstre);
                            self.sim.placement_timer = 30.0;
                            self.sim.mode = Mode::Combat;
                            self.sim.anim_en_cours = false;
                            self.sim.progression_anim = 0.0;
                            self.sim.cible_en_attente = None;
                            self.sim.hero_visuel = (
                                self.sim.partie.pos_heros.x as f32,
                                self.sim.partie.pos_heros.y as f32,
                            );
                            break 'anim;
                        }
                        if self.sim.mode == Mode::Exploration && self.verifier_sortie() {
                            self.sim.anim_en_cours = false;
                            self.sim.progression_anim = 0.0;
                            self.sim.cible_en_attente = None;
                            self.sim.hero_visuel =
                                (self.sim.pos_joueur.x as f32, self.sim.pos_joueur.y as f32);
                            break 'anim;
                        }
                        // Arrivé à la prochaine case : traiter une cible en attente.
                        if self.sim.mode == Mode::Exploration
                            && let Some(cible) = self.sim.cible_en_attente.take()
                        {
                            let chemin = pathfinding_a_star(
                                &self.sim.carte,
                                &self.sim.pos_joueur,
                                &cible,
                                &Contexte::Exploration,
                            )
                            .unwrap_or_default();
                            if chemin.is_empty() {
                                self.sim.message_jeu = "Case inaccessible (mur/eau).".to_string();
                            } else if chemin.len() >= 2 {
                                self.sim.chemin_anim = chemin;
                                self.sim.etape_anim = 0;
                                self.sim.progression_anim = 0.0;
                                self.sim.anim_en_cours = true;
                                self.sim.message_jeu =
                                    format!("Déplacement vers ({}, {}).", cible.x, cible.y);
                            }
                        }
                        if self.sim.etape_anim + 1 >= self.sim.chemin_anim.len() {
                            self.sim.anim_en_cours = false;
                            self.sim.progression_anim = 0.0;
                        }
                    }
                    if self.sim.mode == Mode::Exploration
                        && self.sim.anim_en_cours
                        && self.sim.etape_anim + 1 < self.sim.chemin_anim.len()
                    {
                        let a = self.sim.chemin_anim[self.sim.etape_anim];
                        let b = self.sim.chemin_anim[self.sim.etape_anim + 1];
                        let t = self.sim.progression_anim.clamp(0.0, 1.0);
                        self.sim.hero_visuel = (
                            a.x as f32 + (b.x as f32 - a.x as f32) * t,
                            a.y as f32 + (b.y as f32 - a.y as f32) * t,
                        );
                    } else if self.sim.mode == Mode::Exploration {
                        self.sim.hero_visuel =
                            (self.sim.pos_joueur.x as f32, self.sim.pos_joueur.y as f32);
                    }
                } else {
                    self.sim.hero_visuel =
                        (self.sim.pos_joueur.x as f32, self.sim.pos_joueur.y as f32);
                }
            }
            Mode::Combat => {
                if self.sim.anim_en_cours {
                    self.sim.progression_anim += VITESSE * dt;
                    'anim: while self.sim.anim_en_cours && self.sim.progression_anim >= 1.0 {
                        if self.sim.etape_anim + 1 >= self.sim.chemin_anim.len() {
                            self.sim.anim_en_cours = false;
                            self.sim.progression_anim = 0.0;
                            // Traiter une cible en attente.
                            if let Some(cible) = self.sim.cible_en_attente.take() {
                                let chemin_ok = self
                                    .sim
                                    .partie
                                    .demander_deplacement(&self.sim.carte, &cible);
                                let path = self.sim.partie.chemin.clone();
                                if path.len() >= 2 {
                                    self.sim.chemin_anim = path;
                                    self.sim.etape_anim = 0;
                                    self.sim.progression_anim = 0.0;
                                    self.sim.anim_en_cours = true;
                                    self.sim.partie.set_message(format!(
                                        "Déplacement vers ({}, {}).",
                                        cible.x, cible.y
                                    ));
                                } else if !chemin_ok && cible != self.sim.partie.pos_heros {
                                    self.sim
                                        .partie
                                        .set_message("Case inaccessible.".to_string());
                                }
                            }
                            break 'anim;
                        }
                        let depuis = self.sim.chemin_anim[self.sim.etape_anim];
                        let vers = self.sim.chemin_anim[self.sim.etape_anim + 1];
                        if !self.sim.partie.avancer_sur(&self.sim.carte, &depuis, &vers) {
                            self.sim.anim_en_cours = false;
                            self.sim.progression_anim = 0.0;
                            self.sim.chemin_anim.clear();
                            self.sim.cible_en_attente = None;
                            break 'anim;
                        }
                        self.sim.etape_anim += 1;
                        self.sim.progression_anim -= 1.0;
                        // Arrivé à la prochaine case : traiter une cible en attente.
                        if let Some(cible) = self.sim.cible_en_attente.take() {
                            let chemin_ok = self
                                .sim
                                .partie
                                .demander_deplacement(&self.sim.carte, &cible);
                            let path = self.sim.partie.chemin.clone();
                            if path.len() >= 2 {
                                self.sim.chemin_anim = path;
                                self.sim.etape_anim = 0;
                                self.sim.progression_anim = 0.0;
                                self.sim.anim_en_cours = true;
                                self.sim.partie.set_message(format!(
                                    "Déplacement vers ({}, {}).",
                                    cible.x, cible.y
                                ));
                            } else if !chemin_ok && cible != self.sim.partie.pos_heros {
                                self.sim
                                    .partie
                                    .set_message("Case inaccessible.".to_string());
                            }
                        }
                        if self.sim.etape_anim + 1 >= self.sim.chemin_anim.len() {
                            self.sim.anim_en_cours = false;
                            self.sim.progression_anim = 0.0;
                        }
                    }
                    if self.sim.anim_en_cours
                        && self.sim.etape_anim + 1 < self.sim.chemin_anim.len()
                    {
                        let a = self.sim.chemin_anim[self.sim.etape_anim];
                        let b = self.sim.chemin_anim[self.sim.etape_anim + 1];
                        let t = self.sim.progression_anim.clamp(0.0, 1.0);
                        self.sim.hero_visuel = (
                            a.x as f32 + (b.x as f32 - a.x as f32) * t,
                            a.y as f32 + (b.y as f32 - a.y as f32) * t,
                        );
                    } else {
                        self.sim.hero_visuel = (
                            self.sim.partie.pos_heros.x as f32,
                            self.sim.partie.pos_heros.y as f32,
                        );
                    }
                } else {
                    let cible = (
                        self.sim.partie.pos_heros.x as f32,
                        self.sim.partie.pos_heros.y as f32,
                    );
                    let dx = cible.0 - self.sim.hero_visuel.0;
                    let dz = cible.1 - self.sim.hero_visuel.1;
                    let t = (10.0 * dt).min(1.0);
                    self.sim.hero_visuel.0 += dx * t;
                    self.sim.hero_visuel.1 += dz * t;
                    // Animation du monstre (déplacement case par case).
                    if self.sim.monstre_anim_en_cours {
                        self.sim.monstre_progression_anim += VITESSE * dt;
                        'manim: while self.sim.monstre_anim_en_cours
                            && self.sim.monstre_progression_anim >= 1.0
                        {
                            if self.sim.monstre_etape_anim + 1 >= self.sim.monstre_chemin_anim.len()
                            {
                                self.sim.monstre_anim_en_cours = false;
                                self.sim.monstre_progression_anim = 0.0;
                                if let Some(pos) = self.sim.monstre_nouvelle_pos.take() {
                                    self.sim.partie.pos_monstre = pos;
                                }
                                self.sim.monstre_chemin_anim.clear();
                                break 'manim;
                            }
                            self.sim.monstre_etape_anim += 1;
                            self.sim.monstre_progression_anim -= 1.0;
                        }
                        if self.sim.monstre_anim_en_cours
                            && self.sim.monstre_etape_anim + 1 < self.sim.monstre_chemin_anim.len()
                        {
                            let a = self.sim.monstre_chemin_anim[self.sim.monstre_etape_anim];
                            let b = self.sim.monstre_chemin_anim[self.sim.monstre_etape_anim + 1];
                            let tt = self.sim.monstre_progression_anim.clamp(0.0, 1.0);
                            self.sim.monstre_visuel = (
                                a.x as f32 + (b.x as f32 - a.x as f32) * tt,
                                a.y as f32 + (b.y as f32 - a.y as f32) * tt,
                            );
                        } else if !self.sim.monstre_anim_en_cours {
                            self.sim.monstre_visuel = (
                                self.sim.partie.pos_monstre.x as f32,
                                self.sim.partie.pos_monstre.y as f32,
                            );
                        }
                    } else {
                        self.sim.monstre_visuel = (
                            self.sim.partie.pos_monstre.x as f32,
                            self.sim.partie.pos_monstre.y as f32,
                        );
                    }
                }
                // Fin de tour demandée pendant l'animation : appliquée une
                // seule fois, quand le déplacement est terminé.
                if !self.sim.anim_en_cours && self.sim.fin_tour_demandee {
                    self.sim.fin_tour_demandee = false;
                    self.sim.cible_en_attente = None;
                    if let Err(refus) = self.sim.appliquer(Commande::FinDeTour) {
                        eprintln!("Commande refusée : {}", refus);
                    }
                }
            }
            Mode::Multijoueur => {
                self.sim.hero_visuel = (0.0, 0.0);
            }
        }
        if let Some(m) = self.moteur.as_mut() {
            let px = self.sim.hero_visuel.0;
            let pz = (self.sim.carte.hauteur as f32 - 1.0) - self.sim.hero_visuel.1;
            m.camera.target = Vec3::new(px, 0.0, pz);
            let d = 8.0 * self.zoom_camera;
            let yaw = self.camera_yaw;
            m.camera.position = Vec3::new(px + d * yaw.sin(), d, pz + d * yaw.cos());
        }
    }

    /// Avance ou recule la camera sur le personnage (molette de la souris).
    fn zoomer_camera(&mut self, delta: f32) {
        let sens = self.zoom_molette_sensibilite;
        self.zoom_camera = (self.zoom_camera - delta * 0.001 * sens).clamp(0.4, 2.5);
    }

    fn sauvegarder_options_generales(&self) {
        let og = OptionsGenerales {
            zoom_molette_actif: self.zoom_molette_actif,
            zoom_molette_sensibilite: self.zoom_molette_sensibilite,
            rotation_camera_active: self.rotation_camera_active,
            rotation_camera_clic_droit: self.rotation_camera_clic_droit,
            rotation_camera_sensibilite: self.rotation_camera_sensibilite,
            rotation_camera_inversee: self.rotation_camera_inversee,
        };
        if let Ok(contenu) = serde_json::to_string_pretty(&og) {
            let _ = std::fs::write("options.json", contenu);
        }
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_none() {
            let attrs = Window::default_attributes()
                .with_title("Lithoria 3D")
                .with_maximized(true);
            let window = match event_loop.create_window(attrs) {
                Ok(w) => Arc::new(w),
                Err(e) => {
                    eprintln!("Impossible de créer la fenêtre : {e}");
                    event_loop.exit();
                    return;
                }
            };
            let moteur = pollster::block_on(Moteur3D::nouveau(window.clone()));
            self.window = Some(window);
            self.moteur = Some(moteur);
        }
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _id: winit::window::WindowId,
        event: WindowEvent,
    ) {
        match event {
            WindowEvent::CloseRequested => {
                self.traiter_fermeture(event_loop);
            }
            WindowEvent::Resized(size) => {
                self.traiter_redimensionnement(size);
            }
            WindowEvent::ModifiersChanged(m) => {
                self.traiter_modifiers(m);
            }
            WindowEvent::KeyboardInput {
                event:
                    KeyEvent {
                        physical_key: PhysicalKey::Code(code),
                        state: ElementState::Pressed,
                        text,
                        ..
                    },
                ..
            } => {
                self.traiter_clavier_presse(code, text);
            }
            WindowEvent::KeyboardInput {
                event:
                    KeyEvent {
                        physical_key: PhysicalKey::Code(code),
                        state: ElementState::Released,
                        ..
                    },
                ..
            } => {
                self.traiter_clavier_relache(code);
            }
            WindowEvent::MouseWheel { delta, .. } => {
                self.traiter_molette(delta);
            }
            WindowEvent::MouseInput {
                state: ElementState::Released,
                button,
                ..
            } => {
                self.traiter_clic_souris_relache(button);
            }
            WindowEvent::CursorMoved { position, .. } => {
                self.traiter_mouvement_souris(position);
            }
            WindowEvent::MouseInput {
                state: ElementState::Pressed,
                button,
                ..
            } => {
                self.traiter_clic_souris_presse(button, event_loop);
            }
            WindowEvent::RedrawRequested => {
                self.traiter_redraw();
            }
            _ => {}
        }
    }
}

fn main() {
    let cartes_dispo = lister_cartes();
    let index_carte: usize = 0;
    let carte = App::nouvelle_carte(&cartes_dispo, index_carte);
    let carte_chemin = if cartes_dispo.is_empty() {
        String::new()
    } else {
        cartes_dispo[0].clone()
    };
    let monstre_pos = Some(carte.position_spawn_monstre());
    let heros = Heros::charger(CHEMIN_SAUVEGARDE).unwrap_or_else(|_| Heros::avec_classe("Dev"));
    let objets = charger_objets();
    let partie = Partie::nouvelle();
    let mut modules = ModulesHud::nouveau();
    modules.ajouter_module(Module::BarreSortsObjets2);
    modules.afficher(Module::MicroMenu, true);
    // Chargement des raccourcis de la barre rapide.
    let mut options_raccourcis: [String; 12] = Default::default();
    let mut options_raccourcis2: [String; 12] = Default::default();
    let mut options_raccourcis3: [String; 12] = Default::default();
    let mut options_raccourcis4: [String; 12] = Default::default();
    let mut options_raccourcis5: [String; 12] = Default::default();
    let mut options_raccourcis6: [String; 12] = Default::default();
    let mut options_raccourci_corps_a_corps: String = "²".to_string();
    let mut options_raccourci_fin_de_tour: String = "Espace".to_string();
    let mut options_raccourci_fiche_carac: String = "C".to_string();
    let mut options_raccourci_ouvrir_inventaire: String = "I".to_string();
    let mut options_raccourci_zoom_avant: String = "+".to_string();
    let mut options_raccourci_zoom_arriere: String = "-".to_string();
    if let Ok(contenu) = std::fs::read_to_string("raccourcis.json")
        && let Ok(vals) = serde_json::from_str::<Vec<String>>(&contenu)
    {
        raccourcis::appliquer_raccourcis(
            &vals,
            &mut options_raccourcis,
            &mut options_raccourcis2,
            &mut options_raccourcis3,
            &mut options_raccourcis4,
            &mut options_raccourcis5,
            &mut options_raccourcis6,
            &mut options_raccourci_corps_a_corps,
            &mut options_raccourci_fin_de_tour,
            &mut options_raccourci_fiche_carac,
            &mut options_raccourci_ouvrir_inventaire,
            &mut options_raccourci_zoom_avant,
            &mut options_raccourci_zoom_arriere,
        );
    }
    // Valeurs par défaut pour les slots 1 à 9.
    for (i, opt) in options_raccourcis.iter_mut().enumerate().take(9) {
        if opt.trim().is_empty() {
            *opt = (i + 1).to_string();
        }
    }
    // Valeurs par défaut pour les slots 10, 11 et 12.
    if options_raccourcis[9].trim().is_empty() {
        options_raccourcis[9] = "0".to_string();
    }
    if options_raccourcis[10].trim().is_empty() {
        options_raccourcis[10] = ")".to_string();
    }
    if options_raccourcis[11].trim().is_empty() {
        options_raccourcis[11] = "=".to_string();
    }
    // Valeurs par défaut pour la ligne 2 : 12 touches de la première ligne de lettres.
    let defaut_ligne2 = ["A", "Z", "E", "R", "T", "Y", "U", "I", "O", "P", "^", "$"];
    for (i, opt) in options_raccourcis2.iter_mut().enumerate() {
        if opt.trim().is_empty() {
            *opt = defaut_ligne2[i].to_string();
        }
    }
    // Valeurs par défaut pour la ligne 3 : 12 touches de la ligne du milieu (AZERTY).
    let defaut_ligne3 = ["Q", "S", "D", "F", "G", "H", "J", "K", "L", "M", "Ù", "*"];
    for (i, opt) in options_raccourcis3.iter_mut().enumerate() {
        if opt.trim().is_empty() {
            *opt = defaut_ligne3[i].to_string();
        }
    }
    if options_raccourci_fin_de_tour.trim().is_empty() {
        options_raccourci_fin_de_tour = "Espace".to_string();
    }
    if options_raccourci_fiche_carac.trim().is_empty() {
        options_raccourci_fiche_carac = "C".to_string();
    }
    if options_raccourci_ouvrir_inventaire.trim().is_empty() {
        options_raccourci_ouvrir_inventaire = "I".to_string();
    }
    // Chargement des emplacements de la barre de sorts.
    let mut barre_sorts: [Option<String>; 12] = [const { None }; 12];
    let mut barre_sorts2: [Option<String>; 12] = [const { None }; 12];
    let mut barre_sorts3: [Option<String>; 12] = [const { None }; 12];
    let mut barre_sorts4: [Option<String>; 12] = [const { None }; 12];
    let mut barre_sorts5: [Option<String>; 12] = [const { None }; 12];
    let mut barre_sorts6: [Option<String>; 12] = [const { None }; 12];
    let mut barre_sorts_charge = false;
    if let Ok(contenu) = std::fs::read_to_string("barre_sorts.json")
        && let Ok(vals) = serde_json::from_str::<Vec<Option<String>>>(&contenu)
    {
        raccourcis::appliquer_barre_sorts(
            &vals,
            &mut barre_sorts,
            &mut barre_sorts2,
            &mut barre_sorts3,
            &mut barre_sorts4,
            &mut barre_sorts5,
            &mut barre_sorts6,
        );
        barre_sorts_charge = true;
    }
    if !barre_sorts_charge {
        // Par défaut : remplir avec les premiers sorts du héros.
        for (i, s) in heros.sorts.iter().take(36).enumerate() {
            let row = i / 12;
            let idx = i % 12;
            match row {
                0 => barre_sorts[idx] = Some(s.clone()),
                1 => barre_sorts2[idx] = Some(s.clone()),
                _ => barre_sorts3[idx] = Some(s.clone()),
            }
        }
    }
    if let Ok(contenu) = std::fs::read_to_string("preferences.json")
        && let Ok(prefs) = serde_json::from_str::<PreferencesHud>(&contenu)
    {
        modules.appliquer_preferences(&prefs);
    }
    // Chargement des options générales.
    let mut options_gen = OptionsGenerales::default();
    if let Ok(contenu) = std::fs::read_to_string("options.json")
        && let Ok(og) = serde_json::from_str::<OptionsGenerales>(&contenu)
    {
        options_gen = og;
    }
    if modules.get(Module::BarreSortsObjets).barre_sorts_seconde {
        modules.afficher(Module::BarreSortsObjets2, true);
    }
    let event_loop = EventLoop::new().expect("Impossible de créer la boucle d'événements");
    let mut app = App {
        moteur: None,
        window: None,
        sim: SimState {
            carte,
            pos_joueur: Position::nouveau(0, 0),
            hero_visuel: (0.0, 0.0),
            chemin_anim: Vec::new(),
            etape_anim: 0,
            progression_anim: 0.0,
            anim_en_cours: false,
            cible_en_attente: None,
            monstre_pos,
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
            objets,
            chat_messages: Vec::new(),
            chat_dernier_seq: 0,
            chat_seq_counter: 0,
            chat_canaux_actifs: [true; 4],
            chat_texte_saisi: String::new(),
            chat_saisie_active: false,
            chat_notif: [0; 4],
            mode: Mode::Exploration,
            monstre_attente: 0.0,
            combat_retourne: false,
            message_jeu: "Explore la carte. Approche le monstre pour combattre !".to_string(),
            placement_timer: 30.0,
            placement_timer_actif: true,
            persistance: Box::new(PersistanceFichier),
        },
        carte_chemin,
        cartes_dispo,
        index_carte,
        mode_editeur: false,
        type_selectionne: TypeCase::Herbe,
        cursor: Position::nouveau(0, 0),
        ctrl_down: false,
        shift_down: false,
        alt_down: false,
        modules,
        modif_carac: [0; 6],
        champ_carac: None,
        texte_champ: String::new(),
        champ_nouveau: false,
        message_panneau: String::new(),
        temps_ui: 0.0,
        chat_scroll: 0.0,
        chat_auto_scroll: true,
        chat_scroll_dragging: false,
        chat_scroll_grab_offset: 0.0,
        chat_msg_top: 0.0,
        chat_msg_h: 0.0,
        chat_max_scroll: 0.0,
        chat_track_x: 0.0,
        chat_track_y: 0.0,
        chat_track_h: 0.0,
        sort_selectionne: false,
        client: None,
        dernier_instant: None,
        mouse_pos: (0.0, 0.0),
        zoom_camera: 1.0,
        camera_yaw: 0.0,
        souris_droite_maintenue: false,
        zoom_molette_actif: options_gen.zoom_molette_actif,
        zoom_molette_sensibilite: options_gen.zoom_molette_sensibilite,
        rotation_camera_active: options_gen.rotation_camera_active,
        rotation_camera_clic_droit: options_gen.rotation_camera_clic_droit,
        rotation_camera_sensibilite: options_gen.rotation_camera_sensibilite,
        rotation_camera_inversee: options_gen.rotation_camera_inversee,
        options_slider_zoom_actif: false,
        options_slider_rotation_actif: false,
        dernier_clic_titre: None,
        sort_survole: None,
        sort_survole_panneau: None,
        sorts_onglet: 0,
        objet_survole: None,
        equipement_survole: None,
        menu_principal_ouvert: false,
        options_ouvert: false,
        options_onglet: 0,
        options_scroll: 0.0,
        options_contenu_hauteur: 0.0,
        options_scroll_dragging: false,
        options_scroll_grab_offset: 0.0,
        options_track_x: 0.0,
        options_track_y: 0.0,
        options_track_h: 0.0,
        options_cat_general: [true; 4],
        options_cat_raccourcis: [true; 8],
        options_raccourcis,
        options_raccourcis2,
        options_raccourcis3,
        options_raccourcis4,
        options_raccourcis5,
        options_raccourcis6,
        options_raccourci_corps_a_corps,
        options_raccourci_fin_de_tour,
        options_raccourci_fiche_carac,
        options_raccourci_ouvrir_inventaire,
        options_raccourci_zoom_avant,
        options_raccourci_zoom_arriere,
        barre_sorts,
        barre_sorts2,
        barre_sorts3,
        barre_sorts4,
        barre_sorts5,
        barre_sorts6,
        drag_sort: None,
        sort_dragging: false,
        drag_start: (0.0, 0.0),
        options_raccourci_actif: None,
        options_texte_raccourci: String::new(),
        options_raccourci_nouveau: false,
        curseur_taille_badges_actif: false,
    };
    if let Err(err) = event_loop.run_app(&mut app) {
        eprintln!(
            "Erreur lors de l'exécution de la boucle d'événements : {}",
            err
        );
    }
}
