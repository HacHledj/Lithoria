//! Lithoria — Étape 5 : rendu 3D (moteur maison wgpu + winit).
//! Règles de combat dans `partie.rs`, données dans `donnees.rs`.

use glam::Vec3;
use mon_jeu_dragon::client::ClientReseau;
use mon_jeu_dragon::donnees::{Emplacement, Objet, charger_objets, monstre_par_defaut};
use mon_jeu_dragon::editeur::{charger_map, sauvegarder_map, lister_cartes};
use mon_jeu_dragon::modules::{ActionMenu, Module, ModuleHud, ModulesHud, PreferencesHud, TAILLE_BADGES_MAX, TAILLE_BADGES_MIN};
use mon_jeu_dragon::formes;
use mon_jeu_dragon::moteur3d::Moteur3D;
use mon_jeu_dragon::ia::calculer_tour_ia;
use mon_jeu_dragon::partie::{Partie, DELAI_TOUR_MONSTRE, MESSAGE_JEU};
use mon_jeu_dragon::personnage::{CHEMIN_SAUVEGARDE, Heros, POINTS_PAR_NIVEAU};
use mon_jeu_dragon::reseau::Action;
use mon_jeu_dragon::pathfinding::pathfinding_a_star;
use mon_jeu_dragon::sort::cases_dans_zone;

use mon_jeu_dragon::{Contexte, Grille, Position, TypeCase};
use std::sync::Arc;
use std::time::Duration;
use std::time::Instant;
use winit::application::ApplicationHandler;
use winit::event::{ElementState, KeyEvent, WindowEvent};
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::window::Window;

#[derive(PartialEq, Clone, Copy)]
enum Mode {
    Exploration,
    Combat,
    Multijoueur,
}

// Canaux de chat disponibles (ordre d'affichage des boutons cochables).
#[derive(Clone, Copy, PartialEq, Eq)]
enum CanalChat {
    Global,
    Map,
    Combat,
    Prive,
}

impl CanalChat {
    fn nom(&self) -> &'static str {
        match self {
            CanalChat::Global => "Global",
            CanalChat::Map => "Map",
            CanalChat::Combat => "Combat",
            CanalChat::Prive => "Privé",
        }
    }
    fn couleur(&self) -> [f32; 4] {
        match self {
            CanalChat::Global => [0.4, 0.8, 1.0, 1.0],
            CanalChat::Map => [0.4, 1.0, 0.5, 1.0],
            CanalChat::Combat => [1.0, 0.5, 0.4, 1.0],
            CanalChat::Prive => [1.0, 0.85, 0.3, 1.0],
        }
    }
    fn depuis_nom(nom: &str) -> Option<CanalChat> {
        match nom {
            "Global" => Some(CanalChat::Global),
            "Map" => Some(CanalChat::Map),
            "Combat" => Some(CanalChat::Combat),
            "Privé" | "Prive" => Some(CanalChat::Prive),
            _ => None,
        }
    }
}

const CANAUX_CHAT: [CanalChat; 4] = [CanalChat::Global, CanalChat::Map, CanalChat::Combat, CanalChat::Prive];

#[derive(Clone)]
struct MessageChat {
    canal: CanalChat,
    expediteur: String,
    texte: String,
    seq: u64,
}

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

struct App {
    moteur: Option<Moteur3D>,
    window: Option<Arc<Window>>,
    // Carte et exploration.
    carte: Grille,
    carte_chemin: String,
    cartes_dispo: Vec<String>,
    index_carte: usize,
    pos_joueur: Position,
    hero_visuel: (f32, f32),
    chemin_anim: Vec<Position>,
    etape_anim: usize,
    progression_anim: f32,
    anim_en_cours: bool,
    // Cible de déplacement demandée pendant un déplacement en cours :
    // on attend d'arriver à la prochaine case avant de recalculer le chemin.
    cible_en_attente: Option<Position>,
    monstre_pos: Option<Position>,
    // Case d'apparition du joueur sur la carte (retour après une défaite).
    pos_spawn: Position,
    // Animation du monstre (déplacement case par case).
    monstre_visuel: (f32, f32),
    monstre_chemin_anim: Vec<Position>,
    fin_tour_demandee: bool,
    monstre_etape_anim: usize,
    monstre_progression_anim: f32,
    monstre_anim_en_cours: bool,
    monstre_nouvelle_pos: Option<Position>,
    mode_editeur: bool,
    type_selectionne: TypeCase,
    cursor: Position,
    ctrl_down: bool,
    shift_down: bool,
    alt_down: bool,
    // Combat.
    partie: Partie,
    // Vrai si un sort est sélectionné (mode lancement de sort).
    sort_selectionne: bool,
    // Héros et objets.
    heros: Heros,
    objets: Vec<Objet>,
    // Modules du HUD (micro menu et panneaux fiche / sorts / inventaire).
    modules: ModulesHud,
    // Modifications en attente dans la fiche (points a ajouter par caracteristique).
    modif_carac: [i32; 6],
    champ_carac: Option<usize>,
    texte_champ: String,
    champ_nouveau: bool,
    message_jeu: String,
    message_panneau: String,
    // Historique du chat (messages par canal, ordre chronologique).
    chat_messages: Vec<MessageChat>,
    chat_dernier_seq: u64,
    // Compteur global de messages de chat (ordre chronologique).
    chat_seq_counter: u64,
    // Canaux actifs (cochés) dans le chat.
    chat_canaux_actifs: [bool; 4],
    // Texte en cours de saisie dans le chat.
    chat_texte_saisi: String,
    // Vrai si le champ de saisie du chat a le focus.
    chat_saisie_active: bool,
    // Temps écoulé pour l'animation du curseur de saisie (clignotement).
    temps_ui: f32,
    // Compteur de nouveaux messages par canal masqué (notification).
    chat_notif: [u32; 4],
    // Défilement vertical du module Chat (pixels depuis le haut du contenu).
    chat_scroll: f32,
    // Vrai si le chat suit automatiquement les nouveaux messages (bas).
    chat_auto_scroll: bool,
    // Vrai pendant le glissement de la barre de défilement du chat.
    chat_scroll_dragging: bool,
    // Métriques du dernier rendu du chat (pour la molette et la barre).
    chat_msg_top: f32,
    chat_msg_h: f32,
    chat_max_scroll: f32,
    chat_track_x: f32,
    chat_track_y: f32,
    chat_track_h: f32,
    mode: Mode,
    monstre_attente: f32,
    combat_retourne: bool,
    // Multijoueur.
    client: Option<ClientReseau>,
    // Temps.
    dernier_instant: Option<Instant>,
    mouse_pos: (f32, f32),
    // Zoom de la camera (molette de la souris) : 1.0 par defaut.
    zoom_camera: f32,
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
    options_raccourci_corps_a_corps: String,
    options_raccourci_fin_de_tour: String,
    options_raccourci_fiche_carac: String,
    options_raccourci_ouvrir_inventaire: String,
    // Index de l'emplacement en cours d'édition (fenêtre Options).
    options_raccourci_actif: Option<usize>,
    // Texte en cours de saisie pour l'emplacement actif.
    options_texte_raccourci: String,
    // Vrai si l'utilisateur vient d'activer le champ (efface au premier caractère).
    options_raccourci_nouveau: bool,
    // Glissement en cours du curseur « Taille badges » du module Vie.
    curseur_taille_badges_actif: bool,
    // Compte à rebours de la phase de placement (en secondes).
    placement_timer: f32,
    placement_timer_actif: bool,
}

impl App {
    fn nouvelle_carte(cartes: &[String], index: usize) -> Grille {
        if cartes.is_empty() {
            let mut c = Grille::nouvelle(6, 6, TypeCase::Herbe);
            for y in 0..5i32 { c.set_case(&Position::nouveau(2, y), TypeCase::Mur); }
            c.set_case(&Position::nouveau(5, 5), TypeCase::Menhir);
            c
        } else {
            charger_map(&cartes[index]).unwrap_or_else(|_| Grille::nouvelle(6, 6, TypeCase::Herbe))
        }
    }

    fn case_sous_souris(moteur: &Moteur3D, mx: f32, my: f32) -> Option<Position> {
        let cam = &moteur.camera;
        let vp = cam.view_proj();
        let inv = vp.inverse();
        let w = moteur.size.width as f32;
        let h = moteur.size.height as f32;
        let ndcx = 2.0 * mx / w - 1.0;
        let ndcy = 1.0 - 2.0 * my / h;
        let near = inv * glam::Vec4::new(ndcx, ndcy, -1.0, 1.0);
        let far = inv * glam::Vec4::new(ndcx, ndcy, 1.0, 1.0);
        let near = near.truncate() / near.w;
        let far = far.truncate() / far.w;
        let dir = (far - near).normalize();
        if dir.y.abs() < 1e-6 { return None; }
        let t = -near.y / dir.y;
        if t < 0.0 { return None; }
        let pt = near + dir * t;
        // Les cubes sont centrés sur des coordonnées entières, donc on arrondit
        // au plus proche (et non pas floor) pour sélectionner la bonne case.
        Some(Position::nouveau(pt.x.round() as i32, pt.z.round() as i32))
    }

    fn changer_carte(&mut self, chemin: &str, spawn: Position) {
        match charger_map(chemin) {
            Ok(nc) => {
                self.carte = nc;
                self.pos_joueur = spawn;
                self.pos_spawn = spawn;
                self.hero_visuel = (spawn.x as f32, spawn.y as f32);
                self.chemin_anim.clear();
                self.anim_en_cours = false;
                self.progression_anim = 0.0;
                self.cible_en_attente = None;
                self.carte_chemin = chemin.to_string();
                if let Some(i) = self.cartes_dispo.iter().position(|c| c == chemin) {
                    self.index_carte = i;
                }
                self.monstre_pos = None;
                self.message_jeu = format!("Nouvelle zone : {}.", chemin);
            }
            Err(e) => self.message_jeu = format!("Erreur chargement carte : {}", e),
        }
    }

    fn verifier_sortie(&mut self) -> bool {
        if let Some((dest, spawn)) = self.carte.transition_sortie(&self.pos_joueur) {
            self.changer_carte(&dest, spawn);
            true
        } else {
            false
        }
    }

    /// Après la mort du héros : sort du combat et le téléporte sur la case
    /// d'apparition de la carte, avec le monstre replacé à son point de départ.
    fn retour_spawn_apres_mort(&mut self) {
        self.mode = Mode::Exploration;
        self.partie.reinitialiser_apres_defaite(&self.heros);
        self.pos_joueur = self.pos_spawn;
        self.hero_visuel = (self.pos_spawn.x as f32, self.pos_spawn.y as f32);
        self.chemin_anim.clear();
        self.etape_anim = 0;
        self.progression_anim = 0.0;
        self.anim_en_cours = false;
        self.cible_en_attente = None;
        self.sort_selectionne = false;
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

    fn mettre_a_jour_titre(&self) {
        if let Some(w) = self.window.as_ref() {
            let titre = if self.mode_editeur {
                "Lithoria 3D | ÉDITEUR".to_string()
            } else if self.panneau_ouvert() {
                format!("Lithoria 3D | {}", self.message_panneau)
            } else if self.mode == Mode::Combat {
                if !self.partie.placement_termine && self.placement_timer_actif {
                    format!("Lithoria 3D | Placement: {:.0}s | {}", self.placement_timer, self.partie.message.replace('\n', " | "))
                } else {
                    format!("Lithoria 3D | {}", self.partie.message.replace('\n', " | "))
                }
            } else {
                format!("Lithoria 3D | {}", self.message_jeu)
            };
            w.set_title(&titre);
        }
    }

    /// Sauvegarde les préférences du HUD.
    fn sauvegarder_preferences(&self) {
        let prefs = self.modules.vers_preferences();
        if let Ok(contenu) = serde_json::to_string_pretty(&prefs) {
            let _ = std::fs::write("preferences.json", contenu);
        }
    }

    /// Indique si la touche pressée correspond au raccourci « Fin de tour ».
    fn est_raccourci_fin_de_tour(&self, code: KeyCode, text: Option<&str>) -> bool {
        let t = text.and_then(|t| t.chars().next().map(|c| c.to_string().to_uppercase()))
            .or_else(|| match code {
                KeyCode::F1 => Some("F1".to_string()), KeyCode::F2 => Some("F2".to_string()),
                KeyCode::F3 => Some("F3".to_string()), KeyCode::F4 => Some("F4".to_string()),
                KeyCode::F5 => Some("F5".to_string()), KeyCode::F6 => Some("F6".to_string()),
                KeyCode::F7 => Some("F7".to_string()), KeyCode::F8 => Some("F8".to_string()),
                KeyCode::F9 => Some("F9".to_string()), KeyCode::F10 => Some("F10".to_string()),
                KeyCode::F11 => Some("F11".to_string()), KeyCode::F12 => Some("F12".to_string()),
                KeyCode::Space => Some("SPACE".to_string()),
                _ => None,
            });
        let canon_touche = match t.as_deref() {
            Some("ESPACE") | Some("SPACE") | Some("SPACEBAR") | Some(" ") => "SPACE".to_string(),
            Some(s) => s.to_string(),
            None => String::new(),
        };
        let cfg = self.options_raccourci_fin_de_tour.trim();
        if cfg.is_empty() { return code == KeyCode::Space; }
        let canon_cfg = match cfg.to_uppercase().as_str() {
            "ESPACE" | "SPACE" | "SPACEBAR" | " " => "SPACE".to_string(),
            s => s.to_string(),
        };
        !canon_cfg.is_empty() && canon_touche == canon_cfg
    }

    /// Indique si la touche pressée correspond à un raccourci configurable donné.
    fn est_raccourci_cfg(&self, code: KeyCode, text: Option<&str>, cfg: &str) -> bool {
        let t = text.and_then(|t| t.chars().next().map(|c| c.to_string().to_uppercase()))
            .or_else(|| match code {
                KeyCode::F1 => Some("F1".to_string()), KeyCode::F2 => Some("F2".to_string()),
                KeyCode::F3 => Some("F3".to_string()), KeyCode::F4 => Some("F4".to_string()),
                KeyCode::F5 => Some("F5".to_string()), KeyCode::F6 => Some("F6".to_string()),
                KeyCode::F7 => Some("F7".to_string()), KeyCode::F8 => Some("F8".to_string()),
                KeyCode::F9 => Some("F9".to_string()), KeyCode::F10 => Some("F10".to_string()),
                KeyCode::F11 => Some("F11".to_string()), KeyCode::F12 => Some("F12".to_string()),
                KeyCode::Space => Some("SPACE".to_string()),
                _ => None,
            });
        let canon_touche = match t.as_deref() {
            Some("ESPACE") | Some("SPACE") | Some("SPACEBAR") | Some(" ") => "SPACE".to_string(),
            Some(s) => s.to_string(),
            None => return false,
        };
        let cfg = cfg.trim();
        if cfg.is_empty() { return false; }
        let canon_cfg = match cfg.to_uppercase().as_str() {
            "ESPACE" | "SPACE" | "SPACEBAR" | " " => "SPACE".to_string(),
            s => s.to_string(),
        };
        !canon_cfg.is_empty() && canon_touche == canon_cfg
    }

    /// Sauvegarde les raccourcis de la barre rapide.
    fn sauvegarder_raccourcis(&self) {
        let mut vals: Vec<String> = self.options_raccourcis.to_vec();
        vals.extend(self.options_raccourcis2.to_vec());
        vals.extend(self.options_raccourcis3.to_vec());
        vals.push(self.options_raccourci_corps_a_corps.clone());
        vals.push(self.options_raccourci_fin_de_tour.clone());
        vals.push(self.options_raccourci_fiche_carac.clone());
        vals.push(self.options_raccourci_ouvrir_inventaire.clone());
        if let Ok(contenu) = serde_json::to_string_pretty(&vals) {
            let _ = std::fs::write("raccourcis.json", contenu);
        }
    }

    /// Valeur par défaut d'un raccourci selon son index.
    fn raccourci_par_defaut(&self, i: usize) -> String {
        match i {
            12 => "²".to_string(),
            13 => "Espace".to_string(),
            14 => "C".to_string(),
            15 => "I".to_string(),
            x if x < 12 => {
                let n = x + 1;
                if n <= 9 { n.to_string() } else if n == 10 { "0".to_string() } else if n == 11 { ")".to_string() } else { "=".to_string() }
            }
            x if x >= 16 && x < 28 => {
                let defaut_ligne2 = ["A", "Z", "E", "R", "T", "Y", "U", "I", "O", "P", "^", "$"];
                defaut_ligne2[x - 16].to_string()
            }
            x if x >= 28 && x < 40 => {
                let defaut_ligne3 = ["Q", "S", "D", "F", "G", "H", "J", "K", "L", "M", "Ù", "*"];
                defaut_ligne3[x - 28].to_string()
            }
            _ => String::new(),
        }
    }

    /// Valide le champ de raccourci actif (sauvegarde puis désactive).
    fn valider_raccourci_actif(&mut self) {
        if let Some(i) = self.options_raccourci_actif {
            let val = self.options_texte_raccourci.trim().to_string();
            if i < 12 {
                self.options_raccourcis[i] = val;
            } else if i >= 16 && i < 28 {
                self.options_raccourcis2[i - 16] = val;
            } else if i >= 28 && i < 40 {
                self.options_raccourcis3[i - 28] = val;
            } else if i == 12 {
                self.options_raccourci_corps_a_corps = val;
            } else if i == 13 {
                self.options_raccourci_fin_de_tour = val;
            } else if i == 14 {
                self.options_raccourci_fiche_carac = val;
            } else if i == 15 {
                self.options_raccourci_ouvrir_inventaire = val;
            }
            self.sauvegarder_raccourcis();
        }
        self.options_raccourci_actif = None;
        self.options_texte_raccourci.clear();
        self.options_raccourci_nouveau = false;
    }

    /// Lit l'emplacement `i` de la ligne `row` (0, 1 ou 2) de la barre de sorts.
    fn barre_slot(&self, row: usize, i: usize) -> Option<String> {
        match row {
            0 => self.barre_sorts[i].clone(),
            1 => self.barre_sorts2[i].clone(),
            _ => self.barre_sorts3[i].clone(),
        }
    }

    /// Accès mutable à l'emplacement `i` de la ligne `row` (0, 1 ou 2).
    fn barre_slot_mut(&mut self, row: usize, i: usize) -> &mut Option<String> {
        match row {
            0 => &mut self.barre_sorts[i],
            1 => &mut self.barre_sorts2[i],
            _ => &mut self.barre_sorts3[i],
        }
    }

    /// Sauvegarde les emplacements de la barre de sorts.
    fn sauvegarder_barre_sorts(&self) {
        let mut vals: Vec<Option<String>> = self.barre_sorts.to_vec();
        vals.extend(self.barre_sorts2.to_vec());
        vals.extend(self.barre_sorts3.to_vec());
        if let Ok(contenu) = serde_json::to_string_pretty(&vals) {
            let _ = std::fs::write("barre_sorts.json", contenu);
        }
    }

    /// Exécute une action du menu d'options d'un module.
    fn executer_action_menu(&mut self, module: Module, action: ActionMenu) {
        match action {
            ActionMenu::BasculerVerrou => {
                let m = self.modules.get_mut(module);
                m.verrouille = !m.verrouille;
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
                let (sw, sh) = self.moteur.as_ref().map(|mt| (mt.size.width as f32, mt.size.height as f32)).unwrap_or((1280.0, 720.0));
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
                let (sw, sh) = self.moteur.as_ref().map(|m| (m.size.width as f32, m.size.height as f32)).unwrap_or((1280.0, 720.0));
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
        Module::PANNEAUX.iter().any(|m| self.modules.get(*m).visible)
    }

    /// Ouvre ou ferme un panneau du héros. Le centre au premier affichage.
    fn basculer_panneau(&mut self, module: Module) {
        let taille_fenetre = self
            .moteur
            .as_ref()
            .map(|m| (m.size.width as f32, m.size.height as f32));
        let etat = self.modules.get_mut(module);
        let ouverture = !etat.visible;
        if ouverture && !etat.positionnee {
            if let Some((sw, sh)) = taille_fenetre {
                etat.centrer(sw, sh);
            }
        }
        etat.visible = ouverture;
        if ouverture && module == Module::FicheHeros {
            let pr = &self.heros.points_repartis;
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
            if m.taille.0 < min.0 { m.taille.0 = min.0; }
            if m.taille.1 < min.1 { m.taille.1 = min.1; }
        }
        // Synchronise le dernier message de combat vers l'historique du chat.
        // Le message par défaut (aide) n'est pas un message de combat : on ne
        // l'envoie pas dans le chat, mais on garde le compteur synchronisé.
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
        // Si le sort sélectionné n'est plus lançable (grisé), on le désélectionne.
        if self.sort_selectionne && !self.partie.sort_lancable(&self.partie.sort) {
            self.sort_selectionne = false;
            self.mettre_a_jour_titre();
        }
        // Compte à rebours de la phase de placement.
        if self.mode == Mode::Combat && !self.partie.combat_termine && !self.partie.placement_termine && self.placement_timer_actif {
            self.placement_timer -= dt;
            if self.placement_timer <= 0.0 {
                self.placement_timer = 0.0;
                self.partie.placement_termine = true;
                self.partie.set_message("Temps écoulé : le combat commence.".to_string());
            }
        }
        // Réinitialise le timer à l'entrée d'un nouveau combat.
        if self.mode != Mode::Combat {
            self.placement_timer = 30.0;
        }
        // Garde la sauvegarde du joueur à jour pendant son tour, pour que le
        // module Vie (et tout débuff) reflète les PA/PM consommés.
        if self.mode == Mode::Combat && self.partie.etat.est_tour_joueur() {
            self.partie.etat_joueur = self.partie.etat.clone();
        }
        if self.mode == Mode::Combat && !self.partie.combat_termine && self.partie.placement_termine {
            if !self.partie.etat.est_tour_joueur() {
                if !self.partie.monstre_a_joue {
                    // Calcule le tour du monstre sans téléporter : on anime
                    // ensuite le déplacement case par case.
                    let tour = calculer_tour_ia(
                        &self.carte,
                        &self.partie.pos_monstre,
                        &self.partie.pos_heros,
                        self.partie.pm_monstre,
                        self.partie.degats_monstre,
                    );
                    // Applique les dégâts.
                    self.partie.pv_heros = (self.partie.pv_heros as i32 - tour.degats_infliges as i32).max(0);
                    if self.partie.pv_heros == 0 {
                        self.partie.pv_heros = 0;
                        self.partie.combat_termine = true;
                        self.partie.set_message("TU AS ÉTÉ VAINCU...".to_string());
                    } else {
                        self.partie.set_message(tour.message.clone());
                    }
                    self.partie.monstre_a_joue = true;
                    // Animation du déplacement (si le monstre bouge).
                    if tour.chemin.len() >= 2 {
                        self.monstre_chemin_anim = tour.chemin.clone();
                        self.monstre_etape_anim = 0;
                        self.monstre_progression_anim = 0.0;
                        self.monstre_anim_en_cours = true;
                        self.monstre_nouvelle_pos = Some(tour.nouvelle_position);
                        self.monstre_visuel = (self.partie.pos_monstre.x as f32, self.partie.pos_monstre.y as f32);
                    } else {
                        self.partie.pos_monstre = tour.nouvelle_position;
                        self.monstre_visuel = (tour.nouvelle_position.x as f32, tour.nouvelle_position.y as f32);
                    }
                    self.monstre_attente = 0.0;
                } else {
                    self.monstre_attente += dt;
                    if self.monstre_attente >= DELAI_TOUR_MONSTRE {
                        self.partie.fin_tour_monstre();
                    }
                }
            }
        }
        if self.mode == Mode::Combat && self.partie.combat_termine {
            self.combat_retourne = true;
        }
        const VITESSE: f32 = 4.0;
        match self.mode {
            Mode::Exploration => {
                if self.anim_en_cours {
                    self.progression_anim += VITESSE * dt;
                    'anim: while self.anim_en_cours && self.progression_anim >= 1.0 {
                        if self.etape_anim + 1 >= self.chemin_anim.len() {
                            self.anim_en_cours = false;
                            self.progression_anim = 0.0;
                            // Arrivé au bout : traiter une cible en attente.
                            if let Some(cible) = self.cible_en_attente.take() {
                                let chemin = pathfinding_a_star(&self.carte, &self.pos_joueur, &cible, &Contexte::Exploration).unwrap_or_default();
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
                        if let Some(mp) = self.monstre_pos {
                            if self.pos_joueur.distance_chebyshev(&mp) <= 1 {
                                self.partie.demarrer_combat(&self.heros, self.pos_joueur, mp);
                                self.partie.placer_heros_aleatoire(&self.carte);
                                self.partie.placer_monstre_placement(&self.carte);
                                self.placement_timer = 30.0;
                                self.mode = Mode::Combat;
                                self.anim_en_cours = false;
                                self.progression_anim = 0.0;
                                self.cible_en_attente = None;
                                self.hero_visuel = (self.pos_joueur.x as f32, self.pos_joueur.y as f32);
                                break 'anim;
                            }
                        }
                        if self.mode == Mode::Exploration && self.verifier_sortie() {
                            self.anim_en_cours = false;
                            self.progression_anim = 0.0;
                            self.cible_en_attente = None;
                            self.hero_visuel = (self.pos_joueur.x as f32, self.pos_joueur.y as f32);
                            break 'anim;
                        }
                        // Arrivé à la prochaine case : traiter une cible en attente.
                        if self.mode == Mode::Exploration {
                            if let Some(cible) = self.cible_en_attente.take() {
                                let chemin = pathfinding_a_star(&self.carte, &self.pos_joueur, &cible, &Contexte::Exploration).unwrap_or_default();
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
                        }
                        if self.etape_anim + 1 >= self.chemin_anim.len() {
                            self.anim_en_cours = false;
                            self.progression_anim = 0.0;
                        }
                    }
                    if self.mode == Mode::Exploration && self.anim_en_cours && self.etape_anim + 1 < self.chemin_anim.len() {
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
                } else {
                    self.hero_visuel = (self.pos_joueur.x as f32, self.pos_joueur.y as f32);
                }
            }
            Mode::Combat => {
                if !self.anim_en_cours {
                    self.fin_tour_demandee = false;
                }
                if self.anim_en_cours {
                    self.progression_anim += VITESSE * dt;
                    'anim: while self.anim_en_cours && self.progression_anim >= 1.0 {
                        if self.etape_anim + 1 >= self.chemin_anim.len() {
                            self.anim_en_cours = false;
                            self.progression_anim = 0.0;
                            // Traiter une cible en attente.
                            if let Some(cible) = self.cible_en_attente.take() {
                                let chemin_ok = self.partie.demander_deplacement(&self.carte, &cible);
                                let path = self.partie.chemin.clone();
                                if path.len() >= 2 {
                                    self.chemin_anim = path;
                                    self.etape_anim = 0;
                                    self.progression_anim = 0.0;
                                    self.anim_en_cours = true;
                                    self.partie.set_message(format!("Déplacement vers ({}, {}).", cible.x, cible.y));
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
                        // Arrivé à la prochaine case : traiter une cible en attente.
                        if let Some(cible) = self.cible_en_attente.take() {
                            let chemin_ok = self.partie.demander_deplacement(&self.carte, &cible);
                            let path = self.partie.chemin.clone();
                            if path.len() >= 2 {
                                self.chemin_anim = path;
                                self.etape_anim = 0;
                                self.progression_anim = 0.0;
                                self.anim_en_cours = true;
                                self.partie.set_message(format!("Déplacement vers ({}, {}).", cible.x, cible.y));
                            } else if !chemin_ok && cible != self.partie.pos_heros {
                                self.partie.set_message("Case inaccessible.".to_string());
                            }
                        }
                        if self.etape_anim + 1 >= self.chemin_anim.len() {
                            self.anim_en_cours = false;
                            self.progression_anim = 0.0;
                            if self.fin_tour_demandee {
                                self.fin_tour_demandee = false;
                                self.cible_en_attente = None;
                                self.partie.terminer_tour_joueur();
                                self.monstre_attente = 0.0;
                            }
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
                        self.hero_visuel = (self.partie.pos_heros.x as f32, self.partie.pos_heros.y as f32);
                    }
                } else {
                    let cible = (self.partie.pos_heros.x as f32, self.partie.pos_heros.y as f32);
                    let dx = cible.0 - self.hero_visuel.0;
                    let dz = cible.1 - self.hero_visuel.1;
                    let t = (10.0 * dt).min(1.0);
                    self.hero_visuel.0 += dx * t;
                    self.hero_visuel.1 += dz * t;
                    // Animation du monstre (déplacement case par case).
                    if self.monstre_anim_en_cours {
                        self.monstre_progression_anim += VITESSE * dt;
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
                        if self.monstre_anim_en_cours && self.monstre_etape_anim + 1 < self.monstre_chemin_anim.len() {
                            let a = self.monstre_chemin_anim[self.monstre_etape_anim];
                            let b = self.monstre_chemin_anim[self.monstre_etape_anim + 1];
                            let tt = self.monstre_progression_anim.clamp(0.0, 1.0);
                            self.monstre_visuel = (
                                a.x as f32 + (b.x as f32 - a.x as f32) * tt,
                                a.y as f32 + (b.y as f32 - a.y as f32) * tt,
                            );
                        } else if !self.monstre_anim_en_cours {
                            self.monstre_visuel = (self.partie.pos_monstre.x as f32, self.partie.pos_monstre.y as f32);
                        }
                    } else {
                        self.monstre_visuel = (self.partie.pos_monstre.x as f32, self.partie.pos_monstre.y as f32);
                    }
                }
            }
            Mode::Multijoueur => {
                self.hero_visuel = (0.0, 0.0);
            }
        }
        if let Some(m) = self.moteur.as_mut() {
            let px = self.hero_visuel.0;
            let pz = (self.carte.hauteur as f32 - 1.0) - self.hero_visuel.1;
            m.camera.target = Vec3::new(px, 0.0, pz);
            let d = 8.0 * self.zoom_camera;
            m.camera.position = Vec3::new(px, d, pz + d);
        }
    }

    /// Avance ou recule la camera sur le personnage (molette de la souris).
    fn zoomer_camera(&mut self, delta: f32) {
        self.zoom_camera = (self.zoom_camera - delta * 0.001).clamp(0.4, 2.5);
    }

    /// Dessine le badge d'une caractéristique (PA, PM, PO, PI).
    /// Couleur d'un champ de saisie de texte selon qu'il est actif ou survolé.
    /// Trois états : couleur de base, couleur au survol, couleur de focus
    /// (champ actif, on peut y écrire). La couleur de focus est stable : elle
    /// n'alterne pas avec le clignotement du curseur, qui est géré à part.
    fn couleur_champ(actif: bool, survole: bool) -> [f32; 4] {
        if actif {
            [0.05, 0.05, 0.12, 0.95]
        } else if survole {
            [0.18, 0.18, 0.34, 0.98]
        } else {
            [0.1, 0.1, 0.2, 0.95]
        }
    }


    fn dessiner_badge(moteur: &mut Moteur3D, contour: &[(f32, f32)], fond: &[(f32, f32)], couleur: [f32; 4], cx: f32, cy: f32, valeur: u32, taille: f32) {
        moteur.ui_polygone(contour, [couleur[0] * 0.45, couleur[1] * 0.45, couleur[2] * 0.45, 1.0]);
        moteur.ui_polygone(fond, couleur);
        let texte = valeur.to_string();
        let ty = cy + moteur.ui_decalage_vertical(taille, 0.0);
        let w = moteur.ui_text_largeur(&texte, taille);
        moteur.ui_text(cx - w / 2.0 + 1.0, ty + 1.0, &texte, taille, [0.0, 0.0, 0.0, 0.75]);
        moteur.ui_text(cx - w / 2.0, ty, &texte, taille, [1.0, 1.0, 1.0, 1.0]);
    }

    /// Module « Vie / PA / PM / PO / PI » : cœur de vie et badges, justifiés en bas.
    fn dessiner_module_vie(moteur: &mut Moteur3D, module: &ModuleHud, pv: i32, pv_max: i32, pa: u32, pm: u32, po: u32, pi: u32, souris: (f32, f32)) {
        let (x0, y0) = module.position;
        let (w, h) = module.taille;
        let cx = x0 + w / 2.0;
        // Échelle selon la taille des badges réglée par le curseur des options.
        let e = module.taille_badges / 100.0;
        let hw = 56.0 * e;
        let hh = 50.0 * e;
        let r = 11.0 * e;
        let ecart = 24.0 * e;
        let bord = 2.5 * e;
        let r_ext = r + bord;
        // Contenu justifié en bas : les badges restent près du bord inférieur.
        let marge_bas = 1.0;
        let cy_b = y0 + h - marge_bas - r_ext;
        let bas_coeur = cy_b - r_ext - 2.0 * e;
        let hy = bas_coeur - (hh + 5.0 * e) / 2.0;
        let liseré = formes::coeur(cx, hy, hw + 5.0 * e, hh + 5.0 * e);
        moteur.ui_polygone(&liseré, [0.42, 0.34, 0.52, 1.0]);
        let c = formes::coeur(cx, hy, hw, hh);
        moteur.ui_polygone(&c, [0.26, 0.07, 0.10, 1.0]);
        let ratio = if pv_max > 0 { (pv as f32 / pv_max as f32).clamp(0.0, 1.0) } else { 0.0 };
        let haut = hy - hh / 2.0;
        let bas = hy + hh / 2.0;
        let niveau = bas - (bas - haut) * ratio;
        let plein = formes::couper_bas(&c, niveau);
        if plein.len() >= 3 {
            moteur.ui_polygone(&plein, [0.80, 0.10, 0.16, 1.0]);
            let reflet = formes::coeur(cx - 8.0 * e, hy - 8.0 * e, hw * 0.42, hh * 0.42);
            let reflet = formes::couper_bas(&reflet, niveau);
            if reflet.len() >= 3 {
                moteur.ui_polygone(&reflet, [0.98, 0.48, 0.50, 0.32]);
            }
        }
        // PV actuel au-dessus, PV max en dessous, séparés par un double trait.
        let actuel = pv.to_string();
        let maximum = pv_max.to_string();
        let taille_pv = 16.0 * e;
        let ty1 = hy - 18.0 * e;
        let w1 = moteur.ui_text_largeur(&actuel, taille_pv);
        moteur.ui_text(cx - w1 / 2.0 + 1.0, ty1 + 1.0, &actuel, taille_pv, [0.15, 0.02, 0.04, 0.9]);
        moteur.ui_text(cx - w1 / 2.0, ty1, &actuel, taille_pv, [1.0, 1.0, 1.0, 1.0]);
        moteur.ui_rect(cx - 18.0 * e, hy - 3.0 * e, 36.0 * e, 2.0 * e, [1.0, 1.0, 1.0, 0.85]);
        moteur.ui_rect(cx - 18.0 * e, hy + 1.0 * e, 36.0 * e, 2.0 * e, [1.0, 1.0, 1.0, 0.85]);
        let taille_pv_max = 12.0 * e;
        let ty2 = hy + 4.0 * e;
        let w2 = moteur.ui_text_largeur(&maximum, taille_pv_max);
        moteur.ui_text(cx - w2 / 2.0 + 1.0, ty2 + 1.0, &maximum, taille_pv_max, [0.15, 0.02, 0.04, 0.9]);
        moteur.ui_text(cx - w2 / 2.0, ty2, &maximum, taille_pv_max, [0.96, 0.92, 0.94, 1.0]);
        // Badges en bas : PA, PM, PI (pentagone orange), PO (hexagone violet).
        let premier = x0 + (w - 3.0 * ecart) / 2.0;
        let xs = [premier, premier + ecart, premier + 2.0 * ecart, premier + 3.0 * ecart];
        App::dessiner_badge(
            moteur,
            &formes::triangle(xs[0], cy_b, r + bord),
            &formes::triangle(xs[0], cy_b, r),
            [0.16, 0.38, 0.86, 1.0],
            xs[0], cy_b, pa, 11.0 * e,
        );
        App::dessiner_badge(
            moteur,
            &formes::losange(xs[1], cy_b, r + 2.0 * e, r + 2.5 * e),
            &formes::losange(xs[1], cy_b, r - 1.0 * e, r + 0.5 * e),
            [0.30, 0.62, 0.16, 1.0],
            xs[1], cy_b, pm, 11.0 * e,
        );
        App::dessiner_badge(
            moteur,
            &formes::polygone_regulier(xs[2], cy_b, r + 2.0 * e, 5, 0.0),
            &formes::polygone_regulier(xs[2], cy_b, r - 1.0 * e, 5, 0.0),
            [0.90, 0.48, 0.08, 1.0],
            xs[2], cy_b, pi, 11.0 * e,
        );
        App::dessiner_badge(
            moteur,
            &formes::polygone_regulier(xs[3], cy_b, r + 2.0 * e, 6, 0.0),
            &formes::polygone_regulier(xs[3], cy_b, r - 1.0 * e, 6, 0.0),
            [0.54, 0.24, 0.82, 1.0],
            xs[3], cy_b, po, 11.0 * e,
        );
        // Infobulle au survol de la vie (cœur et PV).
        let vie_x0 = cx - hw / 2.0 - 8.0 * e;
        let vie_x1 = cx + hw / 2.0 + 8.0 * e;
        let vie_y0 = ty1 - 4.0 * e;
        let vie_y1 = ty2 + 16.0 * e;
        if souris.0 >= vie_x0 && souris.0 <= vie_x1 && souris.1 >= vie_y0 && souris.1 <= vie_y1 {
            Self::dessiner_infobulle_survol(moteur, souris.0, souris.1, &format!("Points de vie : {} / {}", pv, pv_max));
        }
        // Infobulles au survol des badges.
        let labels = ["Points d'action", "Points de mouvement", "Points d'initiative", "Points de portée"];
        let r_badge = r + bord;
        for k in 0..4usize {
            let dx = souris.0 - xs[k];
            let dy = souris.1 - cy_b;
            if dx * dx + dy * dy <= r_badge * r_badge {
                Self::dessiner_infobulle_survol(moteur, souris.0, souris.1, labels[k]);
            }
        }
    }

    /// Dessine une flèche circulaire (arc de PI/2 à -PI, axe Y écran inversé) centrée en (cx, cy).
    fn dessiner_fleche_circulaire(moteur: &mut Moteur3D, cx: f32, cy: f32, rayon: f32, epaisseur: f32, couleur: [f32; 4]) {
        let debut = std::f32::consts::FRAC_PI_2;
        let fin = -std::f32::consts::PI;
        let segments = 24usize;
        let r_in = rayon - epaisseur / 2.0;
        let r_out = rayon + epaisseur / 2.0;
        let mut prec: Option<((f32, f32), (f32, f32))> = None;
        for i in 0..=segments {
            let a = debut + (fin - debut) * (i as f32 / segments as f32);
            let (s, c) = a.sin_cos();
            let p_in = (cx + r_in * c, cy + r_in * s);
            let p_out = (cx + r_out * c, cy + r_out * s);
            if let Some((a_in, a_out)) = prec {
                moteur.ui_polygone(&[a_in, a_out, p_out, p_in], couleur);
            }
            prec = Some((p_in, p_out));
        }
        // Pointe de flèche à l'extrémité de l'arc (angle = -PI).
        let (s, c) = fin.sin_cos();
        let pointe = (cx + rayon * c, cy + rayon * s);
        // Sens de parcours de l'arc (angle décroissant) : (sin, -cos).
        let dir = (s, -c);
        let perp = (-dir.1, dir.0);
        let longueur = epaisseur * 2.2;
        let demi_largeur = epaisseur * 1.6;
        let apex = (pointe.0 + dir.0 * longueur, pointe.1 + dir.1 * longueur);
        let base = (pointe.0 - dir.0 * 0.0, pointe.1 - dir.1 * 0.0);
        let b1 = (base.0 + perp.0 * demi_largeur, base.1 + perp.1 * demi_largeur);
        let b2 = (base.0 - perp.0 * demi_largeur, base.1 - perp.1 * demi_largeur);
        moteur.ui_polygone(&[apex, b1, b2], couleur);
    }

    /// Infobule discrète au survol d'un bouton : petit encadré sombre près du curseur.
    /// Le dessin est différé pour passer au-dessus de tous les modules.
    fn dessiner_infobulle_survol(moteur: &mut Moteur3D, mx: f32, my: f32, texte: &str) {
        if texte.is_empty() { return; }
        let texte = texte.to_string();
        moteur.ui_post_draws.push(Box::new(move |m| {
            let size = 11.0_f32;
            let pad_x = 6.0_f32;
            let pad_y = 4.0_f32;
            let tw = m.ui_text_largeur(&texte, size) + pad_x * 2.0;
            let th = size * 1.2 + pad_y * 2.0;
            let sw = m.size.width as f32;
            let sh = m.size.height as f32;
            let mut tx = mx + 14.0;
            if tx + tw > sw { tx = (mx - tw - 8.0).max(0.0); }
            if tx < 0.0 { tx = 0.0; }
            let mut ty = my + 18.0;
            if ty + th > sh { ty = (my - th - 8.0).max(0.0); }
            if ty < 0.0 { ty = 0.0; }
            m.ui_mesure_pause();
            m.ui_rect(tx, ty, tw, th, [0.06, 0.06, 0.1, 0.85]);
            m.ui_rect(tx, ty, tw, 1.0, [0.4, 0.6, 1.0, 0.8]);
            m.ui_text(tx + pad_x, ty + pad_y, &texte, size, [0.85, 0.88, 0.95, 1.0]);
            m.ui_mesure_reprendre();
        }));
    }

    /// Diffère l'affichage de l'infobulle d'un sort (au-dessus de tout).
    fn dessiner_infobulle_sort(moteur: &mut Moteur3D, cx: f32, cy: f32, cell: f32, so: &mon_jeu_dragon::sort::InfobulleSort) {
        let so = so.clone();
        moteur.ui_post_draws.push(Box::new(move |m| {
            Self::dessiner_infobulle_sort_imm(m, cx, cy, cell, &so);
        }));
    }

    /// Diffère l'affichage de l'infobulle d'un objet (au-dessus de tout).
    fn dessiner_infobulle_objet(moteur: &mut Moteur3D, cx: f32, cy: f32, cell: f32, oi: &mon_jeu_dragon::donnees::InfobulleObjet) {
        let oi = oi.clone();
        moteur.ui_post_draws.push(Box::new(move |m| {
            Self::dessiner_infobulle_objet_imm(m, cx, cy, cell, &oi);
        }));
    }

    fn dessiner_panneau_fiche(moteur: &mut Moteur3D, module: &ModuleHud, heros: &Heros, modif_carac: &[i32; 6], champ_carac: Option<usize>, texte_champ: &str, message_panneau: &str, souris: (f32, f32), curseur_visible: bool) {
        let (x0, y0) = module.position;
        let (largeur, hauteur) = module.taille;
        let etat = module;
        let x = x0 + 24.0; let mut y = y0 + etat.hauteur_barre() + 12.0;
        let stats = heros.stats();
        moteur.ui_text(x, y, &format!("Nom : {}", heros.nom), 22.0, [1.0,1.0,1.0,1.0]); y += 32.0;
        moteur.ui_text(x, y, &format!("Classe : {}   |   Niveau {}", heros.classe, heros.niveau), 16.0, [1.0,1.0,1.0,1.0]); y += 32.0;
        moteur.ui_text(x, y, &format!("Expérience : {} / {}", heros.experience, Heros::experience_requise(heros.niveau)), 16.0, [1.0,1.0,1.0,1.0]); y += 32.0;
        // Jauge d'experience.
        let req_xp = Heros::experience_requise(heros.niveau).max(1);
        let ratio_xp = (heros.experience as f32 / req_xp as f32).clamp(0.0, 1.0);
        let bar_w = largeur - 48.0;
        let bar_h = 12.0;
        let xp_bar_y = y;
        moteur.ui_rect(x, y, bar_w, bar_h, [0.15, 0.15, 0.2, 0.95]);
        moteur.ui_rect(x, y, bar_w * ratio_xp, bar_h, [0.7059, 0.3373, 0.9216, 0.95]);
        // Infobulle au survol de la barre d'expérience.
        if souris.0 >= x && souris.0 <= x + bar_w && souris.1 >= xp_bar_y && souris.1 <= xp_bar_y + bar_h {
            Self::dessiner_infobulle_survol(moteur, souris.0, souris.1, &format!("Expérience : {} / {}", heros.experience, req_xp));
        }
        for i in 1..=20 {
            let pct = i as f32 * 0.05;
            let tx = x + bar_w * pct;
            let tick_h = if i % 2 == 0 { bar_h } else { bar_h * 0.5 };
            moteur.ui_rect(tx - 1.0, y, 2.0, tick_h, [0.9, 0.9, 0.9, 0.9]);
        }
        y += bar_h + 8.0;
        let spent = [heros.points_repartis.vitalite as i32, heros.points_repartis.force as i32, heros.points_repartis.intelligence as i32, heros.points_repartis.chance as i32, heros.points_repartis.agilite as i32, heros.points_repartis.sagesse as i32];
        moteur.ui_text(x, y, &format!("PV {}   PA {}   PM {}   PO {}", stats.pv_max, stats.pa, stats.pm, stats.po), 16.0, [1.0,1.0,1.0,1.0]); y += 32.0;
        // Une ligne par caracteristique : MIN  -1  quantite  +1  MAX.
        let c = &stats.caracteristiques;
        let noms = ["Vitalité", "Force", "Intelligence", "Chance", "Agilité", "Sagesse"];
        let vals = [c.vitalite, c.force, c.intelligence, c.chance, c.agilite, c.sagesse];
        let mut info_bouton: Option<&'static str> = None;
        for i in 0..6 {
            let by = y + i as f32 * 40.0;
            let val_affiche = (vals[i] as i32 - spent[i] + modif_carac[i]).max(0) as u32;
            moteur.ui_text(x, by + 6.0, &format!("{} : {}", noms[i], val_affiche), 16.0, [1.0,1.0,1.0,1.0]);
            let dans_ligne = souris.1 >= by && souris.1 <= by + 28.0;
            let sur_bouton = |bx: f32, bw: f32| dans_ligne && souris.0 >= x + bx && souris.0 <= x + bx + bw;
            let survol_min = sur_bouton(150.0, 50.0);
            let survol_moins = sur_bouton(210.0, 40.0);
            let survol_champ = sur_bouton(260.0, 60.0);
            let survol_plus = sur_bouton(330.0, 40.0);
            let survol_max = sur_bouton(380.0, 50.0);
            // MIN
            let fond_min = if survol_min { [0.45, 0.25, 0.25, 0.98] } else { [0.3, 0.15, 0.15, 0.9] };
            moteur.ui_rect(x + 150.0, by, 50.0, 28.0, fond_min);
            moteur.ui_text(x + 160.0, by + 6.0, "MIN", 14.0, [1.0,1.0,1.0,1.0]);
            // -1
            let fond_moins = if survol_moins { [0.45, 0.25, 0.25, 0.98] } else { [0.3, 0.15, 0.15, 0.9] };
            moteur.ui_rect(x + 210.0, by, 40.0, 28.0, fond_moins);
            moteur.ui_text(x + 222.0, by + 6.0, "-1", 14.0, [1.0,1.0,1.0,1.0]);
            // Champ quantite.
            let field_color = if champ_carac == Some(i) {
                [0.05, 0.05, 0.12, 0.95]
            } else if survol_champ { [0.18, 0.18, 0.34, 0.98] } else { [0.1, 0.1, 0.2, 0.95] };
            if champ_carac == Some(i) {
                moteur.ui_rect(x + 258.0, by - 2.0, 64.0, 32.0, [0.18, 0.18, 0.34, 0.98]);
            }
            moteur.ui_rect(x + 260.0, by, 60.0, 28.0, field_color);
            let texte = if champ_carac == Some(i) { texte_champ } else { "" };
            let mut affiche = if texte.is_empty() { modif_carac[i].to_string() } else { texte.to_string() };
            if champ_carac == Some(i) && curseur_visible {
                affiche.push('|');
            }
            moteur.ui_text(x + 268.0, by + 6.0, &affiche, 14.0, [1.0,1.0,1.0,1.0]);
            // +1
            let fond_plus = if survol_plus { [0.25, 0.45, 0.25, 0.98] } else { [0.15, 0.3, 0.15, 0.9] };
            moteur.ui_rect(x + 330.0, by, 40.0, 28.0, fond_plus);
            moteur.ui_text(x + 342.0, by + 6.0, "+1", 14.0, [1.0,1.0,1.0,1.0]);
            // MAX
            let fond_max = if survol_max { [0.25, 0.45, 0.25, 0.98] } else { [0.15, 0.3, 0.15, 0.9] };
            moteur.ui_rect(x + 380.0, by, 50.0, 28.0, fond_max);
            moteur.ui_text(x + 390.0, by + 6.0, "MAX", 14.0, [1.0,1.0,1.0,1.0]);
            if survol_min {
                info_bouton = Some("Mettre la caractéristique au minimum");
            } else if survol_moins {
                info_bouton = Some("Diminuer la caractéristique de 1");
            } else if survol_plus {
                info_bouton = Some("Augmenter la caractéristique de 1");
            } else if survol_max {
                info_bouton = Some("Mettre la caractéristique au maximum");
            }
        }
        if let Some(t) = info_bouton {
            Self::dessiner_infobulle_survol(moteur, souris.0, souris.1, t);
        }
        y += 6.0 * 40.0 + 10.0;
        let spent2 = [heros.points_repartis.force as i32, heros.points_repartis.agilite as i32, heros.points_repartis.intelligence as i32, heros.points_repartis.chance as i32, heros.points_repartis.vitalite as i32, heros.points_repartis.sagesse as i32];
        let total_dispo2 = heros.points_carac as i32 + spent2.iter().sum::<i32>();
        let restants2 = (total_dispo2 - modif_carac.iter().sum::<i32>()).max(0);
        // Compteur a gauche du bouton Valider.
        moteur.ui_text(x, y + 9.0, &format!("Points à répartir : {} / {}", restants2, total_dispo2), 13.0, [0.83,0.83,0.83,1.0]);
        let survol_reinit = souris.0 >= x + 272.0 && souris.0 <= x + 272.0 + 32.0
            && souris.1 >= y && souris.1 <= y + 32.0;
        let survol_valider = souris.0 >= x + 310.0 && souris.0 <= x + 310.0 + 120.0
            && souris.1 >= y && souris.1 <= y + 32.0;
        // Bouton réinitialiser : carré avec une flèche circulaire.
        let fond_reinit = if survol_reinit { [0.45, 0.25, 0.25, 0.98] } else { [0.3, 0.15, 0.15, 0.95] };
        moteur.ui_rect(x + 272.0, y, 32.0, 32.0, fond_reinit);
        Self::dessiner_fleche_circulaire(moteur, x + 288.0, y + 16.0, 9.0, 2.5, [1.0,1.0,1.0,1.0]);
        // Bouton Valider.
        let fond_valider = if survol_valider { [0.25, 0.45, 0.75, 0.98] } else { [0.15, 0.3, 0.5, 0.95] };
        moteur.ui_rect(x + 310.0, y, 120.0, 32.0, fond_valider);
        let valider_w = moteur.ui_text_largeur("Valider", 16.0);
        moteur.ui_text(x + 310.0 + (120.0 - valider_w) / 2.0, y + 8.0, "Valider", 16.0, [1.0,1.0,1.0,1.0]);
        // Infobule discrète au survol des deux boutons.
        if survol_reinit {
            Self::dessiner_infobulle_survol(moteur, souris.0, souris.1, "Annuler les modifications en attente");
        } else if survol_valider {
            Self::dessiner_infobulle_survol(moteur, souris.0, souris.1, "Appliquer les points répartis");
        }
        if !message_panneau.is_empty() {
            // Le message ancré en bas ne fait pas partie du contenu mesuré.
            moteur.ui_mesure_pause();
            moteur.ui_text(x, y0 + hauteur - 56.0, &message_panneau, 18.0, [1.0,0.65,0.0,1.0]);
            moteur.ui_mesure_reprendre();
        }
    }

    fn dessiner_panneau_sorts(moteur: &mut Moteur3D, module: &ModuleHud, heros: &Heros, onglet_actif: usize, message_panneau: &str, souris: (f32, f32)) {
        let (x0, y0) = module.position;
        let etat = module;
        let hauteur = module.taille.1;
        // Marges uniformes de 24 px à gauche et à droite, comme les autres panneaux.
        let x = x0 + 24.0; let y = y0 + etat.hauteur_barre() + 12.0;
        // Onglets.
        let tab_y = y + 4.0;
        let tab_h = 28.0_f32;
        let tab_w = (etat.taille.0 - 48.0 - 4.0) / 2.0;
        let nom_classe = heros.classe.to_uppercase();
        let onglets = [nom_classe.as_str(), "COMMUNS"];
        for (k, label) in onglets.iter().enumerate() {
            let tx = x + k as f32 * (tab_w + 4.0);
            let actif = k == onglet_actif;
            let survole = souris.0 >= tx && souris.0 <= tx + tab_w && souris.1 >= tab_y && souris.1 <= tab_y + tab_h;
            let col = if actif {
                if survole { [0.32, 0.44, 0.68, 0.98] } else { [0.25, 0.35, 0.55, 0.95] }
            } else if survole {
                [0.24, 0.26, 0.36, 0.95]
            } else {
                [0.15, 0.15, 0.2, 0.9]
            };
            moteur.ui_rect(tx, tab_y, tab_w, tab_h, col);
            let tw = moteur.ui_text_largeur(label, 12.0);
            moteur.ui_text(tx + (tab_w - tw) / 2.0, tab_y + moteur.ui_decalage_vertical(12.0, tab_h), label, 12.0, [1.0, 1.0, 1.0, 1.0]);
        }
        // Liste active selon l'onglet.
        let liste: Vec<String> = if onglet_actif == 0 {
            heros.sorts.iter().filter(|n| !mon_jeu_dragon::donnees::est_sort_commun(n)).cloned().collect()
        } else {
            heros.sorts.iter().filter(|n| mon_jeu_dragon::donnees::est_sort_commun(n)).cloned().collect()
        };
        if liste.is_empty() {
            moteur.ui_text(x + 16.0, y + 40.0, "(aucun sort)", 18.0, [0.83,0.83,0.83,1.0]);
        } else {
            let icon = 30.0;
            let entry_w = 120.0;
            let entry_h = 34.0;
            let gap = 4.0;
            let cols = 3usize;
            for (i, sort) in liste.iter().enumerate() {
                let col = i % cols;
                let row = i / cols;
                let cx = x + col as f32 * (entry_w + gap);
                let cy = y + 40.0 + row as f32 * (entry_h + gap);
                let survole = souris.0 >= cx && souris.0 <= cx + entry_w && souris.1 >= cy && souris.1 <= cy + entry_h;
                let fond_entree = if survole { [0.18, 0.22, 0.38, 0.75] } else { [0.1, 0.1, 0.18, 0.35] };
                moteur.ui_rect(cx, cy, entry_w, entry_h, fond_entree);
                moteur.ui_rect(cx, cy, icon, icon, if survole { [0.22, 0.22, 0.38, 0.9] } else { [0.12, 0.12, 0.22, 0.8] });
                moteur.ui_text(cx + icon + 6.0, cy + moteur.ui_decalage_vertical(11.0, icon), sort, 11.0, [1.0, 1.0, 1.0, 1.0]);
            }
        }
        if !message_panneau.is_empty() {
            moteur.ui_text(x, y0 + hauteur - 56.0, &message_panneau, 18.0, [1.0,0.65,0.0,1.0]);
        }
    }

    /// Retrouve un sort par son nom : sorts du héros, puis données du jeu.
    fn sort_par_nom(sorts: &[mon_jeu_dragon::sort::Sort], nom: &str) -> Option<mon_jeu_dragon::sort::Sort> {
        sorts
            .iter()
            .find(|x| x.nom == nom)
            .cloned()
            .or_else(|| {
                mon_jeu_dragon::donnees::charger_sorts()
                    .into_iter()
                    .find(|x| x.nom == nom)
            })
    }

    /// Sorts de la classe (onglet classe) présents dans le panneau Sorts.
    fn sorts_panneau_classe(&self) -> Vec<String> {
        self.heros
            .sorts
            .iter()
            .filter(|n| !mon_jeu_dragon::donnees::est_sort_commun(n))
            .cloned()
            .collect()
    }

    /// Sorts communs (onglet communs).
    fn sorts_panneau_communs(&self) -> Vec<String> {
        self.heros
            .sorts
            .iter()
            .filter(|n| mon_jeu_dragon::donnees::est_sort_commun(n))
            .cloned()
            .collect()
    }

    /// Liste active selon l'onglet.
    fn sorts_panneau_actifs(&self) -> Vec<String> {
        if self.sorts_onglet == 0 {
            self.sorts_panneau_classe()
        } else {
            self.sorts_panneau_communs()
        }
    }

    /// Dessine une infobulle de sort à partir de son contenu abstrait,
    /// à droite de la case (cx,cy) de taille cell.
    /// Largeur fixe ; hauteur adaptée au contenu (retour à la ligne automatique).
    fn dessiner_infobulle_sort_imm(moteur: &mut Moteur3D, cx: f32, cy: f32, cell: f32, so: &mon_jeu_dragon::sort::InfobulleSort) {
        let tw = 260.0_f32;
        let margin = 6.0_f32;
        let usable = tw - 2.0 * margin;
        let sw = moteur.size.width as f32;
        let sh = moteur.size.height as f32;

        // Découpe un texte en lignes selon la largeur disponible.
        let wrap = |moteur: &mut Moteur3D, text: &str, size: f32, max_w: f32| -> Vec<String> {
            let mut out: Vec<String> = Vec::new();
            for para in text.split('\n') {
                let mut current = String::new();
                for word in para.split_whitespace() {
                    let test = if current.is_empty() {
                        word.to_string()
                    } else {
                        format!("{} {}", current, word)
                    };
                    if moteur.ui_text_largeur(&test, size) <= max_w {
                        current = test;
                    } else {
                        if !current.is_empty() { out.push(current); }
                        current = word.to_string();
                    }
                }
                if !current.is_empty() {
                    out.push(current);
                } else if para.trim().is_empty() {
                    out.push(String::new());
                }
            }
            if out.is_empty() { out.push(String::new()); }
            out
        };

        // Préparation des blocs de texte.
        let nom_lines = wrap(moteur, &so.nom, 13.0, usable);
        let rang_txt = so.rang.clone();
        let cout_txt = so.cout.clone();
        let portee_txt = so.portee.clone();
        let lancable_txt = so.lancer.clone();
        let critique_txt = so.critique.clone();
        let desc_lines = if so.description.is_empty() {
            Vec::new()
        } else {
            wrap(moteur, &so.description, 10.0, usable)
        };
        let effet_lines = wrap(moteur, &so.effets, 10.0, usable);
        let crit_effect_lines = wrap(moteur, &so.effets_critiques, 10.0, usable);

        // Calcul de la hauteur totale.
        let nom_h = nom_lines.len() as f32 * 13.0 * 1.2;
        let rang_h = 10.0 * 1.2;
        let icon_block = 32.0_f32.max(nom_h) + rang_h + 4.0;
        let mut th = margin;
        th += icon_block + 4.0;
        for _ in 0..4 { th += 11.0 * 1.2; }
        if !desc_lines.is_empty() {
            th += 10.0 * 1.2 + 1.0;
            th += desc_lines.len() as f32 * 10.0 * 1.2;
            th += 2.0;
        }
        th += 10.0 * 1.2 + 1.0;
        th += effet_lines.len() as f32 * 10.0 * 1.2;
        th += 2.0;
        th += 10.0 * 1.2 + 1.0;
        th += crit_effect_lines.len() as f32 * 10.0 * 1.2;
        th += margin;

        // Position initiale à droite de la case, puis contrainte pour rester dans la fenêtre.
        let mut tx = cx + cell + 8.0;
        if tx + tw > sw { tx = cx - tw - 8.0; }
        if tx < 0.0 { tx = 0.0; }
        if tx + tw > sw { tx = (sw - tw).max(0.0); }
        let mut ty = cy;
        if ty < 0.0 { ty = 0.0; }
        if ty + th > sh { ty = (sh - th).max(0.0); }

        moteur.ui_rect(tx, ty, tw, th, [0.08, 0.08, 0.14, 0.95]);
        moteur.ui_rect(tx, ty, tw, 2.0, [0.4, 0.6, 1.0, 1.0]);
        let mut ly = ty + margin;
        // Icône + nom + rang.
        moteur.ui_rect(tx + margin, ly, 32.0, 32.0, [0.15, 0.15, 0.25, 1.0]);
        let mut name_y = ly + 2.0;
        for line in &nom_lines {
            moteur.ui_text(tx + 44.0, name_y, line, 13.0, [1.0, 0.84, 0.0, 1.0]);
            name_y += 13.0 * 1.2;
        }
        moteur.ui_text(tx + 44.0, name_y + 2.0, &rang_txt, 10.0, [0.9, 0.9, 0.9, 1.0]);
        ly += icon_block + 4.0;
        // Lignes simples.
        moteur.ui_text(tx + margin, ly, &cout_txt, 11.0, [0.9, 0.9, 0.9, 1.0]); ly += 11.0 * 1.2;
        moteur.ui_text(tx + margin, ly, &portee_txt, 11.0, [0.9, 0.9, 0.9, 1.0]); ly += 11.0 * 1.2;
        moteur.ui_text(tx + margin, ly, &lancable_txt, 11.0, [0.9, 0.9, 0.9, 1.0]); ly += 11.0 * 1.2;
        moteur.ui_text(tx + margin, ly, &critique_txt, 11.0, [0.9, 0.9, 0.9, 1.0]); ly += 11.0 * 1.2;
        // Description.
        if !desc_lines.is_empty() {
            moteur.ui_text(tx + margin, ly, "DESCRIPTION :", 10.0, [1.0, 0.6, 0.3, 1.0]); ly += 10.0 * 1.2 + 1.0;
            for line in &desc_lines {
                moteur.ui_text(tx + margin, ly, line, 10.0, [0.7, 0.85, 1.0, 1.0]);
                ly += 10.0 * 1.2;
            }
            ly += 2.0;
        }
        // Effet.
        moteur.ui_text(tx + margin, ly, "EFFET :", 10.0, [1.0, 0.6, 0.3, 1.0]); ly += 10.0 * 1.2 + 1.0;
        for line in &effet_lines {
            moteur.ui_text(tx + margin, ly, line, 10.0, [0.9, 0.9, 0.9, 1.0]);
            ly += 10.0 * 1.2;
        }
        ly += 2.0;
        // Effets critiques.
        moteur.ui_text(tx + margin, ly, "EFFETS CRITIQUES :", 10.0, [1.0, 0.6, 0.3, 1.0]); ly += 10.0 * 1.2 + 1.0;
        for line in &crit_effect_lines {
            moteur.ui_text(tx + margin, ly, line, 10.0, [0.9, 0.9, 0.9, 1.0]);
            ly += 10.0 * 1.2;
        }
    }

    /// Dessine une infobulle d'objet à partir de son contenu abstrait,
    /// à droite de la case (cx,cy) de taille cell.
    /// Largeur fixe ; hauteur adaptée au contenu (retour à la ligne automatique).
    fn dessiner_infobulle_objet_imm(moteur: &mut Moteur3D, cx: f32, cy: f32, cell: f32, oi: &mon_jeu_dragon::donnees::InfobulleObjet) {
        let tw = 260.0_f32;
        let margin = 6.0_f32;
        let usable = tw - 2.0 * margin;
        let sw = moteur.size.width as f32;
        let sh = moteur.size.height as f32;
        let wrap = |moteur: &mut Moteur3D, text: &str, size: f32, max_w: f32| -> Vec<String> {
            let mut out: Vec<String> = Vec::new();
            for para in text.split('\n') {
                let mut current = String::new();
                for word in para.split_whitespace() {
                    let test = if current.is_empty() {
                        word.to_string()
                    } else {
                        format!("{} {}", current, word)
                    };
                    if moteur.ui_text_largeur(&test, size) <= max_w {
                        current = test;
                    } else {
                        if !current.is_empty() { out.push(current); }
                        current = word.to_string();
                    }
                }
                if !current.is_empty() {
                    out.push(current);
                } else if para.trim().is_empty() {
                    out.push(String::new());
                }
            }
            if out.is_empty() { out.push(String::new()); }
            out
        };

        let nom_lines = wrap(moteur, &oi.nom, 13.0, usable);
        let empl_lines = wrap(moteur, &oi.emplacement, 11.0, usable);
        let bonus_lines = wrap(moteur, &oi.bonus, 11.0, usable);

        let th = margin
            + nom_lines.len() as f32 * 13.0 * 1.2
            + 4.0
            + empl_lines.len() as f32 * 11.0 * 1.2
            + bonus_lines.len() as f32 * 11.0 * 1.2
            + margin;

        let mut tx = cx + cell + 8.0;
        if tx + tw > sw { tx = cx - tw - 8.0; }
        if tx < 0.0 { tx = 0.0; }
        if tx + tw > sw { tx = (sw - tw).max(0.0); }
        let mut ty = cy;
        if ty < 0.0 { ty = 0.0; }
        if ty + th > sh { ty = (sh - th).max(0.0); }

        moteur.ui_rect(tx, ty, tw, th, [0.08, 0.08, 0.14, 0.95]);
        moteur.ui_rect(tx, ty, tw, 2.0, [0.4, 0.6, 1.0, 1.0]);
        let mut ly = ty + margin;
        for line in &nom_lines {
            moteur.ui_text(tx + margin, ly, line, 13.0, [1.0, 0.84, 0.0, 1.0]);
            ly += 13.0 * 1.2;
        }
        ly += 4.0;
        for line in &empl_lines {
            moteur.ui_text(tx + margin, ly, line, 11.0, [0.9, 0.9, 0.9, 1.0]);
            ly += 11.0 * 1.2;
        }
        for line in &bonus_lines {
            moteur.ui_text(tx + margin, ly, line, 11.0, [0.7, 0.85, 1.0, 1.0]);
            ly += 11.0 * 1.2;
        }
    }

    fn dessiner_panneau_inventaire(moteur: &mut Moteur3D, module: &ModuleHud, heros: &Heros, message_panneau: &str, souris: (f32, f32)) {
        let (x0, y0) = module.position;
        let etat = module;
        let hauteur = module.taille.1;

        // Partie gauche : equipement porte.
        let left_x = x0 + 24.0;
        moteur.ui_text(left_x, y0 + etat.hauteur_barre() + 12.0, "Équipement", 20.0, [1.0, 0.84, 0.0, 1.0]);
        let slot_size = 45.0;
        for (empl, sx, sy) in App::positions_slots_equipement(x0, y0) {
            let survole = souris.0 >= sx && souris.0 <= sx + slot_size && souris.1 >= sy && souris.1 <= sy + slot_size;
            let fond = if survole { [0.2, 0.22, 0.38, 0.9] } else { [0.12, 0.12, 0.22, 0.8] };
            moteur.ui_rect(sx, sy, slot_size, slot_size, fond);
            moteur.ui_text(sx, sy - 14.0, empl.nom(), 10.0, [0.83, 0.83, 0.83, 1.0]);
            if let Some(obj) = heros.equipement.lire(empl) {
                moteur.ui_text(sx + 3.0, sy + 6.0, &obj.nom, 9.0, [1.0, 1.0, 1.0, 1.0]);
            } else {
                moteur.ui_text(sx + 12.0, sy + 16.0, "vide", 10.0, [0.5, 0.5, 0.5, 1.0]);
            }
        }

        // Partie droite : sac en grille.
        let grid_x = x0 + 360.0;
        moteur.ui_text(grid_x, y0 + etat.hauteur_barre() + 12.0, &format!("Sac ({} objet(s))", heros.inventaire.len()), 20.0, [1.0, 0.84, 0.0, 1.0]);
        let cell = 45.0;
        let gap = 4.0;
        let cols = 5usize;
        if heros.inventaire.is_empty() {
            moteur.ui_text(grid_x + 16.0, y0 + 70.0, "(vide — gagne des combats pour du butin)", 16.0, [0.83,0.83,0.83,1.0]);
        }
        for (i, objet) in heros.inventaire.iter().enumerate() {
            let col = i % cols;
            let row = i / cols;
            let cx = grid_x + col as f32 * (cell + gap);
            let cy = y0 + 70.0 + row as f32 * (cell + gap);
            let survole = souris.0 >= cx && souris.0 <= cx + cell && souris.1 >= cy && souris.1 <= cy + cell;
            let fond = if survole { [0.2, 0.22, 0.38, 0.9] } else { [0.12, 0.12, 0.22, 0.8] };
            moteur.ui_rect(cx, cy, cell, cell, fond);
            moteur.ui_text(cx + 2.0, cy + 2.0, &objet.nom, 10.0, [1.0, 1.0, 1.0, 1.0]);
            moteur.ui_text(cx + 2.0, cy + 22.0, &objet.emplacement.nom(), 9.0, [0.83, 0.83, 0.83, 1.0]);
        }

        if !message_panneau.is_empty() {
            moteur.ui_text(left_x, y0 + hauteur - 30.0, message_panneau, 16.0, [1.0,0.65,0.0,1.0]);
        }
    }

    fn positions_slots_equipement(x0: f32, y0: f32) -> Vec<(Emplacement, f32, f32)> {
        let mut v = Vec::new();
        let gauche = [Emplacement::Tete, Emplacement::EpauleG, Emplacement::Torse, Emplacement::PoignetG, Emplacement::MainsG, Emplacement::ArmeG, Emplacement::Jambe, Emplacement::PiedG, Emplacement::DoigtG];
        let droite = [Emplacement::Cou, Emplacement::EpauleD, Emplacement::Cape, Emplacement::PoignetD, Emplacement::MainsD, Emplacement::ArmeD, Emplacement::Ceinture, Emplacement::PiedD, Emplacement::DoigtD];
        // Espacement vertical de 60 px : 45 px pour l'emplacement et 15 px
        // pour son libelle, sans chevaucher l'emplacement precedent.
        for (i, e) in gauche.iter().enumerate() {
            v.push((*e, x0 + 22.5, y0 + 82.0 + i as f32 * 60.0));
        }
        for (i, e) in droite.iter().enumerate() {
            v.push((*e, x0 + 282.5, y0 + 82.0 + i as f32 * 60.0));
        }
        let pierres = [Emplacement::Pierre1, Emplacement::Pierre2, Emplacement::Pierre3, Emplacement::Pierre4, Emplacement::Pierre5, Emplacement::Pierre6];
        for (i, e) in pierres.iter().enumerate() {
            v.push((*e, x0 + 22.5 + i as f32 * 52.0, y0 + 632.0));
        }
        v
    }

}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_none() {
            let attrs = Window::default_attributes().with_title("Lithoria 3D").with_maximized(true);
            let window = Arc::new(event_loop.create_window(attrs).unwrap());
            let moteur = pollster::block_on(Moteur3D::nouveau(window.clone()));
            self.window = Some(window);
            self.moteur = Some(moteur);
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: winit::window::WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => {
                self.sauvegarder_preferences();
                event_loop.exit();
            }
            WindowEvent::Resized(size) => {
                let old = self.moteur.as_ref().map(|m| (m.size.width as f32, m.size.height as f32));
                if let Some(m) = self.moteur.as_mut() { m.redimensionner(size); }
                let sw = size.width as f32;
                let sh = size.height as f32;
                let mut vie_pos = (0.0_f32, 0.0_f32);
                let mut vie_taille = (100.0_f32, 100.0_f32);
                for module in Module::TOUS.iter().chain(Module::PANNEAUX.iter()).chain(Module::COMBAT.iter()) {
                    let module = *module;
                    let etat = self.modules.get_mut(module);
                    if !etat.visible {
                        if !etat.deplace { etat.positionnee = false; }
                        else {
                            let (w, h) = etat.taille;
                            let (x, y) = etat.position;
                            let (ow, oh) = old.unwrap_or((sw, sh));
                            let fx = if ow - w > 0.0 { (x / (ow - w)).clamp(0.0, 1.0) } else { 0.0 };
                            let fy = if oh - h > 0.0 { (y / (oh - h)).clamp(0.0, 1.0) } else { 0.0 };
                            // Accrochage aux bords pour éviter les décalages.
                            let fx = if fx < 0.01 { 0.0 } else if fx > 0.99 { 1.0 } else { fx };
                            let fy = if fy < 0.01 { 0.0 } else if fy > 0.99 { 1.0 } else { fy };
                            let nx = (fx * (sw - w).max(0.0)).clamp(0.0, (sw - w).max(0.0));
                            let ny = (fy * (sh - h).max(0.0)).clamp(0.0, (sh - h).max(0.0));
                            etat.position = (nx, ny);
                        }
                        continue;
                    }
                    if etat.deplace {
                        let (w, h) = etat.taille;
                        let (x, y) = etat.position;
                        let (ow, oh) = old.unwrap_or((sw, sh));
                        let fx = if ow - w > 0.0 { (x / (ow - w)).clamp(0.0, 1.0) } else { 0.0 };
                        let fy = if oh - h > 0.0 { (y / (oh - h)).clamp(0.0, 1.0) } else { 0.0 };
                        let fx = if fx < 0.01 { 0.0 } else if fx > 0.99 { 1.0 } else { fx };
                        let fy = if fy < 0.01 { 0.0 } else if fy > 0.99 { 1.0 } else { fy };
                        let nx = (fx * (sw - w).max(0.0)).clamp(0.0, (sw - w).max(0.0));
                        let ny = (fy * (sh - h).max(0.0)).clamp(0.0, (sh - h).max(0.0));
                        etat.position = (nx, ny);
                    } else {
                        match module {
                            Module::MicroMenu => etat.placer_a_droite(sw, sh),
                            Module::VieCaracteristiques => {
                                etat.placer_en_bas_centre(sw, sh);
                                vie_pos = etat.position;
                                vie_taille = etat.taille;
                            }
                            Module::BarreSortsObjets => etat.placer_a_gauche_de(vie_pos, vie_taille, sw, sh),
                            Module::Emotes => {}
                            Module::MiniCarte => etat.placer_en_bas_droite(sw, sh),
                            Module::Chat => etat.placer_en_bas_gauche(sw, sh),
                            Module::SuiviQuetes => etat.placer_a_gauche_200(sw, sh),
                            Module::Alterations => etat.placer_en_haut_centre(sw, sh),
                            _ => {
                                if etat.positionnee {
                                    etat.centrer(sw, sh);
                                }
                            }
                        }
                    }
                    // Position réelle du module Vie, qu'il soit déplacé ou non,
                    // pour placer la barre de sort au bon endroit.
                    if module == Module::VieCaracteristiques {
                        vie_pos = etat.position;
                        vie_taille = etat.taille;
                    }
                }
                if self.modules.get(Module::Emotes).visible
                    && !self.modules.get(Module::Emotes).deplace
                {
                    let (sw, sh) = (sw, sh);
                    let (chat_pos, chat_taille) = {
                        let c = self.modules.get(Module::Chat);
                        (c.position, c.taille)
                    };
                    self.modules.get_mut(Module::Emotes).placer_a_droite_de(chat_pos, chat_taille, sw, sh);
                }
                let etat = self.modules.get_mut(Module::OrdreCombattants);
                if etat.visible && !etat.deplace {
                    etat.placer_en_haut_centre(sw, sh);
                }
                let etat = self.modules.get_mut(Module::FinDeTour);
                if etat.visible && !etat.deplace {
                    etat.placer_en_haut_centre(sw, sh);
                }
                // Les positions et tailles ajustées par le redimensionnement
                // de la fenêtre sont sauvegardées.
                self.sauvegarder_preferences();
            }
            WindowEvent::ModifiersChanged(m) => {
                self.ctrl_down = m.state().control_key();
                self.shift_down = m.state().shift_key();
                self.alt_down = m.state().alt_key();
                if self.ctrl_down && self.modules.en_glissement() { self.modules.annuler_apercu(); }
            }
            WindowEvent::KeyboardInput { event: KeyEvent { physical_key: PhysicalKey::Code(code), state: ElementState::Pressed, text, .. }, .. } => {
                // Saisie dans le chat.
                if self.chat_saisie_active && !self.options_ouvert && !self.menu_principal_ouvert && self.modules.get(Module::Chat).visible {
                    if code == KeyCode::Escape {
                        self.chat_saisie_active = false;
                        self.mettre_a_jour_titre();
                        return;
                    }
                    if code == KeyCode::Backspace {
                        self.chat_texte_saisi.pop();
                        self.mettre_a_jour_titre();
                        return;
                    }
                    if code == KeyCode::Enter {
                        let texte = self.chat_texte_saisi.trim().to_string();
                        if !texte.is_empty() {
                            // Détermine le canal d'envoi : le premier canal actif, sinon Global.
                            let canal_idx = self.chat_canaux_actifs.iter().position(|&a| a).unwrap_or(0);
                            let canal = CANAUX_CHAT[canal_idx];
                            // En multijoueur, diffuse Global/Map via le réseau.
                            if self.mode == Mode::Multijoueur && (canal == CanalChat::Global || canal == CanalChat::Map) {
                                if let Some(c) = self.client.as_mut() {
                                    let _ = c.envoyer_chat(canal.nom(), &texte);
                                }
                            } else {
                                // Message local.
                                self.chat_seq_counter += 1;
                                self.chat_messages.push(MessageChat {
                                    canal,
                                    expediteur: self.heros.nom.clone(),
                                    texte: texte.clone(),
                                    seq: self.chat_seq_counter,
                                });
                                let i = canal_idx;
                                if !self.chat_canaux_actifs[i] {
                                    self.chat_notif[i] += 1;
                                }
                            }
                        }
                        self.chat_texte_saisi.clear();
                        self.chat_saisie_active = false;
                        self.mettre_a_jour_titre();
                        return;
                    }
                    if let Some(t) = text {
                        for ch in t.chars() {
                            if !ch.is_control() {
                                self.chat_texte_saisi.push(ch);
                            }
                        }
                        self.mettre_a_jour_titre();
                        return;
                    }
                    return;
                }
                // Saisie dans un champ de raccourci (fenêtre Options).
                if self.options_ouvert && self.options_raccourci_actif.is_some() {
                    if code == KeyCode::Escape {
                        self.options_raccourci_actif = None;
                        self.options_texte_raccourci.clear();
                        self.options_raccourci_nouveau = false;
                        self.mettre_a_jour_titre();
                        return;
                    }
                    if code == KeyCode::Backspace {
                        self.options_texte_raccourci.clear();
                        self.options_raccourci_nouveau = false;
                        self.mettre_a_jour_titre();
                        return;
                    }
                    if code == KeyCode::Enter {
                        self.valider_raccourci_actif();
                        self.mettre_a_jour_titre();
                        return;
                    }
                    // Une pression de touche remplit directement le champ (pas de saisie de mot).
                    let touche = match code {
                        KeyCode::Space => Some("Espace".to_string()),
                        KeyCode::F1 => Some("F1".to_string()), KeyCode::F2 => Some("F2".to_string()),
                        KeyCode::F3 => Some("F3".to_string()), KeyCode::F4 => Some("F4".to_string()),
                        KeyCode::F5 => Some("F5".to_string()), KeyCode::F6 => Some("F6".to_string()),
                        KeyCode::F7 => Some("F7".to_string()), KeyCode::F8 => Some("F8".to_string()),
                        KeyCode::F9 => Some("F9".to_string()), KeyCode::F10 => Some("F10".to_string()),
                        KeyCode::F11 => Some("F11".to_string()), KeyCode::F12 => Some("F12".to_string()),
                        _ => text.and_then(|t| t.chars().next()).filter(|c| !c.is_control()).map(|c| c.to_uppercase().to_string()),
                    };
                    if let Some(t) = touche {
                        self.options_texte_raccourci = t;
                        self.options_raccourci_nouveau = false;
                        self.mettre_a_jour_titre();
                        return;
                    }
                    return;
                }
                // Track ctrl via key too
                if code == KeyCode::ControlLeft || code == KeyCode::ControlRight { self.ctrl_down = true; if self.modules.en_glissement() { self.modules.annuler_apercu(); } }
                if code == KeyCode::ShiftLeft || code == KeyCode::ShiftRight { self.shift_down = true; }
                if code == KeyCode::AltLeft || code == KeyCode::AltRight { self.alt_down = true; }

                if code == KeyCode::Escape {
                    if self.mode_editeur {
                        // keep editor but maybe exit? keep
                    }
                    if self.panneau_ouvert() {
                        self.fermer_panneaux(); return;
                    }
                    if self.mode == Mode::Multijoueur {
                        if let Some(c) = self.client.as_mut() { c.quitter(); }
                        self.client = None; self.mode = Mode::Exploration; self.message_jeu = "Multijoueur quitté.".to_string(); self.mettre_a_jour_titre(); return;
                    }
                }
                if code == KeyCode::ControlLeft || code == KeyCode::ControlRight { /* handled */ }

                // Editor toggle
                if code == KeyCode::KeyE && !self.ctrl_down {
                    self.mode_editeur = !self.mode_editeur;
                    self.mettre_a_jour_titre(); return;
                }

                // Panneaux
                if !self.mode_editeur && self.mode == Mode::Exploration {
                    if self.est_raccourci_cfg(code, text.as_deref(), &self.options_raccourci_fiche_carac) {
                        self.basculer_panneau(Module::FicheHeros); return;
                    }
                    if code == KeyCode::KeyS {
                        self.basculer_panneau(Module::Sorts); return;
                    }
                    if self.est_raccourci_cfg(code, text.as_deref(), &self.options_raccourci_ouvrir_inventaire) {
                        self.basculer_panneau(Module::Inventaire); return;
                    }
                }

                let panneau_ouvert = self.panneau_ouvert();

                // Contenu panneaux
                if panneau_ouvert && !self.mode_editeur && self.mode == Mode::Exploration {
                    if self.modules.get(Module::FicheHeros).visible {
                        // Saisie dans le champ de quantite selectionne.
                        if self.champ_carac.is_some() {
                            // Chiffres saisis selon le texte produit par le clavier
                            // (toutes dispositions et pavé numérique).
                            if let Some(t) = text.as_ref() {
                                let mut modifie = false;
                                for ch in t.chars() {
                                    if ch.is_ascii_digit() {
                                        if self.champ_nouveau { self.texte_champ.clear(); self.champ_nouveau = false; }
                                        if self.texte_champ.len() >= 4 { continue; }
                                        self.texte_champ.push(ch);
                                        modifie = true;
                                    }
                                }
                                if modifie { self.mettre_a_jour_titre(); return; }
                            }
                            if code == KeyCode::Backspace {
                                self.texte_champ.pop();
                                self.champ_nouveau = false;
                                self.mettre_a_jour_titre(); return;
                            }
                            if code == KeyCode::Enter {
                                let i = self.champ_carac.unwrap();
                                if let Ok(v) = self.texte_champ.parse::<i32>() {
                                    let spent = [self.heros.points_repartis.force as i32, self.heros.points_repartis.agilite as i32, self.heros.points_repartis.intelligence as i32, self.heros.points_repartis.chance as i32, self.heros.points_repartis.vitalite as i32, self.heros.points_repartis.sagesse as i32];
                                    let total_dispo = self.heros.points_carac as i32 + spent.iter().sum::<i32>();
                                    let total_other: i32 = self.modif_carac.iter().enumerate()
                                        .filter(|(j, _)| *j != i).map(|(_, v)| *v).sum();
                                    let max_for_i = (total_dispo - total_other).max(0);
                                    self.modif_carac[i] = v.clamp(0, max_for_i);
                                }
                                self.texte_champ = self.modif_carac[i].to_string();
                                self.champ_carac = None;
                                self.champ_nouveau = false;
                                self.mettre_a_jour_titre(); return;
                            }
                        }
                    }
                }

                // Raccourci « Fin de tour » : pendant la phase de placement, valide
                // le placement (bouton « Prêt ») ; sinon passe le tour.
                if self.mode == Mode::Combat && !self.partie.combat_termine && self.est_raccourci_fin_de_tour(code, text.as_deref()) {
                    if !self.partie.placement_termine {
                        self.partie.placement_termine = true;
                        self.partie.set_message("Prêt ! Le combat commence.".to_string());
                        self.mettre_a_jour_titre(); return;
                    }
                    if self.partie.etat.est_tour_joueur() {
                        if self.anim_en_cours {
                            // On laisse le déplacement se terminer avant de passer le tour.
                            self.fin_tour_demandee = true;
                        } else {
                            self.partie.terminer_tour_joueur();
                            self.monstre_attente = 0.0;
                        }
                        self.mettre_a_jour_titre(); return;
                    }
                }

                // En combat, les raccourcis restent actifs même si un panneau est ouvert.
                if !panneau_ouvert || self.mode == Mode::Combat {
                    // Éditeur
                    if self.mode_editeur {
                        if code == KeyCode::Digit1 { self.type_selectionne = TypeCase::Herbe; self.mettre_a_jour_titre(); return; }
                        if code == KeyCode::Digit2 { self.type_selectionne = TypeCase::Mur; self.mettre_a_jour_titre(); return; }
                        if code == KeyCode::Digit3 { self.type_selectionne = TypeCase::Eau; self.mettre_a_jour_titre(); return; }
                        if code == KeyCode::Digit4 { self.type_selectionne = TypeCase::Menhir; self.mettre_a_jour_titre(); return; }
                        let delta = match code {
                            KeyCode::ArrowUp => Some((0,-1)), KeyCode::ArrowDown => Some((0,1)),
                            KeyCode::ArrowLeft => Some((-1,0)), KeyCode::ArrowRight => Some((1,0)),
                            _ => None,
                        };
                        if let Some((dx,dy)) = delta {
                            let nx = (self.cursor.x + dx).clamp(0, self.carte.largeur as i32 - 1);
                            let ny = (self.cursor.y + dy).clamp(0, self.carte.hauteur as i32 - 1);
                            self.cursor = Position::nouveau(nx, ny);
                            self.mettre_a_jour_titre(); return;
                        }
                        if code == KeyCode::Enter {
                            self.carte.set_case(&self.cursor, self.type_selectionne);
                            self.mettre_a_jour_titre(); return;
                        }
                        if code == KeyCode::KeyS && self.ctrl_down {
                            match sauvegarder_map(&self.carte, "ma_map.json") {
                                Ok(_) => self.message_jeu = "Map sauvegardée : ma_map.json".to_string(),
                                Err(e) => self.message_jeu = format!("Erreur : {}", e),
                            }
                            self.mettre_a_jour_titre(); return;
                        }
                        if code == KeyCode::KeyL && self.ctrl_down {
                            match charger_map("ma_map.json") {
                                Ok(nc) => { self.carte = nc; self.message_jeu = "Map chargée : ma_map.json".to_string(); }
                                Err(e) => self.message_jeu = format!("Erreur : {}", e),
                            }
                            self.mettre_a_jour_titre(); return;
                        }
                        return;
                    }


                    // Exploration
                    if self.mode == Mode::Exploration {
                        let delta = match code {
                            KeyCode::ArrowUp => Some((0,-1)), KeyCode::ArrowDown => Some((0,1)),
                            KeyCode::ArrowLeft => Some((-1,0)), KeyCode::ArrowRight => Some((1,0)),
                            _ => None,
                        };
                        if let Some((dx,dy)) = delta {
                            let np = Position::nouveau(self.pos_joueur.x+dx, self.pos_joueur.y+dy);
                            if self.carte.est_dans(&np) {
                                let ok = self.carte.case(&np).map(|t| t.est_praticable_dans(&Contexte::Exploration)).unwrap_or(false);
                                if ok {
                                    self.pos_joueur = np;
                                    if let Some(mp) = self.monstre_pos {
                                        if self.pos_joueur.distance_chebyshev(&mp) <= 1 {
                                            self.partie.demarrer_combat(&self.heros, self.pos_joueur, mp);
                                            self.partie.placer_heros_aleatoire(&self.carte);
                                            self.partie.placer_monstre_placement(&self.carte);
                                            self.placement_timer = 30.0;
                                            self.mode = Mode::Combat;
                                            self.monstre_attente = 0.0; self.combat_retourne = false;
                                            self.message_jeu = "Combat !".to_string();
                                        }
                                    }
                                    if self.mode == Mode::Exploration {
                                        self.verifier_sortie();
                                    }
                                }
                            }
                            self.mettre_a_jour_titre(); return;
                        }
                    }

                    // Combat
                    if self.mode == Mode::Combat && !self.partie.combat_termine && self.partie.placement_termine {
                        // Raccourcis configurés des emplacements de la barre rapide.
                        let touche = if let Some(t) = text { t.chars().next().map(|c| c.to_string().to_uppercase()) } else { None };
                        let touche = touche.or_else(|| match code {
                            KeyCode::F1 => Some("F1".to_string()), KeyCode::F2 => Some("F2".to_string()),
                            KeyCode::F3 => Some("F3".to_string()), KeyCode::F4 => Some("F4".to_string()),
                            KeyCode::F5 => Some("F5".to_string()), KeyCode::F6 => Some("F6".to_string()),
                            KeyCode::F7 => Some("F7".to_string()), KeyCode::F8 => Some("F8".to_string()),
                            KeyCode::F9 => Some("F9".to_string()), KeyCode::F10 => Some("F10".to_string()),
                            KeyCode::F11 => Some("F11".to_string()), KeyCode::F12 => Some("F12".to_string()),
                            KeyCode::Space => Some("SPACE".to_string()),
                            _ => None,
                        });
                        let mut slot_raccourci: Option<usize> = None; // 0..11 ligne 1, 100..111 ligne 2, 200..211 ligne 3
                        if let Some(ref t) = touche {
                            let canon_t = match t.as_str() {
                                "ESPACE" | "SPACE" | "SPACEBAR" | " " => "SPACE".to_string(),
                                s => s.to_string(),
                            };
                            for (i, r) in self.options_raccourcis.iter().enumerate() {
                                let rc = r.trim();
                                if !rc.is_empty() {
                                    let canon_r = match rc.to_uppercase().as_str() {
                                        "ESPACE" | "SPACE" | "SPACEBAR" | " " => "SPACE".to_string(),
                                        s => s.to_string(),
                                    };
                                    if canon_r == canon_t { slot_raccourci = Some(i); break; }
                                }
                            }
                            if slot_raccourci.is_none() {
                                for (i, r) in self.options_raccourcis2.iter().enumerate() {
                                    let rc = r.trim();
                                    if !rc.is_empty() {
                                        let canon_r = match rc.to_uppercase().as_str() {
                                            "ESPACE" | "SPACE" | "SPACEBAR" | " " => "SPACE".to_string(),
                                            s => s.to_string(),
                                        };
                                        if canon_r == canon_t { slot_raccourci = Some(100 + i); break; }
                                    }
                                }
                            }
                            if slot_raccourci.is_none() {
                                for (i, r) in self.options_raccourcis3.iter().enumerate() {
                                    let rc = r.trim();
                                    if !rc.is_empty() {
                                        let canon_r = match rc.to_uppercase().as_str() {
                                            "ESPACE" | "SPACE" | "SPACEBAR" | " " => "SPACE".to_string(),
                                            s => s.to_string(),
                                        };
                                        if canon_r == canon_t { slot_raccourci = Some(200 + i); break; }
                                    }
                                }
                            }
                        }
                        // Coup de poing : sélectionne le sort comme les autres sorts.
                        let modificateur = self.ctrl_down || self.shift_down || self.alt_down;
                        if !modificateur {
                            if let Some(ref t) = touche {
                                let canon_t = match t.as_str() {
                                    "ESPACE" | "SPACE" | "SPACEBAR" | " " => "SPACE".to_string(),
                                    s => s.to_string(),
                                };
                                let rc = self.options_raccourci_corps_a_corps.trim();
                                let canon_r = if rc.is_empty() { String::new() } else {
                                    match rc.to_uppercase().as_str() {
                                        "ESPACE" | "SPACE" | "SPACEBAR" | " " => "SPACE".to_string(),
                                        s => s.to_string(),
                                    }
                                };
                                if !rc.is_empty() && canon_r == canon_t {
                                    let so = self.partie.sorts.iter().find(|x| x.nom == "Coup de Poing").cloned()
                                        .or_else(|| mon_jeu_dragon::donnees::charger_sorts().into_iter().find(|x| x.nom == "Coup de Poing"));
                                    if let Some(so) = so {
                                        if self.partie.sort_lancable(&so) {
                                            self.partie.sort = so.clone();
                                            self.partie.carac_lanceur = self.heros.stats().caracteristiques.get(self.partie.sort.caracteristique);
                                            self.sort_selectionne = true;
                                        }
                                    }
                                    self.mettre_a_jour_titre(); return;
                                }
                            }
                        }

                        if !modificateur {
                        if let Some(i) = slot_raccourci {
                            // i < 12 : ligne 1 ; i < 200 : ligne 2 ; sinon ligne 3.
                            let nom_sort = if i < 12 {
                                self.barre_sorts[i].clone()
                            } else if i < 200 {
                                self.barre_sorts2[i - 100].clone()
                            } else {
                                self.barre_sorts3[i - 200].clone()
                            };
                            if let Some(nom) = nom_sort {
                                if let Some(so) = self.partie.sorts.iter().find(|x| x.nom == nom) {
                                    if self.partie.sort_lancable(so) {
                                        self.partie.sort = so.clone();
                                        self.partie.carac_lanceur = self.heros.stats().caracteristiques.get(self.partie.sort.caracteristique);
                                        self.sort_selectionne = true;
                                    }
                                }
                            }
                            self.mettre_a_jour_titre(); return;
                        }
                        }

                        let i_sort = match code {
                            KeyCode::Digit1 => Some(0usize), KeyCode::Digit2 => Some(1), KeyCode::Digit3 => Some(2),
                            KeyCode::Digit4 => Some(3), KeyCode::Digit5 => Some(4), KeyCode::Digit6 => Some(5),
                            KeyCode::Digit7 => Some(6), KeyCode::Digit8 => Some(7), KeyCode::Digit9 => Some(8),
                            _ => None,
                        };
                        if !modificateur {
                        if let Some(i) = i_sort {
                            let nom_sort = self.barre_sorts.get(i).and_then(|x| x.clone())
                                .or_else(|| self.partie.sorts.get(i).map(|s| s.nom.clone()));
                            if let Some(nom) = nom_sort {
                                if let Some(so) = self.partie.sorts.iter().find(|x| x.nom == nom) {
                                    if self.partie.sort_lancable(so) {
                                        self.partie.sort = so.clone();
                                        self.partie.carac_lanceur = self.heros.stats().caracteristiques.get(self.partie.sort.caracteristique);
                                        self.sort_selectionne = true;
                                    }
                                }
                            }
                            self.mettre_a_jour_titre(); return;
                        }
                        }
                        let delta = match code {
                            KeyCode::ArrowUp => Some((0,-1)), KeyCode::ArrowDown => Some((0,1)),
                            KeyCode::ArrowLeft => Some((-1,0)), KeyCode::ArrowRight => Some((1,0)),
                            _ => None,
                        };
                        if let Some((dx,dy)) = delta {
                            if self.partie.etat.est_tour_joueur() && !self.sort_selectionne {
                                if self.anim_en_cours {
                                    self.anim_en_cours = false;
                                    self.progression_anim = 0.0;
                                    self.chemin_anim.clear();
                                    self.hero_visuel = (self.partie.pos_heros.x as f32, self.partie.pos_heros.y as f32);
                                }
                                let depuis = self.partie.pos_heros;
                                let vers = Position::nouveau(depuis.x+dx, depuis.y+dy);
                                self.partie.avancer_sur(&self.carte, &depuis, &vers);
                            }
                            self.mettre_a_jour_titre(); return;
                        }
                        if code == KeyCode::Space && self.partie.etat.est_tour_joueur() {
                            if self.anim_en_cours {
                                // On laisse le déplacement se terminer avant de passer le tour.
                                self.fin_tour_demandee = true;
                            } else {
                                self.cible_en_attente = None;
                                self.partie.terminer_tour_joueur();
                                self.monstre_attente = 0.0;
                            }
                            self.mettre_a_jour_titre(); return;
                        }
                    }

                    // Multijoueur
                    if self.mode == Mode::Multijoueur {
                        let mut perte: Option<String> = None;
                        if let Some(c) = self.client.as_mut() {
                            c.mettre_a_jour();
                            if !c.connecte {
                                perte = Some(c.refus.clone().unwrap_or_else(|| "Connexion perdue.".to_string()));
                            } else {
                                if c.etat.as_ref().is_some_and(|e| e.termine) && code == KeyCode::KeyR {
                                    let _ = c.envoyer(Action::Revanche);
                                }
                                if c.est_mon_tour() {
                                    // déplacement/sort gérés par souris (voir MouseInput)
                                }
                                if code == KeyCode::Space { let _ = c.envoyer(Action::FinDeTour); }
                            }
                        }
                        if let Some(raison) = perte {
                            self.client = None; self.mode = Mode::Exploration; self.message_jeu = format!("Connexion fermée : {}", raison);
                        }
                        self.mettre_a_jour_titre(); return;
                    }
                }

                self.mettre_a_jour_titre();
            }
            WindowEvent::KeyboardInput { event: KeyEvent { physical_key: PhysicalKey::Code(code), state: ElementState::Released, .. }, .. } => {
                if code == KeyCode::ControlLeft || code == KeyCode::ControlRight { self.ctrl_down = false; if self.modules.en_glissement() { self.modules.annuler_apercu(); } }
                if code == KeyCode::ShiftLeft || code == KeyCode::ShiftRight { self.shift_down = false; }
                if code == KeyCode::AltLeft || code == KeyCode::AltRight { self.alt_down = false; }
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let dy = match delta {
                    winit::event::MouseScrollDelta::LineDelta(_, y) => y * 120.0,
                    winit::event::MouseScrollDelta::PixelDelta(p) => p.y as f32,
                };
                // Défilement du contenu de la fenêtre Options si la souris est dessus.
                if self.options_ouvert {
                    let (sw, sh) = self.moteur.as_ref().map(|m| (m.size.width as f32, m.size.height as f32)).unwrap_or((1280.0, 720.0));
                    let pw = 520.0f32;
                    let ph = 760.0f32;
                    let px = (sw - pw) / 2.0;
                    let py = (sh - ph) / 2.0;
                    let (mx, my) = self.mouse_pos;
                    if mx >= px && mx <= px + pw && my >= py && my <= py + ph {
                        self.options_scroll -= dy;
                        let visible_h = ph - 132.0;
                        let max_scroll = (self.options_contenu_hauteur - visible_h).max(0.0);
                        if self.options_scroll < 0.0 { self.options_scroll = 0.0; }
                        if self.options_scroll > max_scroll { self.options_scroll = max_scroll; }
                        self.mettre_a_jour_titre();
                        return;
                    }
                }
                // Défilement du module Chat si la souris est dessus.
                if self.modules.get(Module::Chat).visible {
                    let etat = self.modules.get(Module::Chat);
                    let (cx, cy) = etat.position;
                    let (cw, ch) = etat.taille;
                    let (mx, my) = self.mouse_pos;
                    if mx >= cx && mx <= cx + cw && my >= cy && my <= cy + ch {
                        self.chat_auto_scroll = false;
                        self.chat_scroll -= dy;
                        if self.chat_scroll < 0.0 { self.chat_scroll = 0.0; }
                        if self.chat_scroll > self.chat_max_scroll { self.chat_scroll = self.chat_max_scroll; }
                        if self.chat_max_scroll <= 0.0 || self.chat_scroll >= self.chat_max_scroll - 0.5 {
                            self.chat_auto_scroll = true;
                        }
                        self.mettre_a_jour_titre();
                        return;
                    }
                }
                self.zoomer_camera(dy);
                if let Some(m) = self.moteur.as_mut() {
                    let px = self.hero_visuel.0;
                    let pz = (self.carte.hauteur as f32 - 1.0) - self.hero_visuel.1;
                    m.camera.target = Vec3::new(px, 0.0, pz);
                    let d = 8.0 * self.zoom_camera;
                    m.camera.position = Vec3::new(px, d, pz + d);
                }
            }
            WindowEvent::MouseInput { state: ElementState::Released, button, .. } => {
                if matches!(button, winit::event::MouseButton::Left) {
                    self.chat_scroll_dragging = false;
                    self.options_scroll_dragging = false;
                    // Fin du glisser-déposer d'un sort.
                    if let Some(d) = self.drag_sort.take() {
                        let (mx, my) = self.mouse_pos;
                        let dragging = self.sort_dragging;
                        self.sort_dragging = false;
                        if dragging {
                            // Déterminer la case de la barre sous la souris.
                            let mut cible: Option<usize> = None;
                            let etat_barre = self.modules.get(Module::BarreSortsObjets);
                            if etat_barre.visible {
                                let (x0, y0) = etat_barre.position;
                                let cell = 30.0_f32; let gap = 4.0_f32;
                                for row in 0..3usize {
                                    for i in 0..12usize {
                                        let cx = x0 + 8.0 + i as f32 * (cell + gap);
                                        let cy = y0 + etat_barre.hauteur_barre() + 6.0 + row as f32 * (cell + gap);
                                        if mx >= cx && mx <= cx + cell && my >= cy && my <= cy + cell {
                                            cible = Some(row * 12 + i);
                                            break;
                                        }
                                    }
                                    if cible.is_some() { break; }
                                }
                            }
                            match cible {
                                Some(i) => {
                                    let dst_row = i / 12;
                                    let dst_idx = i % 12;
                                    match d.source {
                                        DragSource::Panneau => {
                                            *self.barre_slot_mut(dst_row, dst_idx) = Some(d.nom.clone());
                                        }
                                        DragSource::Barre(j) => {
                                            let src_row = j / 12;
                                            let src_idx = j % 12;
                                            if i != j {
                                                if dst_row == src_row {
                                                    let tmp = self.barre_slot(dst_row, src_idx);
                                                    *self.barre_slot_mut(dst_row, dst_idx) = Some(d.nom.clone());
                                                    *self.barre_slot_mut(dst_row, src_idx) = tmp;
                                                } else {
                                                    // Cross-row move: copy and clear source.
                                                    *self.barre_slot_mut(dst_row, dst_idx) = Some(d.nom.clone());
                                                    *self.barre_slot_mut(src_row, src_idx) = None;
                                                }
                                            }
                                        }
                                    }
                                }
                                None => {
                                    // Retirer si la source est la barre.
                                    if let DragSource::Barre(j) = d.source {
                                        *self.barre_slot_mut(j / 12, j % 12) = None;
                                    }
                                }
                            }
                            self.sauvegarder_barre_sorts();
                            self.mettre_a_jour_titre();
                        } else {
                            // Pas de déplacement : clic simple. Sélection de sort en combat si barre.
                            if self.mode == Mode::Combat && !self.partie.combat_termine && self.partie.placement_termine {
                                if let DragSource::Barre(i) = d.source {
                                    let nom_opt = self.barre_slot(i / 12, i % 12);
                                    if let Some(nom) = nom_opt {
                                        let lancable = self.partie.sorts.iter().find(|x| x.nom == nom).map(|so| self.partie.sort_lancable(so)).unwrap_or(false);
                                        if lancable {
                                            if self.sort_selectionne && self.partie.sort.nom == nom {
                                                self.sort_selectionne = false;
                                            } else {
                                                if let Some(sort) = self.partie.sorts.iter().find(|x| x.nom == nom) {
                                                    self.partie.sort = sort.clone();
                                                    self.partie.carac_lanceur = self.heros.stats().caracteristiques.get(self.partie.sort.caracteristique);
                                                }
                                                self.sort_selectionne = true;
                                            }
                                            self.mettre_a_jour_titre();
                                        }
                                    }
                                }
                            }
                        }
                    }
                    self.modules.fin_glissement();
                    self.modules.fin_redimensionnement();
                    self.curseur_taille_badges_actif = false;
                    self.sauvegarder_preferences();
                }
            }
            WindowEvent::CursorMoved { position, .. } => {
                self.mouse_pos = (position.x as f32, position.y as f32);
                // Mise à jour du glisser-déposer de sort.
                if let Some(d) = self.drag_sort.as_mut() {
                    let (mx, my) = self.mouse_pos;
                    if (mx - self.drag_start.0).abs() > 4.0 || (my - self.drag_start.1).abs() > 4.0 {
                        self.sort_dragging = true;
                    }
                    d.mx = mx;
                    d.my = my;
                }
                // Glissement de la barre de défilement du chat.
                if self.chat_scroll_dragging {
                    let total_h = self.chat_msg_h + self.chat_max_scroll;
                    if total_h > 0.0 && self.chat_track_h > 0.0 {
                        let thumb_h = (self.chat_msg_h / total_h * self.chat_track_h).max(20.0);
                        if self.chat_track_h > thumb_h && self.chat_max_scroll > 0.0 {
                            let rel = (self.mouse_pos.1 - self.chat_track_y - thumb_h / 2.0)
                                / (self.chat_track_h - thumb_h);
                            let rel = rel.clamp(0.0, 1.0);
                            self.chat_scroll = rel * self.chat_max_scroll;
                            if self.chat_scroll >= self.chat_max_scroll - 0.5 {
                                self.chat_auto_scroll = true;
                            } else {
                                self.chat_auto_scroll = false;
                            }
                        }
                    }
                }
                // Glissement de la barre de défilement des Options.
                if self.options_scroll_dragging {
                    let total_h = self.options_contenu_hauteur;
                    let visible_h = self.options_track_h;
                    let max_scroll = (total_h - visible_h).max(0.0);
                    if max_scroll > 0.0 && visible_h > 0.0 {
                        let ratio = visible_h / total_h;
                        let bar_h = (visible_h * ratio).max(20.0);
                        if visible_h > bar_h {
                            let rel = (self.mouse_pos.1 - self.options_track_y - bar_h / 2.0)
                                / (visible_h - bar_h);
                            let rel = rel.clamp(0.0, 1.0);
                            self.options_scroll = rel * max_scroll;
                        }
                    }
                }
                // Détection du sort survolé (infobulle) dans la barre de sorts (combat et exploration).
                // Pas d'infobulle pendant un glisser-déposer : seulement au survol.
                self.sort_survole = None;
                {
                    let etat = self.modules.get(Module::BarreSortsObjets);
                    if etat.visible && self.drag_sort.is_none() {
                        let (x0, y0) = etat.position;
                        let cell = 30.0_f32; let gap = 4.0_f32;
                        for row in 0..3usize {
                            for i in 0..12usize {
                                let cx = x0 + 8.0 + i as f32 * (cell + gap);
                                let cy = y0 + etat.hauteur_barre() + 6.0 + row as f32 * (cell + gap);
                                let mx = self.mouse_pos.0; let my = self.mouse_pos.1;
                                let arr = match row { 0 => &self.barre_sorts, 1 => &self.barre_sorts2, _ => &self.barre_sorts3 };
                                if mx >= cx && mx <= cx + cell && my >= cy && my <= cy + cell && arr[i].is_some() {
                                    self.sort_survole = Some(row * 12 + i);
                                }
                            }
                        }
                    }
                }
                // Détection du sort survolé dans le panneau Sorts.
                self.sort_survole_panneau = None;
                let etat_panneau = self.modules.get(Module::Sorts);
                if etat_panneau.visible && self.drag_sort.is_none() {
                    let (x0, y0) = etat_panneau.position;
                    let entry_w = 120.0_f32; let entry_h = 34.0_f32; let gap = 4.0_f32; let cols = 3usize;
                    let liste = self.sorts_panneau_actifs();
                    for (i, _s) in liste.iter().enumerate() {
                        let col = i % cols;
                        let row = i / cols;
                        let cx = x0 + 24.0 + col as f32 * (entry_w + gap);
                        let cy = y0 + etat_panneau.hauteur_barre() + 12.0 + 40.0 + row as f32 * (entry_h + gap);
                        let mx = self.mouse_pos.0; let my = self.mouse_pos.1;
                        if mx >= cx && mx <= cx + entry_w && my >= cy && my <= cy + entry_h {
                            self.sort_survole_panneau = Some(i);
                        }
                    }
                }
                // Détection de l'objet survolé (infobulle) dans le panneau Inventaire.
                self.objet_survole = None;
                self.equipement_survole = None;
                let etat_inv = self.modules.get(Module::Inventaire);
                if etat_inv.visible && self.drag_sort.is_none() {
                    let (x0, y0) = etat_inv.position;
                    let cell = 45.0_f32; let gap = 4.0_f32; let cols = 5usize;
                    let mx = self.mouse_pos.0; let my = self.mouse_pos.1;
                    for (i, _o) in self.heros.inventaire.iter().enumerate() {
                        let cx = x0 + 360.0 + (i % cols) as f32 * (cell + gap);
                        let cy = y0 + 70.0 + (i / cols) as f32 * (cell + gap);
                        if mx >= cx && mx <= cx + cell && my >= cy && my <= cy + cell {
                            self.objet_survole = Some(i);
                        }
                    }
                    for (empl, sx, sy) in App::positions_slots_equipement(x0, y0) {
                        if mx >= sx && mx <= sx + 45.0 && my >= sy && my <= sy + 45.0
                            && self.heros.equipement.lire(empl).is_some() {
                            self.equipement_survole = Some(empl);
                        }
                    }
                }
                if self.curseur_taille_badges_actif {
                    if let Some(module) = self.modules.menu_options_ouvert() {
                        if module == Module::VieCaracteristiques {
                            let (sw, sh) = self.moteur.as_ref().map_or((1280.0, 720.0), |m| (m.size.width as f32, m.size.height as f32));
                            let menu = self.modules.rect_menu_options(module, sw, sh);
                            let valeur = ModulesHud::valeur_curseur_taille_badges(self.mouse_pos.0, menu);
                            self.modules.get_mut(module).definir_taille_badges(valeur);
                        }
                    }
                }
                if self.modules.en_redimensionnement() {
                    let (sw, sh) = self.moteur.as_ref().map_or((f32::INFINITY, f32::INFINITY), |m| (m.size.width as f32, m.size.height as f32));
                    self.modules.redimensionner(self.mouse_pos.0, self.mouse_pos.1, sw, sh);
                } else if self.modules.en_glissement() {
                    let (sw, sh) = self.moteur.as_ref().map_or((f32::INFINITY, f32::INFINITY), |m| (m.size.width as f32, m.size.height as f32));
                    self.modules.glisser(self.mouse_pos.0, self.mouse_pos.1, sw, sh, !self.ctrl_down);
                }
                // Curseur adapté aux poignées de redimensionnement.
                if !self.modules.en_redimensionnement() && !self.modules.en_glissement() {
                    if let Some(window) = self.window.as_ref() {
                        if let Some(poignee) = self.modules.poignee_sous(self.mouse_pos.0, self.mouse_pos.1) {
                            use winit::window::CursorIcon;
                            let icon = match poignee {
                                mon_jeu_dragon::modules::PoigneeRedimensionnement::Gauche | mon_jeu_dragon::modules::PoigneeRedimensionnement::Droite => CursorIcon::EwResize,
                                mon_jeu_dragon::modules::PoigneeRedimensionnement::Haut | mon_jeu_dragon::modules::PoigneeRedimensionnement::Bas => CursorIcon::NsResize,
                                mon_jeu_dragon::modules::PoigneeRedimensionnement::HautGauche | mon_jeu_dragon::modules::PoigneeRedimensionnement::BasDroite => CursorIcon::NwseResize,
                                mon_jeu_dragon::modules::PoigneeRedimensionnement::HautDroite | mon_jeu_dragon::modules::PoigneeRedimensionnement::BasGauche => CursorIcon::NeswResize,
                            };
                            window.set_cursor(icon);
                        } else {
                            window.set_cursor(winit::window::CursorIcon::Default);
                        }
                    }
                }
            }
            WindowEvent::MouseInput { state: ElementState::Pressed, button, .. } => {
                let (mx, my) = self.mouse_pos;
                // Clic en dehors d'un champ de saisie de texte : perte de focus (blur).
                if matches!(button, winit::event::MouseButton::Left) {
                    self.chat_saisie_active = false;
                    self.champ_carac = None;
                    self.texte_champ.clear();
                    self.champ_nouveau = false;
                }
                // Désélection du sort si le clic n'est pas sur une case valide de lancement.
                if matches!(button, winit::event::MouseButton::Left) && self.sort_selectionne {
                    let mut case_valide = false;
                    let sur_panneau = self.modules.sous(mx, my).is_some()
                        || self.options_ouvert
                        || self.menu_principal_ouvert;
                    if !sur_panneau && self.mode == Mode::Combat && !self.partie.combat_termine && self.partie.placement_termine && self.partie.etat.est_tour_joueur() && self.partie.sort_lancable(&self.partie.sort) {
                        if let Some(m) = self.moteur.as_ref() {
                            if let Some(pos_brut) = Self::case_sous_souris(m, mx, my) {
                                let pos = Position::nouveau(pos_brut.x, self.carte.hauteur as i32 - 1 - pos_brut.y);
                                if self.carte.est_dans(&pos) {
                                    let valides = self.partie.cases_de_sort(&self.carte);
                                    case_valide = valides.contains(&pos);
                                }
                            }
                        }
                    }
                    if self.options_ouvert {
                        let (sw, sh) = self.moteur.as_ref().map(|m| (m.size.width as f32, m.size.height as f32)).unwrap_or((1280.0, 720.0));
                        let pw = 520.0f32; let ph = 760.0f32;
                        let px = (sw - pw) / 2.0; let py = (sh - ph) / 2.0;
                        if mx >= px && mx <= px + pw && my >= py && my <= py + ph {
                            case_valide = false;
                        }
                    }
                    if !case_valide {
                        self.sort_selectionne = false;
                        self.mettre_a_jour_titre();
                    }
                }
                // Menu principal : gestion des clics (avant tout le reste).
                if matches!(button, winit::event::MouseButton::Left) {
                    let (sw, sh) = self.moteur.as_ref().map(|m| (m.size.width as f32, m.size.height as f32)).unwrap_or((1280.0, 720.0));
                    if self.menu_principal_ouvert {
                        let pw = 300.0f32;
                        let btn_h = 40.0f32;
                        let gap = 8.0f32;
                        let labels = ["Changer de personnage", "Changer de serveur", "Options", "Quitter Lithoria", "Revenir au jeu"];
                        let n = labels.len() as f32;
                        let ph = n * btn_h + (n - 1.0) * gap + 20.0;
                        let px = (sw - pw) / 2.0;
                        let py = (sh - ph) / 2.0;
                        let mut clic_interieur = false;
                        for (i, label) in labels.iter().enumerate() {
                            let by = py + 10.0 + i as f32 * (btn_h + gap);
                            if mx >= px + 10.0 && mx <= px + pw - 10.0 && my >= by && my <= by + btn_h {
                                clic_interieur = true;
                                match *label {
                                    "Revenir au jeu" => { self.menu_principal_ouvert = false; }
                                    "Quitter Lithoria" => { self.sauvegarder_preferences(); event_loop.exit(); }
                                    "Options" => { self.options_ouvert = true; self.options_onglet = 0; self.menu_principal_ouvert = false; self.chat_saisie_active = false; }
                                    _ => { self.message_jeu = format!("{} : bientôt disponible", label); self.menu_principal_ouvert = false; }
                                }
                                break;
                            }
                        }
                        if !clic_interieur {
                            self.menu_principal_ouvert = false;
                        }
                        return;
                    } else {
                        let btn_w = 150.0f32;
                        let btn_h = 30.0f32;
                        let bx = sw - btn_w - 10.0;
                        let by = 10.0f32;
                        if mx >= bx && mx <= bx + btn_w && my >= by && my <= by + btn_h {
                            self.menu_principal_ouvert = true;
                            self.chat_saisie_active = false;
                            return;
                        }
                    }
                }
                // Fenêtre Options : gestion des clics.
                if self.options_ouvert && matches!(button, winit::event::MouseButton::Left) {
                    // Valide le champ de raccourci actif avant tout autre traitement (désélection).
                    self.valider_raccourci_actif();
                    // Un champ de la fiche ou du chat ne garde pas le focus.
                    self.chat_saisie_active = false;
                    self.champ_carac = None;
                    self.texte_champ.clear();
                    self.champ_nouveau = false;
                    let (sw, sh) = self.moteur.as_ref().map(|m| (m.size.width as f32, m.size.height as f32)).unwrap_or((1280.0, 720.0));
                    let pw = 520.0f32;
                    let ph = 760.0f32;
                    let px = (sw - pw) / 2.0;
                    let py = (sh - ph) / 2.0;
                    // Onglets.
                    let tab_y = py + 40.0;
                    let tab_h = 28.0f32;
                    let tab_w = (pw - 20.0) / 2.0;
                    for i in 0..2usize {
                        let tx = px + 10.0 + i as f32 * tab_w;
                        if mx >= tx && mx <= tx + tab_w && my >= tab_y && my <= tab_y + tab_h {
                            self.options_onglet = i;
                            self.options_raccourci_actif = None;
                            self.options_texte_raccourci.clear();
                            self.options_raccourci_nouveau = false;
                            return;
                        }
                    }
                    // Clic sur la barre de défilement des Options : démarre le glissement.
                    {
                        let content_top = tab_y + tab_h + 8.0;
                        let content_bottom = py + ph - 32.0 - 16.0 - 8.0;
                        let visible_h = content_bottom - content_top;
                        let track_x = px + pw - 14.0;
                        let track_y = content_top;
                        let track_h = visible_h;
                        let total_h = self.options_contenu_hauteur;
                        let max_scroll = (total_h - visible_h).max(0.0);
                        if mx >= track_x && mx <= track_x + 6.0 && my >= track_y && my <= track_y + track_h && max_scroll > 0.0 {
                            self.options_scroll_dragging = true;
                            let ratio = visible_h / total_h;
                            let bar_h = (visible_h * ratio).max(20.0);
                            if track_h > bar_h {
                                let rel = (my - track_y - bar_h / 2.0) / (track_h - bar_h);
                                let rel = rel.clamp(0.0, 1.0);
                                self.options_scroll = rel * max_scroll;
                            }
                            return;
                        }
                    }
                    // Clic sur une catégorie : afficher/masquer.
                    {
                        let cats: &[&str] = if self.options_onglet == 0 {
                            &["Jeu", "Interface", "Affichage", "Son"]
                        } else {
                            &["Générale", "Menus", "Infobulle", "Discussion", "Options", "Combat", "Barre de raccourcis rapide", "Divers"]
                        };
                        let content_top = tab_y + tab_h + 8.0;
                        let scroll = self.options_scroll;
                        let mut cy = content_top - scroll;
                        for (idx, c) in cats.iter().enumerate() {
                            let header_y = cy;
                            if mx >= px + 16.0 && mx <= px + pw - 16.0 && my >= header_y && my <= header_y + 24.0 {
                                if self.options_onglet == 0 {
                                    self.options_cat_general[idx] = !self.options_cat_general[idx];
                                } else {
                                    self.options_cat_raccourcis[idx] = !self.options_cat_raccourcis[idx];
                                }
                                return;
                            }
                            cy += 30.0;
                            let ouvert = if self.options_onglet == 0 { self.options_cat_general[idx] } else { self.options_cat_raccourcis[idx] };
                            if ouvert && self.options_onglet == 1 && *c == "Menus" {
                                // Champ Ouvrir Inventaire.
                                {
                                    let fx = px + 200.0;
                                    let fy = cy;
                                    let fw = pw - 272.0;
                                    let fh = 24.0;
                                    if mx >= fx && mx <= fx + fw && my >= fy && my <= fy + fh {
                                        self.options_raccourci_actif = Some(15);
                                        self.options_texte_raccourci = self.options_raccourci_ouvrir_inventaire.clone();
                                        self.options_raccourci_nouveau = true;
                                        return;
                                    }
                                    // Boutons réinitialiser / supprimer.
                                    let b1x = px + pw - 68.0;
                                    let b2x = px + pw - 40.0;
                                    if mx >= b1x && mx <= b1x + 24.0 && my >= fy && my <= fy + 24.0 {
                                        self.options_raccourci_ouvrir_inventaire = self.raccourci_par_defaut(15);
                                        self.sauvegarder_raccourcis();
                                        self.options_raccourci_actif = None; self.options_texte_raccourci.clear(); self.options_raccourci_nouveau = false;
                                        return;
                                    }
                                    if mx >= b2x && mx <= b2x + 24.0 && my >= fy && my <= fy + 24.0 {
                                        self.options_raccourci_ouvrir_inventaire.clear();
                                        self.sauvegarder_raccourcis();
                                        self.options_raccourci_actif = None; self.options_texte_raccourci.clear(); self.options_raccourci_nouveau = false;
                                        return;
                                    }
                                    cy += 28.0;
                                }
                                // Champ Fiche Caractéristiques.
                                {
                                    let fx = px + 200.0;
                                    let fy = cy;
                                    let fw = pw - 272.0;
                                    let fh = 24.0;
                                    if mx >= fx && mx <= fx + fw && my >= fy && my <= fy + fh {
                                        self.options_raccourci_actif = Some(14);
                                        self.options_texte_raccourci = self.options_raccourci_fiche_carac.clone();
                                        self.options_raccourci_nouveau = true;
                                        return;
                                    }
                                    let b1x = px + pw - 68.0;
                                    let b2x = px + pw - 40.0;
                                    if mx >= b1x && mx <= b1x + 24.0 && my >= fy && my <= fy + 24.0 {
                                        self.options_raccourci_fiche_carac = self.raccourci_par_defaut(14);
                                        self.sauvegarder_raccourcis();
                                        self.options_raccourci_actif = None; self.options_texte_raccourci.clear(); self.options_raccourci_nouveau = false;
                                        return;
                                    }
                                    if mx >= b2x && mx <= b2x + 24.0 && my >= fy && my <= fy + 24.0 {
                                        self.options_raccourci_fiche_carac.clear();
                                        self.sauvegarder_raccourcis();
                                        self.options_raccourci_actif = None; self.options_texte_raccourci.clear(); self.options_raccourci_nouveau = false;
                                        return;
                                    }
                                    cy += 28.0;
                                }
                                cy += 6.0;
                            }
                            if ouvert && self.options_onglet == 1 && *c == "Combat" {
                                // Champ Fin de tour.
                                {
                                    let fx = px + 200.0;
                                    let fy = cy;
                                    let fw = pw - 272.0;
                                    let fh = 24.0;
                                    if mx >= fx && mx <= fx + fw && my >= fy && my <= fy + fh {
                                        self.options_raccourci_actif = Some(13);
                                        self.options_texte_raccourci = self.options_raccourci_fin_de_tour.clone();
                                        self.options_raccourci_nouveau = true;
                                        return;
                                    }
                                    let b1x = px + pw - 68.0;
                                    let b2x = px + pw - 40.0;
                                    if mx >= b1x && mx <= b1x + 24.0 && my >= fy && my <= fy + 24.0 {
                                        self.options_raccourci_fin_de_tour = self.raccourci_par_defaut(13);
                                        self.sauvegarder_raccourcis();
                                        self.options_raccourci_actif = None; self.options_texte_raccourci.clear(); self.options_raccourci_nouveau = false;
                                        return;
                                    }
                                    if mx >= b2x && mx <= b2x + 24.0 && my >= fy && my <= fy + 24.0 {
                                        self.options_raccourci_fin_de_tour.clear();
                                        self.sauvegarder_raccourcis();
                                        self.options_raccourci_actif = None; self.options_texte_raccourci.clear(); self.options_raccourci_nouveau = false;
                                        return;
                                    }
                                    cy += 28.0;
                                }
                                // Champ Corps à corps.
                                {
                                    let fx = px + 200.0;
                                    let fy = cy;
                                    let fw = pw - 272.0;
                                    let fh = 24.0;
                                    if mx >= fx && mx <= fx + fw && my >= fy && my <= fy + fh {
                                        self.options_raccourci_actif = Some(12);
                                        self.options_texte_raccourci = self.options_raccourci_corps_a_corps.clone();
                                        self.options_raccourci_nouveau = true;
                                        return;
                                    }
                                    let b1x = px + pw - 68.0;
                                    let b2x = px + pw - 40.0;
                                    if mx >= b1x && mx <= b1x + 24.0 && my >= fy && my <= fy + 24.0 {
                                        self.options_raccourci_corps_a_corps = self.raccourci_par_defaut(12);
                                        self.sauvegarder_raccourcis();
                                        self.options_raccourci_actif = None; self.options_texte_raccourci.clear(); self.options_raccourci_nouveau = false;
                                        return;
                                    }
                                    if mx >= b2x && mx <= b2x + 24.0 && my >= fy && my <= fy + 24.0 {
                                        self.options_raccourci_corps_a_corps.clear();
                                        self.sauvegarder_raccourcis();
                                        self.options_raccourci_actif = None; self.options_texte_raccourci.clear(); self.options_raccourci_nouveau = false;
                                        return;
                                    }
                                    cy += 28.0;
                                }
                                cy += 6.0;
                            }
                            if ouvert && self.options_onglet == 1 && *c == "Barre de raccourcis rapide" {
                                for i in 0..12usize {
                                    let fx = px + 200.0;
                                    let fy = cy;
                                    let fw = pw - 272.0;
                                    let fh = 24.0;
                                    if mx >= fx && mx <= fx + fw && my >= fy && my <= fy + fh {
                                        self.options_raccourci_actif = Some(i);
                                        self.options_texte_raccourci = self.options_raccourcis[i].clone();
                                        self.options_raccourci_nouveau = true;
                                        return;
                                    }
                                    let b1x = px + pw - 68.0;
                                    let b2x = px + pw - 40.0;
                                    if mx >= b1x && mx <= b1x + 24.0 && my >= fy && my <= fy + 24.0 {
                                        self.options_raccourcis[i] = self.raccourci_par_defaut(i);
                                        self.sauvegarder_raccourcis();
                                        self.options_raccourci_actif = None; self.options_texte_raccourci.clear(); self.options_raccourci_nouveau = false;
                                        return;
                                    }
                                    if mx >= b2x && mx <= b2x + 24.0 && my >= fy && my <= fy + 24.0 {
                                        self.options_raccourcis[i].clear();
                                        self.sauvegarder_raccourcis();
                                        self.options_raccourci_actif = None; self.options_texte_raccourci.clear(); self.options_raccourci_nouveau = false;
                                        return;
                                    }
                                    cy += 28.0;
                                }
                                // Ligne 2 : emplacements 2.1 à 2.12.
                                for i in 0..12usize {
                                    let fx = px + 200.0;
                                    let fy = cy;
                                    let fw = pw - 272.0;
                                    let fh = 24.0;
                                    if mx >= fx && mx <= fx + fw && my >= fy && my <= fy + fh {
                                        self.options_raccourci_actif = Some(16 + i);
                                        self.options_texte_raccourci = self.options_raccourcis2[i].clone();
                                        self.options_raccourci_nouveau = true;
                                        return;
                                    }
                                    let b1x = px + pw - 68.0;
                                    let b2x = px + pw - 40.0;
                                    if mx >= b1x && mx <= b1x + 24.0 && my >= fy && my <= fy + 24.0 {
                                        self.options_raccourcis2[i] = self.raccourci_par_defaut(16 + i);
                                        self.sauvegarder_raccourcis();
                                        self.options_raccourci_actif = None; self.options_texte_raccourci.clear(); self.options_raccourci_nouveau = false;
                                        return;
                                    }
                                    if mx >= b2x && mx <= b2x + 24.0 && my >= fy && my <= fy + 24.0 {
                                        self.options_raccourcis2[i].clear();
                                        self.sauvegarder_raccourcis();
                                        self.options_raccourci_actif = None; self.options_texte_raccourci.clear(); self.options_raccourci_nouveau = false;
                                        return;
                                    }
                                    cy += 28.0;
                                }
                                // Ligne 3 : emplacements 3.1 à 3.12.
                                for i in 0..12usize {
                                    let fx = px + 200.0;
                                    let fy = cy;
                                    let fw = pw - 272.0;
                                    let fh = 24.0;
                                    if mx >= fx && mx <= fx + fw && my >= fy && my <= fy + fh {
                                        self.options_raccourci_actif = Some(28 + i);
                                        self.options_texte_raccourci = self.options_raccourcis3[i].clone();
                                        self.options_raccourci_nouveau = true;
                                        return;
                                    }
                                    let b1x = px + pw - 68.0;
                                    let b2x = px + pw - 40.0;
                                    if mx >= b1x && mx <= b1x + 24.0 && my >= fy && my <= fy + 24.0 {
                                        self.options_raccourcis3[i] = self.raccourci_par_defaut(28 + i);
                                        self.sauvegarder_raccourcis();
                                        self.options_raccourci_actif = None; self.options_texte_raccourci.clear(); self.options_raccourci_nouveau = false;
                                        return;
                                    }
                                    if mx >= b2x && mx <= b2x + 24.0 && my >= fy && my <= fy + 24.0 {
                                        self.options_raccourcis3[i].clear();
                                        self.sauvegarder_raccourcis();
                                        self.options_raccourci_actif = None; self.options_texte_raccourci.clear(); self.options_raccourci_nouveau = false;
                                        return;
                                    }
                                    cy += 28.0;
                                }
                                cy += 6.0;
                            }
                        }
                    }
                    // Bouton Fermer.
                    let bw = 120.0f32;
                    let bh = 32.0f32;
                    let bx = px + (pw - bw) / 2.0;
                    let by = py + ph - bh - 16.0;
                    if mx >= bx && mx <= bx + bw && my >= by && my <= by + bh {
                        self.valider_raccourci_actif();
                        self.options_ouvert = false;
                        return;
                    }
                    // Clic à l'intérieur mais hors champ : valide le champ actif.
                    if !(mx < px || mx > px + pw || my < py || my > py + ph) {
                        self.valider_raccourci_actif();
                    }
                    // Clic en dehors ferme la fenêtre.
                    if mx < px || mx > px + pw || my < py || my > py + ph {
                        self.valider_raccourci_actif();
                        self.options_ouvert = false;
                    }
                    return;
                }
                // Boutons canaux du module Chat (cochables).
                if matches!(button, winit::event::MouseButton::Left) && self.modules.get(Module::Chat).visible {
                    let etat = self.modules.get(Module::Chat);
                    let (cx0, cy0) = etat.position;
                    let cw = etat.taille.0;
                    let nb_canaux = CANAUX_CHAT.len();
                    let btn_gap = 4.0f32;
                    let btn_h = 20.0f32;
                    let btn_w = (cw - 16.0 - btn_gap * (nb_canaux as f32 - 1.0)) / nb_canaux as f32;
                    let by = cy0 + etat.hauteur_barre() + 6.0;
                    let mut bx = cx0 + 8.0;
                    for i in 0..nb_canaux {
                        if mx >= bx && mx <= bx + btn_w && my >= by && my <= by + btn_h {
                            self.chat_canaux_actifs[i] = !self.chat_canaux_actifs[i];
                            if self.chat_canaux_actifs[i] {
                                self.chat_notif[i] = 0;
                            }
                            return;
                        }
                        bx += btn_w + btn_gap;
                    }
                    // Clic sur la barre de défilement du chat : démarre le glissement.
                    if matches!(button, winit::event::MouseButton::Left) && self.modules.get(Module::Chat).visible {
                        let track_x = self.chat_track_x;
                        let track_y = self.chat_track_y;
                        let track_h = self.chat_track_h;
                        let mx = self.mouse_pos.0; let my = self.mouse_pos.1;
                        if mx >= track_x && mx <= track_x + 6.0 && my >= track_y && my <= track_y + track_h && self.chat_max_scroll > 0.0 {
                            self.chat_auto_scroll = false;
                            self.chat_scroll_dragging = true;
                            let total_h = self.chat_msg_h + self.chat_max_scroll;
                            let thumb_h = (self.chat_msg_h / total_h * track_h).max(20.0);
                            if track_h > thumb_h {
                                let rel = (my - track_y - thumb_h / 2.0) / (track_h - thumb_h);
                                let rel = rel.clamp(0.0, 1.0);
                                self.chat_scroll = rel * self.chat_max_scroll;
                                if self.chat_scroll >= self.chat_max_scroll - 0.5 {
                                    self.chat_auto_scroll = true;
                                }
                            }
                            return;
                        }
                    }
                    // Clic dans la zone de saisie du chat : active la saisie.
                    if matches!(button, winit::event::MouseButton::Left) && self.modules.get(Module::Chat).visible {
                        let etat = self.modules.get(Module::Chat);
                        let (cx0, cy0) = etat.position;
                        let cw = etat.taille.0;
                        let ch = etat.taille.1;
                        let ix = cx0 + 8.0;
                        let iy = cy0 + ch - 36.0;
                        let iw = cw - 16.0;
                        let ih = 24.0;
                        if mx >= ix && mx <= ix + iw && my >= iy && my <= iy + ih {
                            self.chat_saisie_active = true;
                            return;
                        } else {
                            self.chat_saisie_active = false;
                        }
                    }
                }
                if let Some(m) = self.moteur.as_ref() {
                    // Boutons fixes des modules en haut à droite.
                    if matches!(button, winit::event::MouseButton::Left) {
                        let sw = m.size.width as f32;
                        if self.modules.clic_bouton_fixe(mx, my, sw) {
                            self.sauvegarder_preferences();
                            return;
                        }
                    }
                    // Clic sur un module : il passe au premier plan.
                    if matches!(button, winit::event::MouseButton::Left) {
                        self.modules.mettre_au_devant_sous(mx, my);
                    }
                    // Menu d'options : clic sur un item.
                    if matches!(button, winit::event::MouseButton::Left) {
                        let (sw, sh) = self.moteur.as_ref().map(|m| (m.size.width as f32, m.size.height as f32)).unwrap_or((1280.0, 720.0));
                        // Curseur « Taille badges » du module Vie : clic et glissement.
                        if let Some(module) = self.modules.curseur_taille_badges_sous(mx, my, sw, sh) {
                            let menu = self.modules.rect_menu_options(module, sw, sh);
                            let valeur = ModulesHud::valeur_curseur_taille_badges(mx, menu);
                            self.modules.get_mut(module).definir_taille_badges(valeur);
                            self.curseur_taille_badges_actif = true;
                            return;
                        }
                        if let Some((module, idx)) = self.modules.menu_options_ouvert().and_then(|m| {
                            self.modules.item_menu_options_sous(mx, my, sw, sh).map(|i| (m, i))
                        }) {
                            let action = self.modules.get(module).options_menu()[idx].0;
                            self.executer_action_menu(module, action);
                            self.modules.fermer_menu_options();
                            self.curseur_taille_badges_actif = false;
                            self.sauvegarder_preferences();
                            self.mettre_a_jour_titre();
                            return;
                        }
                        // Clic sur le bouton d'options (engrenage / trois points).
                        if let Some(module) = self.modules.bouton_options_sous(mx, my) {
                            if self.modules.menu_options_ouvert() == Some(module) {
                                self.modules.fermer_menu_options();
                            } else {
                                self.modules.ouvrir_menu_options(module);
                            }
                            self.curseur_taille_badges_actif = false;
                            return;
                        }
                        // Clic ailleurs : fermer le menu ouvert.
                        if self.modules.menu_options_ouvert().is_some() {
                            self.modules.fermer_menu_options();
                            self.curseur_taille_badges_actif = false;
                        }
                    }
                    // Croix de fermeture des modules (avant le glissement, car
                    // elle se trouve dans la barre de titre).
                    if matches!(button, winit::event::MouseButton::Left)
                        && self.modules.fermer_sous(mx, my).is_some()
                    {
                        self.chat_saisie_active = false;
                        self.message_panneau.clear();
                        self.mettre_a_jour_titre();
                        self.sauvegarder_preferences();
                        return;
                    }
                    // Double-clic sur une barre de titre : retour à la position d'origine.
                    if matches!(button, winit::event::MouseButton::Left) {
                        if let Some(module) = self.modules.module_de_barre(mx, my) {
                            let maintenant = Instant::now();
                            let est_double = self.dernier_clic_titre
                                .as_ref()
                                .map(|(t, m)| *m == module && maintenant.duration_since(*t) < Duration::from_millis(400))
                                .unwrap_or(false);
                            if est_double {
                                let verrouille = self.modules.get(module).verrouille;
                                if verrouille {
                                    // Module verrouillé : pas de replacement automatique.
                                    self.dernier_clic_titre = None;
                                    return;
                                } else if let Some((sw, sh)) = self.moteur.as_ref().map(|m| (m.size.width as f32, m.size.height as f32)) {
                                    self.modules.placer_par_defaut(module, sw, sh);
                                    self.dernier_clic_titre = None;
                                    self.message_panneau.clear();
                                    self.mettre_a_jour_titre();
                                    self.sauvegarder_preferences();
                                    return;
                                } else {
                                    self.dernier_clic_titre = None;
                                }
                            } else {
                                self.dernier_clic_titre = Some((maintenant, module));
                            }
                        } else {
                            self.dernier_clic_titre = None;
                        }
                    }
                    // Redimensionnement d'un module par ses bords.
                    if matches!(button, winit::event::MouseButton::Left) {
                        if let Some(module) = self.modules.commencer_redimensionnement(mx, my) {
                            self.modules.mettre_au_devant(module);
                            return;
                        }
                    }
                    // Modules du HUD : glissement par la barre de titre.
                    if matches!(button, winit::event::MouseButton::Left)
                        && self.modules.commencer_glissement(mx, my)
                    {
                        return;
                    }
                    // Bouton du module « Fin de tour » (Prêt / Fin de tour).
                    if self.mode == Mode::Combat && matches!(button, winit::event::MouseButton::Left)
                        && self.modules.get(Module::FinDeTour).visible
                    {
                        let etat = self.modules.get(Module::FinDeTour);
                        let (x0, y0) = etat.position;
                        let w = etat.taille.0;
                        let bx = x0 + 12.0;
                        let by = y0 + etat.hauteur_barre() + 12.0;
                        let bw = (w - 24.0).max(40.0);
                        let bh = 32.0;
                        if mx >= bx && mx <= bx + bw && my >= by && my <= by + bh {
                            if !self.partie.placement_termine {
                                self.partie.placement_termine = true;
                                self.partie.set_message("Prêt ! Le combat commence.".to_string());
                            } else if !self.partie.combat_termine && self.partie.etat.est_tour_joueur() {
                                if self.anim_en_cours {
                                    self.fin_tour_demandee = true;
                                } else {
                                    self.partie.terminer_tour_joueur();
                                    self.monstre_attente = 0.0;
                                }
                            }
                            self.mettre_a_jour_titre();
                            return;
                        }
                    }

                    // Micro menu : boutons, meme si un panneau est ouvert.
                    if !self.mode_editeur && matches!(button, winit::event::MouseButton::Left) {
                        let boutons = if self.modules.get(Module::MicroMenu).visible {
                            self.modules.get(Module::MicroMenu).boutons()
                        } else {
                            Vec::new()
                        };
                        for (i, bouton) in boutons.iter().enumerate() {
                            if !bouton.contient(mx, my) { continue; }
                            if let Some((_, module)) = Module::MICRO_BOUTONS.get(i) {
                                self.basculer_panneau(*module);
                                return;
                            }
                        }
                    }

                    // Boutons cliquables des panneaux.
                    if self.panneau_ouvert() {
                        if matches!(button, winit::event::MouseButton::Left) {
                            if self.modules.get(Module::FicheHeros).visible {
                                let (fx, fy) = self.modules.get(Module::FicheHeros).position;
                                let spent = [self.heros.points_repartis.force as i32, self.heros.points_repartis.agilite as i32, self.heros.points_repartis.intelligence as i32, self.heros.points_repartis.chance as i32, self.heros.points_repartis.vitalite as i32, self.heros.points_repartis.sagesse as i32];
                                let total_dispo = self.heros.points_carac as i32 + spent.iter().sum::<i32>();
                                let total_modif: i32 = self.modif_carac.iter().sum();
                                let restants = total_dispo - total_modif;
                                let hb = self.modules.get(Module::FicheHeros).hauteur_barre();
                                let lignes_y = fy + hb + 160.0;
                                for i in 0..6 {
                                    let by = lignes_y + i as f32 * 40.0;
                                    // MIN
                                    if mx >= fx + 24.0 + 150.0 && mx <= fx + 24.0 + 150.0 + 50.0 && my >= by && my <= by + 28.0 {
                                        self.modif_carac[i] = 0;
                                        if self.champ_carac == Some(i) { self.texte_champ = "0".to_string(); self.champ_nouveau = false; }
                                        self.mettre_a_jour_titre(); return;
                                    }
                                    // -1
                                    if mx >= fx + 24.0 + 210.0 && mx <= fx + 24.0 + 210.0 + 40.0 && my >= by && my <= by + 28.0 {
                                        if self.modif_carac[i] > 0 { self.modif_carac[i] -= 1; }
                                        if self.champ_carac == Some(i) { self.texte_champ = self.modif_carac[i].to_string(); self.champ_nouveau = false; }
                                        self.mettre_a_jour_titre(); return;
                                    }
                                    // Champ quantite (selection).
                                    if mx >= fx + 24.0 + 260.0 && mx <= fx + 24.0 + 260.0 + 60.0 && my >= by && my <= by + 28.0 {
                                        self.champ_carac = Some(i);
                                        self.chat_saisie_active = false;
                                        self.options_raccourci_actif = None;
                                        self.texte_champ = self.modif_carac[i].to_string();
                                        self.champ_nouveau = true;
                                        self.mettre_a_jour_titre(); return;
                                    }
                                    // +1
                                    if mx >= fx + 24.0 + 330.0 && mx <= fx + 24.0 + 330.0 + 40.0 && my >= by && my <= by + 28.0 {
                                        if restants > 0 { self.modif_carac[i] += 1; }
                                        if self.champ_carac == Some(i) { self.texte_champ = self.modif_carac[i].to_string(); self.champ_nouveau = false; }
                                        self.mettre_a_jour_titre(); return;
                                    }
                                    // MAX
                                    if mx >= fx + 24.0 + 380.0 && mx <= fx + 24.0 + 380.0 + 50.0 && my >= by && my <= by + 28.0 {
                                        self.modif_carac[i] += restants.max(0);
                                        if self.champ_carac == Some(i) { self.texte_champ = self.modif_carac[i].to_string(); self.champ_nouveau = false; }
                                        self.mettre_a_jour_titre(); return;
                                    }
                                }
                                // Valider.
                                let valider_y = lignes_y + 6.0 * 40.0 + 10.0;
                                if mx >= fx + 24.0 + 310.0 && mx <= fx + 24.0 + 310.0 + 120.0 && my >= valider_y && my <= valider_y + 32.0 {
                                    // Applique les modifications.
                                    let old_spent = [self.heros.points_repartis.force as i32, self.heros.points_repartis.agilite as i32, self.heros.points_repartis.intelligence as i32, self.heros.points_repartis.chance as i32, self.heros.points_repartis.vitalite as i32, self.heros.points_repartis.sagesse as i32];
                                    let total_dispo = self.heros.points_carac as i32 + old_spent.iter().sum::<i32>();
                                    let total_modif: i32 = self.modif_carac.iter().sum();
                                    self.heros.points_carac = (total_dispo - total_modif).max(0) as u32;
                                    let pr = &mut self.heros.points_repartis;
                                    pr.vitalite = self.modif_carac[0].max(0) as u32;
                                    pr.force = self.modif_carac[1].max(0) as u32;
                                    pr.intelligence = self.modif_carac[2].max(0) as u32;
                                    pr.chance = self.modif_carac[3].max(0) as u32;
                                    pr.agilite = self.modif_carac[4].max(0) as u32;
                                    pr.sagesse = self.modif_carac[5].max(0) as u32;
                                    let _ = self.heros.sauvegarder(CHEMIN_SAUVEGARDE);
                                    self.message_panneau = "Caractéristiques mises à jour.".to_string();
                                    let pr2 = &self.heros.points_repartis;
                                    self.modif_carac = [pr2.vitalite as i32, pr2.force as i32, pr2.intelligence as i32, pr2.chance as i32, pr2.agilite as i32, pr2.sagesse as i32];
                                    self.champ_carac = None; self.texte_champ.clear(); self.champ_nouveau = false;
                                    self.mettre_a_jour_titre(); return;
                                }
                                // Reinitialiser : remet toutes les modifications en attente a 0.
                                if mx >= fx + 24.0 + 272.0 && mx <= fx + 24.0 + 272.0 + 32.0 && my >= valider_y && my <= valider_y + 32.0 {
                                    self.modif_carac = [0; 6];
                                    self.champ_carac = None; self.texte_champ.clear(); self.champ_nouveau = false;
                                    self.message_panneau = "Modifications annulées.".to_string();
                                    self.mettre_a_jour_titre(); return;
                                }
                            } else if self.modules.get(Module::Inventaire).visible {
                                let (px, py) = self.modules.get(Module::Inventaire).position;
                                // Clic sur un slot d'equipement = retirer.
                                let slot_size = 45.0;
                                for (empl, sx, sy) in App::positions_slots_equipement(px, py) {
                                    if mx >= sx && mx <= sx + slot_size && my >= sy && my <= sy + slot_size {
                                        if self.heros.equipement.lire(empl).is_some() {
                                            self.message_panneau = match self.heros.retirer(empl) {
                                                Ok(m) => { let _ = self.heros.sauvegarder(CHEMIN_SAUVEGARDE); m }
                                                Err(err) => err,
                                            };
                                            self.mettre_a_jour_titre(); return;
                                        }
                                    }
                                }
                                // Clic sur une case du sac = equiper.
                                let grid_x = px + 360.0;
                                let grid_y = py + 70.0;
                                                                 let cell = 45.0;
                                 let gap = 4.0;
                                let cols = 5usize;
                                for i in 0..self.heros.inventaire.len() {
                                    let col = i % cols;
                                    let row = i / cols;
                                    let cx = grid_x + col as f32 * (cell + gap);
                                    let cy = grid_y + row as f32 * (cell + gap);
                                    if mx >= cx && mx <= cx + cell && my >= cy && my <= cy + cell {
                                        self.message_panneau = match self.heros.equiper(i) {
                                            Ok(m) => { let _ = self.heros.sauvegarder(CHEMIN_SAUVEGARDE); m }
                                            Err(e) => e,
                                        };
                                        self.mettre_a_jour_titre(); return;
                                    }
                                }
                            }
                        }
                    }
                    // Clic sur un onglet du panneau Sorts.
                    {
                        let mx = self.mouse_pos.0; let my = self.mouse_pos.1;
                        let etat_panneau = self.modules.get(Module::Sorts);
                        if etat_panneau.visible {
                            let (x0, y0) = etat_panneau.position;
                            let y = y0 + etat_panneau.hauteur_barre() + 12.0;
                            let tab_y = y + 4.0;
                            let tab_h = 28.0_f32;
                            let tab_w = (etat_panneau.taille.0 - 48.0 - 4.0) / 2.0;
                            for k in 0..2usize {
                                let tx = x0 + 24.0 + k as f32 * (tab_w + 4.0);
                                if mx >= tx && mx <= tx + tab_w && my >= tab_y && my <= tab_y + tab_h {
                                    self.sorts_onglet = k;
                                    self.sort_survole_panneau = None;
                                    self.mettre_a_jour_titre();
                                    return;
                                }
                            }
                        }
                    }
                    // Glisser-déposer : démarrer un drag si clic sur un sort du panneau Sorts ou de la barre.
                    {
                        let mx = self.mouse_pos.0; let my = self.mouse_pos.1;
                        // Panneau Sorts.
                        let etat_panneau = self.modules.get(Module::Sorts);
                        if etat_panneau.visible {
                            let (x0, y0) = etat_panneau.position;
                            let entry_w = 120.0_f32; let entry_h = 34.0_f32; let gap = 4.0_f32; let cols = 3usize;
                            let liste = self.sorts_panneau_actifs();
                            for (i, s) in liste.iter().enumerate() {
                                let col = i % cols;
                                let row = i / cols;
                                let cx = x0 + 24.0 + col as f32 * (entry_w + gap);
                                let cy = y0 + etat_panneau.hauteur_barre() + 12.0 + 40.0 + row as f32 * (entry_h + gap);
                                if mx >= cx && mx <= cx + entry_w && my >= cy && my <= cy + entry_h {
                                    self.drag_sort = Some(DragSort { source: DragSource::Panneau, nom: s.clone(), mx, my, grab_x: mx - cx, grab_y: my - cy });
                                    self.sort_dragging = false;
                                    self.drag_start = (mx, my);
                                    return;
                                }
                            }
                        }
                        // Barre de sorts.
                        let etat_barre = self.modules.get(Module::BarreSortsObjets);
                        if etat_barre.visible {
                            let (x0, y0) = etat_barre.position;
                            let cell = 30.0_f32; let gap = 4.0_f32;
                            for row in 0..3usize {
                                for i in 0..12usize {
                                    let arr = match row { 0 => &self.barre_sorts, 1 => &self.barre_sorts2, _ => &self.barre_sorts3 };
                                    if arr[i].is_none() { continue; }
                                    let cx = x0 + 8.0 + i as f32 * (cell + gap);
                                    let cy = y0 + etat_barre.hauteur_barre() + 6.0 + row as f32 * (cell + gap);
                                    if mx >= cx && mx <= cx + cell && my >= cy && my <= cy + cell {
                                        let nom = arr[i].clone().unwrap();
                                        let idx = row * 12 + i;
                                        self.drag_sort = Some(DragSort { source: DragSource::Barre(idx), nom, mx, my, grab_x: mx - cx, grab_y: my - cy });
                                        self.sort_dragging = false;
                                        self.drag_start = (mx, my);
                                        return;
                                    }
                                }
                            }
                        }
                    }
                    // Clic sur une case de la barre de sorts : sélectionne/déselectionne le sort.
                    if matches!(button, winit::event::MouseButton::Left) && self.mode == Mode::Combat && !self.partie.combat_termine && self.partie.placement_termine {
                        let etat_barre = self.modules.get(Module::BarreSortsObjets);
                        if etat_barre.visible {
                            let (x0, y0) = etat_barre.position;
                            let cell = 30.0_f32;
                            let gap = 4.0_f32;
                            for row in 0..3usize {
                                for i in 0..12usize {
                                    let arr = match row { 0 => &self.barre_sorts, 1 => &self.barre_sorts2, _ => &self.barre_sorts3 };
                                    let s = match &arr[i] { Some(n) => n.clone(), None => continue };
                                    let cx = x0 + 8.0 + i as f32 * (cell + gap);
                                    let cy = y0 + etat_barre.hauteur_barre() + 6.0 + row as f32 * (cell + gap);
                                    if mx >= cx && mx <= cx + cell && my >= cy && my <= cy + cell {
                                    // Sort non lançable : grisé et non sélectionnable.
                                    let lancable = self
                                        .partie
                                        .sorts
                                        .iter()
                                        .find(|x| x.nom == s)
                                        .map(|so| self.partie.sort_lancable(so))
                                        .unwrap_or(false);
                                    if !lancable {
                                        self.mettre_a_jour_titre();
                                        return;
                                    }
                                    if let Some(sort) = self.partie.sorts.iter().find(|x| x.nom == s) {
                                        self.partie.sort = sort.clone();
                                        self.partie.carac_lanceur = self.heros.stats().caracteristiques.get(self.partie.sort.caracteristique);
                                    }
                                    self.sort_selectionne = true;
                                    self.mettre_a_jour_titre();
                                    return;
                                }
                            } // for i
                        } // for row
                    } // etat_barre.visible
                } // matches button
                    // Un module du HUD bloque le deplacement du heros.
                    if self.modules.sous(mx, my).is_some() {
                        return;
                    }
                    if let Some(pos_brut) = Self::case_sous_souris(m, mx, my) {
                        let pos = Position::nouveau(pos_brut.x, self.carte.hauteur as i32 - 1 - pos_brut.y);
                        if self.carte.est_dans(&pos) {
                            if self.mode_editeur {
                                // handled by keyboard; ignore mouse
                            } else if self.mode == Mode::Exploration {
                                if matches!(button, winit::event::MouseButton::Left) {
                                    if !self.carte.est_dans(&pos) {
                                        self.message_jeu = "Hors de la carte.".to_string();
                                    } else {
                                        // Si un déplacement est en cours, on mémorise la nouvelle cible :
                                        // le changement de chemin attend l'arrivée à la prochaine case
                                        // pour éviter un retour visuel à la case précédente.
                                        if self.anim_en_cours {
                                            self.cible_en_attente = Some(pos);
                                        } else {
                                            let chemin = pathfinding_a_star(&self.carte, &self.pos_joueur, &pos, &Contexte::Exploration).unwrap_or_default();
                                            if chemin.is_empty() {
                                                self.message_jeu = "Case inaccessible (mur/eau).".to_string();
                                            } else if chemin.len() >= 2 {
                                                self.chemin_anim = chemin;
                                                self.etape_anim = 0;
                                                self.progression_anim = 0.0;
                                                self.anim_en_cours = true;
                                                self.message_jeu = format!("Déplacement vers ({}, {}).", pos.x, pos.y);
                                            }
                                        }
                                    }
                                }
                            } else if self.mode == Mode::Combat && !self.partie.combat_termine && !self.partie.placement_termine {
                                // Phase de placement : repositionnement du héros sans coût.
                                if matches!(button, winit::event::MouseButton::Left) {
                                    if self.partie.placer_heros(&self.carte, &pos) {
                                        self.hero_visuel = (self.partie.pos_heros.x as f32, self.partie.pos_heros.y as f32);
                                        self.partie.set_message("Position de départ mise à jour.".to_string());
                                    } else {
                                        self.partie.set_message("Case de placement invalide.".to_string());
                                    }
                                }
                            } else if self.mode == Mode::Combat && !self.partie.combat_termine && self.partie.placement_termine {
                                if !self.partie.etat.est_tour_joueur() {
                                    self.partie.set_message("Attends ton tour !".to_string());
                                } else if matches!(button, winit::event::MouseButton::Left) {
                                    // Mode lancement de sort : clic sur une case valide lance le sort.
                                    if self.sort_selectionne {
                                        let valides = self.partie.cases_de_sort(&self.carte);
                                        if valides.contains(&pos) {
                                            if self.anim_en_cours {
                                                self.anim_en_cours = false;
                                                self.progression_anim = 0.0;
                                                self.chemin_anim.clear();
                                                self.hero_visuel = (self.partie.pos_heros.x as f32, self.partie.pos_heros.y as f32);
                                            }
                                            self.partie.lancer_sort(&self.carte, &pos);
                                            // On garde la sélection pour permettre le spam du sort.
                                        } else {
                                            // Clic sur une case non valide : déselectionne le sort.
                                            self.sort_selectionne = false;
                                        }
                                        self.mettre_a_jour_titre();
                                    } else if !self.carte.est_dans(&pos) {
                                        self.partie.set_message("Clic hors de la carte !".to_string());
                                    } else {
                                        // Si un déplacement est en cours, on mémorise la nouvelle cible :
                                        // le changement de chemin attend l'arrivée à la prochaine case.
                                        if self.anim_en_cours {
                                            if self.partie.cases_de_deplacement(&self.carte).contains(&pos) {
                                                self.cible_en_attente = Some(pos);
                                            } else {
                                                self.partie.set_message("Case inaccessible.".to_string());
                                            }
                                        } else {
                                            let chemin = self.partie.demander_deplacement(&self.carte, &pos);
                                            let path = self.partie.chemin.clone();
                                            if path.len() >= 2 {
                                                self.chemin_anim = path;
                                                self.etape_anim = 0;
                                                self.progression_anim = 0.0;
                                                self.anim_en_cours = true;
                                                self.partie.set_message(format!("Déplacement vers ({}, {}).", pos.x, pos.y));
                                            } else if !chemin && pos != self.partie.pos_heros {
                                                self.partie.set_message("Case inaccessible.".to_string());
                                            }
                                        }
                                    }
                                }
                            } else if self.mode == Mode::Multijoueur {
                                if let Some(c) = self.client.as_mut() {
                                    if c.est_mon_tour() {
                                        match button {
                                            winit::event::MouseButton::Left => { let _ = c.envoyer(Action::Deplacer { x: pos.x, y: pos.y }); }
                                            winit::event::MouseButton::Right => { let _ = c.envoyer(Action::Sort { x: pos.x, y: pos.y }); }
                                            _ => {}
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            WindowEvent::RedrawRequested => {
                let now = Instant::now();
                let dt = self.dernier_instant.map(|t| (now-t).as_secs_f32()).unwrap_or(0.016).clamp(0.0,0.1);
                self.dernier_instant = Some(now);
                self.update(dt);

                // Multijoueur : mise à jour réseau chaque frame.
                if self.mode == Mode::Multijoueur {
                    let mut perte: Option<String> = None;
                    if let Some(c) = self.client.as_mut() {
                        c.mettre_a_jour();
                        // Intègre les messages de chat reçus du serveur.
                        let recus = std::mem::take(&mut c.chat_recus);
                        for (canal_nom, expediteur, texte, _seq) in recus {
                            if let Some(canal) = CanalChat::depuis_nom(&canal_nom) {
                                let i = CANAUX_CHAT.iter().position(|x| *x == canal).unwrap_or(0);
                                self.chat_seq_counter += 1;
                                self.chat_messages.push(MessageChat {
                                    canal,
                                    expediteur,
                                    texte,
                                    seq: self.chat_seq_counter,
                                });
                                if !self.chat_canaux_actifs[i] {
                                    self.chat_notif[i] += 1;
                                }
                            }
                        }
                        if !c.connecte {
                            perte = Some(c.refus.clone().unwrap_or_else(|| "Connexion perdue.".to_string()));
                        }
                    }
                    if let Some(raison) = perte {
                        self.client = None; self.mode = Mode::Exploration; self.message_jeu = format!("Connexion fermée : {}", raison);
                    }
                }

                // Auto retour combat
                if self.mode == Mode::Combat && self.partie.combat_termine && self.combat_retourne {
                    if self.partie.pv_monstre <= 0 {
                        self.pos_joueur = self.partie.pos_heros; self.monstre_pos = None; self.mode = Mode::Exploration;
                        let monstre = monstre_par_defaut();
                        let butin = self.heros.recevoir_butin(&monstre.butin, &self.objets);
                        let niveaux = self.heros.gagner_experience(monstre.experience);
                        let _ = self.heros.sauvegarder(CHEMIN_SAUVEGARDE);
                        let tb = if butin.is_empty() { String::new() } else { format!(", butin : {}", butin.join(", ")) };
                        let tn = if niveaux == 0 { String::new() } else { format!(" | Niveau {} ! +{} points", self.heros.niveau, niveaux * POINTS_PAR_NIVEAU) };
                        self.message_jeu = format!("Monstre vaincu ! +{} XP{}{}. C = fiche | I = inventaire", monstre.experience, tb, tn);
                    } else {
                        self.retour_spawn_apres_mort();
                    }
                    self.combat_retourne = false;
                }

                // Queue UI
                let apercu_drag = self.modules.apercu_glissement();
                let sorts_panneau_lignes = {
                    let n_classe = self.heros.sorts.iter().filter(|n| !mon_jeu_dragon::donnees::est_sort_commun(n)).count();
                    let n_communs = self.heros.sorts.iter().filter(|n| mon_jeu_dragon::donnees::est_sort_commun(n)).count();
                    ((n_classe.max(n_communs) + 2) / 3).max(1)
                };
                let sorts_panneau_actifs_liste: Vec<String> = if self.sorts_onglet == 0 {
                    self.heros.sorts.iter().filter(|n| !mon_jeu_dragon::donnees::est_sort_commun(n)).cloned().collect()
                } else {
                    self.heros.sorts.iter().filter(|n| mon_jeu_dragon::donnees::est_sort_commun(n)).cloned().collect()
                };
                let curseur_visible = (self.temps_ui * 2.0).floor() as i32 % 2 == 0;
                if let Some(m) = self.moteur.as_mut() {
                    // HUD exploration
                    if !self.mode_editeur && self.mode == Mode::Exploration {
                        m.ui_text(20.0, 40.0, "E = éditeur", 16.0, [0.83,0.83,0.83,1.0]);
                    }
                    if self.mode_editeur {
                        m.ui_text(20.0, 40.0, "MODE ÉDITEUR", 28.0, [1.0,0.84,0.0,1.0]);
                        m.ui_text(20.0, 70.0, "1=Herbe 2=Mur 3=Eau 4=Menhir", 20.0, [1.0,1.0,1.0,1.0]);
                        m.ui_text(20.0, 100.0, "Ctrl+S = sauvegarder | Ctrl+L = charger | E = jeu", 18.0, [0.83,0.83,0.83,1.0]);
                        m.ui_text(20.0, 130.0, &self.message_jeu, 18.0, [0.83,0.83,0.83,1.0]);
                    }
                    if self.mode == Mode::Multijoueur {
                        m.ui_text(20.0, 40.0, "MULTIJOUEUR", 24.0, [1.0,0.65,0.0,1.0]);
                        if let Some(c) = self.client.as_ref() {
                            if let Some(etat) = c.etat.as_ref() {
                                m.ui_text(20.0, 66.0, &etat.message, 18.0, [0.83,0.83,0.83,1.0]);
                            }
                        }
                    }
                    // Modules de combat : visibles uniquement pendant un combat.
                    for module_combat in [Module::OrdreCombattants, Module::FinDeTour] {
                        if self.mode == Mode::Combat {
                            let m = self.modules.get_mut(module_combat);
                            if !m.actif {
                                m.actif = true;
                                m.visible = true;
                                // On ne réinitialise la position que si l'utilisateur
                                // n'a pas déplacé le module à la main, comme pour les
                                // autres modules.
                                if !m.deplace {
                                    m.positionnee = false;
                                }
                            }
                        } else {
                            let m = self.modules.get_mut(module_combat);
                            if !m.deplace {
                                m.positionnee = false;
                            }
                            m.actif = false;
                            m.visible = false;
                        }
                    }
                    // Modules du HUD.
                    let micro_visible = self.modules.get(Module::MicroMenu).actif
                        && !self.mode_editeur;
                    self.modules.afficher(Module::MicroMenu, micro_visible);
                    // Repositionne le micro menu s'il n'a jamais été placé ou s'il est hors écran.
                    if micro_visible {
                        let mm = self.modules.get(Module::MicroMenu);
                        let (sw, sh) = (m.size.width as f32, m.size.height as f32);
                        let hors_ecran = mm.position.0 < 0.0 || mm.position.1 < 0.0
                            || mm.position.0 + mm.taille.0 > sw || mm.position.1 + mm.taille.1 > sh;
                        if !mm.positionnee || hors_ecran {
                            self.modules.get_mut(Module::MicroMenu).positionnee = false;
                            self.modules.get_mut(Module::MicroMenu).placer_a_droite(sw, sh);
                        }
                    }
                    if self.modules.get(Module::VieCaracteristiques).visible
                        && !self.modules.get(Module::VieCaracteristiques).positionnee
                    {
                        let (sw, sh) = (m.size.width as f32, m.size.height as f32);
                        self.modules.get_mut(Module::VieCaracteristiques).placer_en_bas_centre(sw, sh);
                    }
                    if self.modules.get(Module::BarreSortsObjets).visible
                        && !self.modules.get(Module::BarreSortsObjets).positionnee
                    {
                        let (sw, sh) = (m.size.width as f32, m.size.height as f32);
                        let (vie_pos, vie_taille) = {
                            let v = self.modules.get(Module::VieCaracteristiques);
                            (v.position, v.taille)
                        };
                        self.modules.get_mut(Module::BarreSortsObjets).placer_a_gauche_de(vie_pos, vie_taille, sw, sh);
                    }
                    if self.modules.get(Module::MiniCarte).visible
                        && !self.modules.get(Module::MiniCarte).positionnee
                    {
                        let (sw, sh) = (m.size.width as f32, m.size.height as f32);
                        self.modules.get_mut(Module::MiniCarte).placer_en_bas_droite(sw, sh);
                    }
                    if self.modules.get(Module::Chat).visible
                        && !self.modules.get(Module::Chat).positionnee
                    {
                        let (sw, sh) = (m.size.width as f32, m.size.height as f32);
                        self.modules.get_mut(Module::Chat).placer_en_bas_gauche(sw, sh);
                    }
                    if self.modules.get(Module::Emotes).visible
                        && !self.modules.get(Module::Emotes).deplace
                        && !self.modules.get(Module::Emotes).positionnee
                    {
                        let (sw, sh) = (m.size.width as f32, m.size.height as f32);
                        let (chat_pos, chat_taille) = {
                            let c = self.modules.get(Module::Chat);
                            (c.position, c.taille)
                        };
                        self.modules.get_mut(Module::Emotes).placer_a_droite_de(chat_pos, chat_taille, sw, sh);
                    }
                    if self.modules.get(Module::SuiviQuetes).visible
                        && !self.modules.get(Module::SuiviQuetes).positionnee
                    {
                        let (sw, sh) = (m.size.width as f32, m.size.height as f32);
                        self.modules.get_mut(Module::SuiviQuetes).placer_a_gauche_200(sw, sh);
                    }
                    if self.modules.get(Module::Alterations).visible
                        && !self.modules.get(Module::Alterations).positionnee
                    {
                        let (sw, sh) = (m.size.width as f32, m.size.height as f32);
                        self.modules.get_mut(Module::Alterations).placer_en_haut_centre(sw, sh);
                    }
                    if self.modules.get(Module::OrdreCombattants).visible
                        && !self.modules.get(Module::OrdreCombattants).deplace
                        && !self.modules.get(Module::OrdreCombattants).positionnee
                    {
                        let (sw, sh) = (m.size.width as f32, m.size.height as f32);
                        self.modules.get_mut(Module::OrdreCombattants).placer_en_haut_centre(sw, sh);
                    }
                    if self.modules.get(Module::FinDeTour).visible
                        && !self.modules.get(Module::FinDeTour).deplace
                        && !self.modules.get(Module::FinDeTour).positionnee
                    {
                        let (sw, sh) = (m.size.width as f32, m.size.height as f32);
                        self.modules.get_mut(Module::FinDeTour).placer_en_haut_centre(sw, sh);
                    }
                    if let Some((x, y, w, h)) = apercu_drag {
                        m.ui_rect(x, y, w, h, [0.0, 0.0, 0.0, 0.35]);
                    }
                    for etat in self.modules.visibles_mut() {
                        if self.mode_editeur && etat.module.est_panneau() { continue; }
                        etat.dessiner_cadre(m, self.mouse_pos);
                        m.ui_mesure_debut();
                        match etat.module {
                            Module::MicroMenu => {
                                let (mx, my) = self.mouse_pos;
                                let mut survole: Option<usize> = None;
                                for (i, bouton) in etat.boutons().iter().enumerate() {
                                    let sur = bouton.contient(mx, my);
                                    bouton.dessiner_survol(m, sur);
                                    if sur { survole = Some(i); }
                                }
                                if let Some(i) = survole {
                                    if let Some((_, module)) = Module::MICRO_BOUTONS.get(i) {
                                        Self::dessiner_infobulle_survol(m, mx, my, module.description_bouton());
                                    }
                                }
                            }
                            Module::FicheHeros => {
                                App::dessiner_panneau_fiche(m, etat, &self.heros, &self.modif_carac, self.champ_carac, &self.texte_champ, &self.message_panneau, self.mouse_pos, curseur_visible);
                                // Taille fixe : la jauge d'expérience dépend de la largeur du panneau,
                                // une mesure automatique ferait grandir le panneau à chaque image.
                                etat.enregistrer_min_contenu(478.0, 454.0);
                            }
                            Module::VieCaracteristiques => {
                                let stats = self.heros.stats();
                                // Pendant le tour du joueur, l'état actif (`etat`) porte les
                                // PA/PM à jour ; sinon on lit la sauvegarde `etat_joueur`.
                                // Cela garantit que le module Vie se rafraîchit après chaque
                                // déplacement, lancement de sort, dégât reçu ou débuff.
                                let e = if self.partie.etat.est_tour_joueur() {
                                    &self.partie.etat
                                } else {
                                    &self.partie.etat_joueur
                                };
                                let (pv, pv_max, pa, pm, po) = if self.mode == Mode::Combat {
                                    (self.partie.pv_heros, self.partie.pv_heros_max, e.pa_restants, e.pm_restants, stats.po + self.partie.po_bonus)
                                } else {
                                    (stats.pv_max, stats.pv_max, stats.pa, stats.pm, stats.po)
                                };
                                App::dessiner_module_vie(m, etat, pv, pv_max, pa, pm, po, stats.pi, self.mouse_pos);
                                let e = etat.taille_badges / 100.0;
                                etat.enregistrer_min_contenu((99.0 * e + 4.0).max(10.0), (84.0 * e + 4.0).max(10.0));
                            }
                            Module::JaugesExperiences => {
                                let (x0, y0) = etat.position;
                                let req = Heros::experience_requise(self.heros.niveau).max(1);
                                let ratio = (self.heros.experience as f32 / req as f32).clamp(0.0, 1.0);
                                let texte_niv = format!("NIV. {}", self.heros.niveau);
                                let niv_w = m.ui_text_largeur(&texte_niv, 12.0);
                                let x = x0 + 6.0;
                                let y = y0 + etat.hauteur_barre() + 6.0;
                                let bar_w = (etat.taille.0 - 6.0 - 6.0 - niv_w - 6.0).max(40.0);
                                let bar_h = 12.0;
                                m.ui_rect(x, y, bar_w, bar_h, [0.15, 0.15, 0.2, 0.95]);
                                m.ui_rect(x, y, bar_w * ratio, bar_h, [0.7059, 0.3373, 0.9216, 0.95]);
                                let texte_exp = format!("{} / {}", self.heros.experience, req);
                                let decalage = m.ui_decalage_vertical(11.0, bar_h);
                                m.ui_text_centre(x + bar_w / 2.0, y + decalage, &texte_exp, 11.0, [1.0, 1.0, 1.0, 0.95]);
                                m.ui_text(x + bar_w + 6.0, y + m.ui_decalage_vertical(12.0, bar_h), &texte_niv, 12.0, [1.0, 1.0, 1.0, 1.0]);
                                // Infobulle au survol de la barre d'expérience.
                                let (mx, my) = self.mouse_pos;
                                if mx >= x && mx <= x + bar_w && my >= y && my <= y + bar_h {
                                    Self::dessiner_infobulle_survol(m, mx, my, &format!("Expérience : {} / {}", self.heros.experience, req));
                                }
                                etat.enregistrer_min_contenu(6.0 + 40.0 + 6.0 + niv_w + 6.0, 24.0);
                            }
                            Module::Sorts => {
                                App::dessiner_panneau_sorts(m, etat, &self.heros, self.sorts_onglet, &self.message_panneau, self.mouse_pos);
                                let lignes = sorts_panneau_lignes;
                                etat.enregistrer_min_contenu(416.0, 60.0 + lignes as f32 * 38.0);
                                // Infobulle au survol dans le panneau Sorts.
                                if let Some(idx) = self.sort_survole_panneau.filter(|_| self.drag_sort.is_none()) {
                                    let liste = &sorts_panneau_actifs_liste;
                                    if idx < liste.len() {
                                        let nom = liste[idx].clone();
                                        if let Some(so) = Self::sort_par_nom(&self.partie.sorts, &nom) {
                                            let (x0, y0) = etat.position;
                                            let entry_w = 120.0_f32; let entry_h = 34.0_f32; let gap = 4.0_f32; let cols = 3usize;
                                            let col = idx % cols; let row = idx / cols;
                                            let cx = x0 + 24.0 + col as f32 * (entry_w + gap);
                                            let cy = y0 + etat.hauteur_barre() + 12.0 + 40.0 + row as f32 * (entry_h + gap);
                                            Self::dessiner_infobulle_sort(m, cx, cy, 30.0_f32, &so.infobulle());
                                        }
                                    }
                                }
                            }
                            Module::Inventaire => {
                                App::dessiner_panneau_inventaire(m, etat, &self.heros, &self.message_panneau, self.mouse_pos);
                                etat.enregistrer_min_contenu(625.0, 675.0);
                                // Infobulle au survol d'un objet du sac ou équipé.
                                if self.drag_sort.is_none() {
                                    let (x0, y0) = etat.position;
                                    let cell = 45.0_f32; let gap = 4.0_f32; let cols = 5usize;
                                    if let Some(idx) = self.objet_survole {
                                        if let Some(objet) = self.heros.inventaire.get(idx) {
                                            let cx = x0 + 360.0 + (idx % cols) as f32 * (cell + gap);
                                            let cy = y0 + 70.0 + (idx / cols) as f32 * (cell + gap);
                                            Self::dessiner_infobulle_objet(m, cx, cy, cell, &objet.infobulle());
                                        }
                                    }
                                    if let Some(empl) = self.equipement_survole {
                                        if let Some(objet) = self.heros.equipement.lire(empl) {
                                            if let Some((_, sx, sy)) = App::positions_slots_equipement(x0, y0).into_iter().find(|(e, _, _)| *e == empl) {
                                                Self::dessiner_infobulle_objet(m, sx, sy, 45.0_f32, &objet.infobulle());
                                            }
                                        }
                                    }
                                }
                            }
                            Module::SuiviQuetes => {
                                let (x0, y0) = etat.position;
                                m.ui_text(x0 + 12.0, y0 + etat.hauteur_barre() + 12.0, "Aucune quête suivie.", 14.0, [0.83, 0.83, 0.83, 1.0]);
                                m.ui_text(x0 + 12.0, y0 + 62.0, "Ouvre le panneau Quêtes pour en choisir une.", 11.0, [0.6, 0.6, 0.6, 1.0]);
                            }
                            Module::MiniCarte => {
                                let (x0, y0) = etat.position;
                                m.ui_text(x0 + 8.0, y0 + etat.taille.1 - 18.0, &format!("Joueur : ({}, {})", self.pos_joueur.x, self.pos_joueur.y), 10.0, [1.0, 1.0, 1.0, 1.0]);
                                etat.enregistrer_min_contenu(10.0, 10.0);
                            }
                            Module::Emotes => {
                                let (x0, y0) = etat.position;
                                let (mx, my) = self.mouse_pos;
                                let emotes = ["Salut", "Bravo", "Rire", "Triste", "Colère", "Merci"];
                                // Boutons d'emote de 20 x 20 px, libellé centré en dessous.
                                let cell = 20.0; let col_pitch = 26.0; let row_pitch = 26.0;
                                let mut emote_survole: Option<&str> = None;
                                for (i, e) in emotes.iter().enumerate() {
                                    let col = i % 3; let row = i / 3;
                                    let cx = x0 + 6.0 + col as f32 * col_pitch;
                                    let cy = y0 + etat.hauteur_barre() + 6.0 + row as f32 * row_pitch;
                                    let survole = mx >= cx && mx <= cx + cell && my >= cy && my <= cy + cell;
                                    let fond = if survole { [0.26, 0.3, 0.52, 0.98] } else { [0.15, 0.15, 0.3, 0.9] };
                                    m.ui_rect(cx, cy, cell, cell, fond);
                                    if survole {
                                        emote_survole = Some(e);
                                    }
                                }
                                if let Some(e) = emote_survole {
                                    Self::dessiner_infobulle_survol(m, mx, my, e);
                                }
                            }
                            Module::Chat => {
                                let (x0, y0) = etat.position;
                                let w = etat.taille.0;
                                let h = etat.taille.1;
                                // Boutons cochables des canaux (en haut du module).
                                let nb_canaux = CANAUX_CHAT.len();
                                let btn_gap = 4.0f32;
                                let btn_h = 20.0f32;
                                let btn_w = (w - 12.0 - btn_gap * (nb_canaux as f32 - 1.0)) / nb_canaux as f32;
                                let by = y0 + etat.hauteur_barre() + 6.0;
                                // Zone des messages.
                                let msg_top = by + btn_h + 6.0;
                                let msg_h = h - (msg_top - y0) - 36.0;
                                m.ui_rect(x0 + 6.0, msg_top, w - 12.0, msg_h.max(20.0), [0.08, 0.08, 0.14, 0.9]);
                                // Filtre les messages des canaux actifs, dans l'ordre chronologique.
                                let mut visibles: Vec<&MessageChat> = self
                                    .chat_messages
                                    .iter()
                                    .filter(|msg| {
                                        CANAUX_CHAT
                                            .iter()
                                            .enumerate()
                                            .any(|(i, c)| *c == msg.canal && self.chat_canaux_actifs[i])
                                    })
                                    .collect();
                                visibles.sort_by_key(|m| m.seq);
                                // Tri par seq (ordre chronologique) déjà garanti par l'insertion.
                                let line_h = 14.0f32;
                                let text_size = 11.0f32;
                                // Largeur utile : marge gauche + place pour la barre de défilement.
                                let max_w = (w - 24.0).max(10.0);
                                // Calcule les lignes visuelles de chaque message, en
                                // tenant compte des sauts de ligne explicites et en
                                // adaptant le texte à la largeur de la fenêtre.
                                let mut msgs_lines: Vec<([f32; 4], Vec<String>)> = Vec::new();
                                for msg in &visibles {
                                    let col = msg.canal.couleur();
                                    let aff = if msg.expediteur.is_empty() {
                                        msg.texte.clone()
                                    } else {
                                        format!("{} : {}", msg.expediteur, msg.texte)
                                    };
                                    let mut lines: Vec<String> = Vec::new();
                                    for para in aff.split('\n') {
                                        if para.is_empty() {
                                            lines.push(String::new());
                                            continue;
                                        }
                                        let mut current = String::new();
                                        for word in para.split_whitespace() {
                                            let candidate = if current.is_empty() {
                                                word.to_string()
                                            } else {
                                                format!("{} {}", current, word)
                                            };
                                            if m.ui_text_largeur(&candidate, text_size) <= max_w {
                                                current = candidate;
                                            } else {
                                                if !current.is_empty() {
                                                    lines.push(current.clone());
                                                }
                                                if m.ui_text_largeur(word, text_size) > max_w {
                                                    let mut chunk = String::new();
                                                    for ch in word.chars() {
                                                        let cand = format!("{}{}", chunk, ch);
                                                        if !chunk.is_empty()
                                                            && m.ui_text_largeur(&cand, text_size) > max_w
                                                        {
                                                            lines.push(chunk.clone());
                                                            chunk.clear();
                                                            chunk.push(ch);
                                                        } else {
                                                            chunk = cand;
                                                        }
                                                    }
                                                    current = chunk;
                                                } else {
                                                    current = word.to_string();
                                                }
                                            }
                                        }
                                        if !current.is_empty() {
                                            lines.push(current);
                                        }
                                    }
                                    if lines.is_empty() {
                                        lines.push(String::new());
                                    }
                                    msgs_lines.push((col, lines));
                                }
                                // Aplatit toutes les lignes visuelles (couleur par message).
                                let mut all_lines: Vec<([f32; 4], String)> = Vec::new();
                                for (col, lines) in &msgs_lines {
                                    for line in lines {
                                        all_lines.push((*col, line.clone()));
                                    }
                                }
                                let total_h = all_lines.len() as f32 * line_h;
                                let visible_h = msg_h.max(20.0);
                                // Auto-défilement vers le bas si activé.
                                if self.chat_auto_scroll {
                                    self.chat_scroll = (total_h - visible_h).max(0.0);
                                }
                                let max_scroll = (total_h - visible_h).max(0.0);
                                // Ancrage en bas : si le contenu est plus court que la zone,
                                // les lignes commencent par le bas et montent.
                                let bottom_anchor = (visible_h - total_h).max(0.0);
                                if self.chat_scroll < 0.0 { self.chat_scroll = 0.0; }
                                if self.chat_scroll > max_scroll { self.chat_scroll = max_scroll; }
                                // Métriques pour la molette et la barre.
                                self.chat_msg_top = msg_top;
                                self.chat_msg_h = visible_h;
                                self.chat_max_scroll = max_scroll;
                                let track_x = x0 + w - 14.0;
                                let track_y = msg_top;
                                let track_h = visible_h;
                                self.chat_track_x = track_x;
                                self.chat_track_y = track_y;
                                self.chat_track_h = track_h;
                                // Dessin des lignes visibles selon le défilement.
                                // Le texte est découpé (scissor) à la zone grise des messages :
                                // il ne déborde jamais et disparaît progressivement en défilant.
                                let top = self.chat_scroll;
                                let bottom = top + visible_h;
                                let mut i = (top / line_h).floor() as usize;
                                let mut ly = msg_top + bottom_anchor + (i as f32 * line_h - top);
                                m.ui_clip(x0 + 6.0, msg_top, w - 12.0, visible_h);
                                while i < all_lines.len() && (i as f32 * line_h) < bottom {
                                    let (col, line) = &all_lines[i];
                                    if ly + line_h > msg_top && ly < msg_top + visible_h {
                                        m.ui_text(x0 + 8.0, ly, line, text_size, *col);
                                    }
                                    ly += line_h;
                                    i += 1;
                                }
                                m.ui_clip_retirer();
                                // Barre de défilement si le contenu dépasse.
                                if total_h > visible_h {
                                    m.ui_rect(track_x, track_y, 6.0, track_h, [0.15, 0.15, 0.22, 0.9]);
                                    let ratio = visible_h / total_h;
                                    let bar_h = (visible_h * ratio).max(20.0);
                                    let bar_y = track_y + if max_scroll > 0.0 {
                                        (self.chat_scroll / max_scroll) * (track_h - bar_h)
                                    } else {
                                        0.0
                                    };
                                    m.ui_rect(track_x, bar_y, 6.0, bar_h, [0.45, 0.45, 0.6, 0.95]);
                                }
                                // Boutons cochables des canaux (dessinés après le texte
                                // pour que l'interface recouvre progressivement le texte).
                                {
                                    let mut bx = x0 + 6.0;
                                    for (i, canal) in CANAUX_CHAT.iter().enumerate() {
                                        let actif = self.chat_canaux_actifs[i];
                                        let (mx, my) = self.mouse_pos;
                                        let survole = mx >= bx && mx <= bx + btn_w && my >= by && my <= by + btn_h;
                                        let bg = match (actif, survole) {
                                            (true, true) => [0.28, 0.5, 0.8, 0.98],
                                            (true, false) => [0.2, 0.4, 0.7, 0.95],
                                            (false, true) => [0.26, 0.26, 0.34, 0.95],
                                            (false, false) => [0.18, 0.18, 0.24, 0.9],
                                        };
                                        m.ui_rect(bx, by, btn_w, btn_h, bg);
                                        let tc = if actif { [1.0, 1.0, 1.0, 1.0] } else { [0.55, 0.55, 0.6, 1.0] };
                                        m.ui_text(bx + 4.0, by + 4.0, canal.nom(), 10.0, tc);
                                        let notif = self.chat_notif[i];
                                        if !actif && notif > 0 {
                                            let badge = format!("{}", notif);
                                            m.ui_rect(bx + btn_w - 16.0, by + 2.0, 14.0, 14.0, [0.9, 0.2, 0.2, 0.95]);
                                            m.ui_text(bx + btn_w - 14.0, by + 4.0, &badge, 9.0, [1.0, 1.0, 1.0, 1.0]);
                                        }
                                        bx += btn_w + btn_gap;
                                    }
                                    // Infobulle au survol d'un bouton de canal.
                                    let (mx, my) = self.mouse_pos;
                                    let mut bx2 = x0 + 6.0;
                                    for (_i, canal) in CANAUX_CHAT.iter().enumerate() {
                                        if mx >= bx2 && mx <= bx2 + btn_w && my >= by && my <= by + btn_h {
                                            Self::dessiner_infobulle_survol(m, mx, my, &format!("Canal {}", canal.nom()));
                                        }
                                        bx2 += btn_w + btn_gap;
                                    }
                                }
                                if visibles.is_empty() {
                                    m.ui_text(x0 + 6.0, msg_top + 6.0, "(aucun message)", 12.0, [0.6, 0.6, 0.6, 1.0]);
                                }
                                let (mx, my) = self.mouse_pos;
                                let survol_saisie = mx >= x0 + 6.0 && mx <= x0 + w - 6.0
                                    && my >= y0 + h - 30.0 && my <= y0 + h - 6.0;
                                let fond_saisie = if self.chat_saisie_active {
                                    [0.05, 0.05, 0.12, 0.95]
                                } else if survol_saisie {
                                    [0.18, 0.18, 0.34, 0.98]
                                } else {
                                    [0.12, 0.12, 0.22, 0.9]
                                };
                                if self.chat_saisie_active {
                                    m.ui_rect(x0 + 4.0, y0 + h - 32.0, w - 8.0, 28.0, [0.18, 0.18, 0.34, 0.98]);
                                }
                                m.ui_rect(x0 + 6.0, y0 + h - 30.0, w - 12.0, 24.0, fond_saisie);
                                if self.chat_saisie_active {
                                    let aff = if curseur_visible {
                                        if self.chat_texte_saisi.is_empty() {
                                            "|".to_string()
                                        } else {
                                            format!("{}|", self.chat_texte_saisi)
                                        }
                                    } else {
                                        self.chat_texte_saisi.clone()
                                    };
                                    m.ui_text(x0 + 10.0, y0 + h - 26.0, &aff, 11.0, [1.0, 1.0, 1.0, 1.0]);
                                } else if self.chat_texte_saisi.is_empty() {
                                    m.ui_text(x0 + 10.0, y0 + h - 26.0, "Cliquez pour saisir...", 11.0, [0.5, 0.5, 0.5, 1.0]);
                                } else {
                                    m.ui_text(x0 + 10.0, y0 + h - 26.0, &self.chat_texte_saisi, 11.0, [0.9, 0.9, 0.9, 1.0]);
                                }
                                etat.enregistrer_min_contenu(220.0, 110.0);
                            }
                            Module::BarreSortsObjets => {
                                let (x0, y0) = etat.position;
                                let cell = 30.0; let gap = 4.0;
                                let (mx, my) = self.mouse_pos;
                                for row in 0..3usize {
                                    for i in 0..12usize {
                                        let arr = match row { 0 => &self.barre_sorts, 1 => &self.barre_sorts2, _ => &self.barre_sorts3 };
                                        let cx = x0 + 6.0 + i as f32 * (cell + gap);
                                        let cy = y0 + etat.hauteur_barre() + 6.0 + row as f32 * (cell + gap);
                                        let nom = arr[i].clone();
                                        let _idx_cell = row * 12 + i;
                                        let survole = mx >= cx && mx <= cx + cell && my >= cy && my <= cy + cell && self.drag_sort.is_none();
                                        let bg = if let Some(s) = &nom {
                                            let lancable = self
                                                .partie
                                                .sorts
                                                .iter()
                                                .find(|x| x.nom == *s)
                                                .map(|so| self.partie.sort_lancable(so))
                                                .unwrap_or(false);
                                            if survole {
                                                if lancable { [0.30, 0.30, 0.55, 0.95] } else { [0.18, 0.18, 0.30, 0.95] }
                                            } else if lancable { [0.12, 0.12, 0.22, 0.9] } else { [0.06, 0.06, 0.10, 0.9] }
                                        } else if survole {
                                            [0.12, 0.12, 0.22, 0.95]
                                        } else {
                                            [0.04, 0.04, 0.08, 0.9]
                                        };
                                        m.ui_rect(cx, cy, cell, cell, bg);
                                        let label = format!("{}.{}", row + 1, i + 1);
                                        m.ui_text(cx + 2.0, cy + 2.0, &label, 9.0, [1.0, 0.84, 0.0, 1.0]);
                                    }
                                }
                                if self.heros.sorts.is_empty() {
                                    m.ui_text(x0 + 6.0, y0 + etat.hauteur_barre() + 42.0, "(aucun sort)", 12.0, [0.6, 0.6, 0.6, 1.0]);
                                }
                                // L'infobulle ne fait pas partie du contenu du module.
                                m.ui_mesure_pause();
                                if let Some(idx) = self.sort_survole.filter(|_| self.drag_sort.is_none()) {
                                    let (row, i) = (idx / 12, idx % 12);
                                    let arr = match row { 0 => &self.barre_sorts, 1 => &self.barre_sorts2, _ => &self.barre_sorts3 };
                                    if let Some(nom) = &arr[i] {
                                        if let Some(so) = Self::sort_par_nom(&self.partie.sorts, nom) {
                                            let cx = x0 + 8.0 + i as f32 * (cell + gap);
                                            let cy = y0 + etat.hauteur_barre() + 6.0 + row as f32 * (cell + gap);
                                            Self::dessiner_infobulle_sort(m, cx, cy, cell, &so.infobulle());
                                        }
                                    }
                                }
                                m.ui_mesure_reprendre();
                            }
                            Module::Groupe => {
                                let (x0, y0) = etat.position;
                                m.ui_text(x0 + 12.0, y0 + etat.hauteur_barre() + 12.0, "Groupe : vous seul", 14.0, [1.0, 1.0, 1.0, 1.0]);
                                m.ui_text(x0 + 12.0, y0 + 62.0, "Invitez des joueurs pour former un groupe.", 11.0, [0.6, 0.6, 0.6, 1.0]);
                            }
                            Module::Alterations => {
                                let (x0, y0) = etat.position;
                                m.ui_text(x0 + 12.0, y0 + etat.hauteur_barre() + 12.0, "Aucune altération active.", 14.0, [0.83, 0.83, 0.83, 1.0]);
                            }
                            Module::OrdreCombattants => {
                                let (x0, y0) = etat.position;
                                let tour = self.partie.etat.num_tour;
                                // La barre de titre est verticale à gauche : le contenu
                                // commence à droite de cette barre.
                                let barre_gauche = etat.largeur_barre_gauche();
                                let box_size = 55.0f32;
                                let gap = 8.0f32;
                                // Même marge de 6 px en haut que sur les autres côtés.
                                // Le décalage de 7 px du combattant actif est un effet de
                                // style : il ne compte pas dans la taille minimale et peut
                                // déborder du cadre.
                                let base_y = y0 + 6.0;
                                m.ui_mesure_plancher_haut(base_y);
                                // Zone rectangle 20 x 55 entre la barre de titre et les
                                // combattants : petits pictogrammes avec numéros.
                                let rx = x0 + barre_gauche + 6.0;
                                m.ui_rect(rx, base_y, 20.0, box_size, [0.12, 0.12, 0.2, 0.95]);
                                // Pictogramme sablier (numéro de tour).
                                let or = [1.0, 0.8, 0.3, 1.0];
                                m.ui_polygone(
                                    &[(rx + 4.0, base_y + 5.0), (rx + 16.0, base_y + 5.0), (rx + 10.0, base_y + 14.0)],
                                    or,
                                );
                                m.ui_polygone(
                                    &[(rx + 4.0, base_y + 23.0), (rx + 16.0, base_y + 23.0), (rx + 10.0, base_y + 14.0)],
                                    or,
                                );
                                let num = tour.to_string();
                                let num_w = m.ui_text_largeur(&num, 14.0);
                                m.ui_text(rx + (20.0 - num_w) / 2.0, base_y + 31.0, &num, 14.0, [1.0, 1.0, 1.0, 1.0]);
                                let x = rx + 20.0 + 6.0;
                                let joueur_actif = self.partie.etat.est_tour_joueur();
                                let monstre_actif = self.partie.placement_termine && !joueur_actif;
                                // Encadré du héros (allié : bleu).
                                let hero_y = if joueur_actif && self.partie.placement_termine { base_y - 7.0 } else { base_y };
                                m.ui_rect(x, hero_y, box_size, box_size, [0.2, 0.4, 0.7, 0.95]);
                                // Barre de vie du héros (6 px, pleine hauteur, se vide par le haut).
                                let ratio_h = if self.partie.pv_heros_max > 0 {
                                    (self.partie.pv_heros as f32 / self.partie.pv_heros_max as f32).clamp(0.0, 1.0)
                                } else { 1.0 };
                                m.ui_rect(x, hero_y, 6.0, box_size, [0.15, 0.15, 0.2, 0.9]);
                                let fill_h = box_size * ratio_h;
                                m.ui_rect(x, hero_y + (box_size - fill_h), 6.0, fill_h, [0.2, 0.8, 0.3, 0.95]);
                                // Encadré du monstre (ennemi : rouge).
                                let monstre_x = x + box_size + gap;
                                let monstre_y = if monstre_actif { base_y - 7.0 } else { base_y };
                                m.ui_rect(monstre_x, monstre_y, box_size, box_size, [0.7, 0.2, 0.2, 0.95]);
                                let ratio_m = if self.partie.pv_monstre_max > 0 {
                                    (self.partie.pv_monstre as f32 / self.partie.pv_monstre_max as f32).clamp(0.0, 1.0)
                                } else { 1.0 };
                                m.ui_rect(monstre_x, monstre_y, 6.0, box_size, [0.15, 0.15, 0.2, 0.9]);
                                let fill_m = box_size * ratio_m;
                                m.ui_rect(monstre_x, monstre_y + (box_size - fill_m), 6.0, fill_m, [0.2, 0.8, 0.3, 0.95]);
                            }
                            Module::FinDeTour => {
                                let (x0, y0) = etat.position;
                                let w = etat.taille.0;
                                let label = if self.partie.placement_termine { "Fin de tour" } else { "Prêt" };
                                let bx = x0 + 12.0;
                                let by = y0 + etat.hauteur_barre() + 12.0;
                                let bw = (w - 24.0).max(40.0);
                                let bh = 32.0;
                                let (mx, my) = self.mouse_pos;
                                let survol = mx >= bx && mx <= bx + bw && my >= by && my <= by + bh;
                                let est_son_tour = !self.partie.combat_termine
                                    && (if self.partie.placement_termine { self.partie.etat.est_tour_joueur() } else { true });
                                let couleur_fond = if !est_son_tour {
                                    [0.35, 0.35, 0.35, 0.95]
                                } else if survol {
                                    [0.32, 0.62, 0.38, 0.95]
                                } else {
                                    [0.2, 0.45, 0.25, 0.95]
                                };
                                m.ui_rect(bx, by, bw, bh, couleur_fond);
                                let tw = m.ui_text_largeur(label, 14.0);
                                let tx = bx + (bw - tw) / 2.0;
                                let ty = by + m.ui_decalage_vertical(14.0, bh);
                                m.ui_text(tx, ty, label, 14.0, [1.0, 1.0, 1.0, 1.0]);
                                etat.enregistrer_min_contenu(90.0, 56.0);
                            }
                            Module::Quetes | Module::Metiers | Module::Succes | Module::Encyclopedie
                            | Module::Contacts | Module::Guilde | Module::Boutique | Module::Cosmetiques => {
                                let (x0, y0) = etat.position;
                                let (titre, ligne) = match etat.module {
                                    Module::Quetes => ("Quêtes en cours", "(aucune quête pour le moment)"),
                                    Module::Metiers => ("Métiers", "(aucun métier appris)"),
                                    Module::Succes => ("Succès", "(aucun succès débloqué)"),
                                    Module::Encyclopedie => ("Encyclopédie", "(contenu à venir)"),
                                    Module::Contacts => ("Contacts", "(aucun contact)"),
                                    Module::Guilde => ("Guilde", "(aucune guilde)"),
                                    Module::Boutique => ("Boutique", "(bientôt disponible)"),
                                    _ => ("Cosmétiques", "(bientôt disponible)"),
                                };
                                m.ui_text(x0 + 24.0, y0 + etat.hauteur_barre() + 12.0, titre, 18.0, [1.0, 0.84, 0.0, 1.0]);
                                m.ui_text(x0 + 24.0, y0 + 70.0, ligne, 14.0, [0.6, 0.6, 0.6, 1.0]);
                            }

                        }
                        // Taille minimale automatique : boîte englobante du
                        // contenu dessiné, avec la même marge de chaque côté.
                        if etat.min_contenu_auto() {
                            if let Some((min_x, min_y, max_x, max_y)) = m.ui_mesure_fin() {
                                let (x0, y0) = etat.position;
                                let ox = x0 + etat.largeur_barre_gauche();
                                let oy = y0 + if etat.barre_a_gauche() { 0.0 } else { etat.hauteur_barre() };
                                let gauche = (min_x - ox).max(0.0);
                                let haut = (min_y - oy).max(0.0);
                                let droite = max_x - ox;
                                let bas = max_y - oy;
                                if droite > 0.0 && bas > 0.0 {
                                    etat.enregistrer_min_contenu((droite + gauche).max(10.0), (bas + haut).max(10.0));
                                }
                            }
                        } else {
                            m.ui_mesure_fin();
                        }
                    }
                    // Menu d'options d'un module (par-dessus tout).
                    if let Some(module) = self.modules.menu_options_ouvert() {
                        let (sw, sh) = (m.size.width as f32, m.size.height as f32);
                        let (mx, my, mw, mh) = self.modules.rect_menu_options(module, sw, sh);
                        m.ui_rect(mx, my, mw, mh, [0.12, 0.12, 0.18, 0.98]);
                        let extra = ModulesHud::extra_menu_options(module);
                        if module == Module::VieCaracteristiques {
                            let pct = self.modules.get(module).taille_badges;
                            let label = format!("Taille badges : {} %", pct.round() as i32);
                            m.ui_text(mx + 10.0, my + 8.0, &label, 13.0, [1.0, 1.0, 1.0, 1.0]);
                            let (tx, ty, tw, th) = ModulesHud::rect_curseur_taille_badges((mx, my, mw, mh));
                            m.ui_rect(tx, ty, tw, th, [0.25, 0.25, 0.35, 1.0]);
                            let ratio = ((pct - TAILLE_BADGES_MIN) / (TAILLE_BADGES_MAX - TAILLE_BADGES_MIN)).clamp(0.0, 1.0);
                            m.ui_rect(tx, ty, tw * ratio, th, [0.35, 0.55, 0.95, 1.0]);
                            let kx = tx + tw * ratio;
                            let ky = ty + th / 2.0;
                            m.ui_rect(kx - 4.0, ky - 8.0, 8.0, 16.0, [1.0, 1.0, 1.0, 1.0]);
                        }
                        let items = self.modules.get(module).options_menu();
                        let item_h = 24.0;
                        let (sx, sy) = self.mouse_pos;
                        for (i, (_, label)) in items.iter().enumerate() {
                            let iy = my + 4.0 + extra + i as f32 * item_h;
                            let survole = sx >= mx && sx <= mx + mw && sy >= iy && sy <= iy + item_h;
                            if survole {
                                m.ui_rect(mx + 2.0, iy, mw - 4.0, item_h - 2.0, [0.24, 0.26, 0.4, 0.95]);
                            }
                            m.ui_text(mx + 8.0, iy + m.ui_decalage_vertical(14.0, item_h), label, 13.0, [1.0, 1.0, 1.0, 1.0]);
                        }
                    }
                    // Boutons fixes des modules, en haut à droite.
                    let (mx, my) = self.mouse_pos;
                    let boutons_fixes = self.modules.boutons_fixes(m.size.width as f32);
                    let mut survole_fixe: Option<mon_jeu_dragon::modules::Module> = None;
                    for (module, bouton, actif) in &boutons_fixes {
                        bouton.dessiner_etat(m, *actif, bouton.contient(mx, my));
                        if bouton.contient(mx, my) { survole_fixe = Some(*module); }
                    }
                    if let Some(module) = survole_fixe {
                        let texte = module.description_bouton();
                        if !texte.is_empty() {
                            Self::dessiner_infobulle_survol(m, mx, my, texte);
                        }
                    }
                    // Bouton Menu Principal en haut à droite.
                    let sw = m.size.width as f32;
                    let sh = m.size.height as f32;
                    let btn_w = 150.0f32;
                    let btn_h = 30.0f32;
                    let bx = sw - btn_w - 10.0;
                    let by = 10.0f32;
                    let survol_menu = mx >= bx && mx <= bx + btn_w && my >= by && my <= by + btn_h;
                    let fond_menu = if survol_menu { [0.26, 0.3, 0.52, 0.95] } else { [0.18, 0.18, 0.28, 0.95] };
                    m.ui_rect(bx, by, btn_w, btn_h, fond_menu);
                    if survol_menu {
                        Self::dessiner_infobulle_survol(m, mx, my, "Ouvrir le menu principal");
                    }
                    let tw = m.ui_text_largeur("Menu Principal", 14.0);
                    m.ui_text(bx + (btn_w - tw) / 2.0, by + m.ui_decalage_vertical(14.0, btn_h), "Menu Principal", 14.0, [1.0, 1.0, 1.0, 1.0]);
                    // Overlay du menu principal.
                    if self.menu_principal_ouvert {
                        m.ui_rect(0.0, 0.0, sw, sh, [0.0, 0.0, 0.0, 0.55]);
                        let pw = 300.0f32;
                        let bth = 40.0f32;
                        let gap = 8.0f32;
                        let labels = ["Changer de personnage", "Changer de serveur", "Options", "Quitter Lithoria", "Revenir au jeu"];
                        let n = labels.len() as f32;
                        let ph = n * bth + (n - 1.0) * gap + 20.0;
                        let px = (sw - pw) / 2.0;
                        let py = (sh - ph) / 2.0;
                        m.ui_rect(px, py, pw, ph, [0.12, 0.12, 0.18, 0.98]);
                        for (i, label) in labels.iter().enumerate() {
                            let byb = py + 10.0 + i as f32 * (bth + gap);
                            let survole = mx >= px + 10.0 && mx <= px + pw - 10.0 && my >= byb && my <= byb + bth;
                            let fond_bouton = if survole { [0.3, 0.34, 0.52, 1.0] } else { [0.22, 0.22, 0.32, 1.0] };
                            m.ui_rect(px + 10.0, byb, pw - 20.0, bth, fond_bouton);
                            let twl = m.ui_text_largeur(label, 16.0);
                            m.ui_text(px + 10.0 + (pw - 20.0 - twl) / 2.0, byb + m.ui_decalage_vertical(16.0, bth), label, 16.0, [1.0, 1.0, 1.0, 1.0]);
                        }
                        // Numéro de version au-dessus du dernier bouton.
                        let version = env!("CARGO_PKG_VERSION");
                        let vtext = format!("v{}", version);
                        let twv = m.ui_text_largeur(&vtext, 10.0);
                        let last_by = py + 10.0 + (labels.len() as f32 - 1.0) * (bth + gap);
                        m.ui_text(px + (pw - twv) / 2.0, last_by + bth - 2.0, &vtext, 10.0, [0.7, 0.7, 0.7, 1.0]);
                    }
                    // Fenêtre Options.
                    if self.options_ouvert {
                        m.ui_rect(0.0, 0.0, sw, sh, [0.0, 0.0, 0.0, 0.55]);
                        let pw = 520.0f32;
                        let ph = 760.0f32;
                        let px = (sw - pw) / 2.0;
                        let py = (sh - ph) / 2.0;
                        m.ui_rect(px, py, pw, ph, [0.12, 0.12, 0.18, 0.98]);
                        // Titre.
                        m.ui_rect(px, py, pw, 32.0, [0.18, 0.18, 0.28, 1.0]);
                        let twt = m.ui_text_largeur("Options", 16.0);
                        m.ui_text(px + (pw - twt) / 2.0, py + m.ui_decalage_vertical(16.0, 32.0), "Options", 16.0, [1.0, 1.0, 1.0, 1.0]);
                        // Onglets.
                        let tab_y = py + 40.0;
                        let tab_h = 28.0f32;
                        let tab_w = (pw - 20.0) / 2.0;
                        let onglets = ["Général", "Raccourcis"];
                        for i in 0..2usize {
                            let tx = px + 10.0 + i as f32 * tab_w;
                            let actif = self.options_onglet == i;
                            let (mmx, mmy) = self.mouse_pos;
                            let survole = mmx >= tx && mmx <= tx + tab_w && mmy >= tab_y && mmy <= tab_y + tab_h;
                            let bg = if actif {
                                if survole { [0.35, 0.35, 0.52, 1.0] } else { [0.28, 0.28, 0.42, 1.0] }
                            } else if survole {
                                [0.28, 0.28, 0.40, 1.0]
                            } else {
                                [0.20, 0.20, 0.30, 1.0]
                            };
                            m.ui_rect(tx, tab_y, tab_w, tab_h, bg);
                            let tw = m.ui_text_largeur(onglets[i], 14.0);
                            m.ui_text(tx + (tab_w - tw) / 2.0, tab_y + m.ui_decalage_vertical(14.0, tab_h), onglets[i], 14.0, [1.0, 1.0, 1.0, 1.0]);
                        }
                        // Catégories.
                        let cats_general = ["Jeu", "Interface", "Affichage", "Son"];
                        let cats_raccourcis = ["Générale", "Menus", "Infobulle", "Discussion", "Options", "Combat", "Barre de raccourcis rapide", "Divers"];
                        let cats: &[&str] = if self.options_onglet == 0 { &cats_general } else { &cats_raccourcis };
                        // Zone de contenu défilable.
                        let content_top = tab_y + tab_h + 8.0;
                        let content_bottom = py + ph - 32.0 - 16.0 - 8.0;
                        let visible_h = content_bottom - content_top;
                        // Premier passage : calcul de la hauteur totale du contenu.
                        let total_h = {
                            let mut cy = 0.0f32;
                            for (idx, c) in cats.iter().enumerate() {
                                cy += 30.0; // en-tête de catégorie
                                let ouvert = if self.options_onglet == 0 {
                                    self.options_cat_general[idx]
                                } else {
                                    self.options_cat_raccourcis[idx]
                                };
                                if ouvert && self.options_onglet == 1 && *c == "Menus" {
                                    cy += 2.0 * 28.0 + 6.0;
                                }
                                if ouvert && self.options_onglet == 1 && *c == "Combat" {
                                    cy += 2.0 * 28.0 + 6.0;
                                }
                                if ouvert && self.options_onglet == 1 && *c == "Barre de raccourcis rapide" {
                                    cy += 37.0 * 28.0 + 6.0;
                                }
                            }
                            cy
                        };
                        self.options_contenu_hauteur = total_h;
                        // Clamp du défilement.
                        let max_scroll = (total_h - visible_h).max(0.0);
                        if self.options_scroll < 0.0 { self.options_scroll = 0.0; }
                        if self.options_scroll > max_scroll { self.options_scroll = max_scroll; }
                        let scroll = self.options_scroll;
                        // Second passage : dessin avec décalage de défilement.
                        // Découpage du contenu à la zone visible (comme le chat) : rien ne déborde.
                        m.ui_clip(px, content_top, pw, visible_h);
                        let mut cy = content_top - scroll;
                        for (idx, c) in cats.iter().enumerate() {
                            // En-tête de catégorie.
                            let header_y = cy;
                            if header_y + 24.0 > content_top && header_y < content_bottom {
                                let (mmx, mmy) = self.mouse_pos;
                                let survole = mmx >= px + 16.0 && mmx <= px + pw - 16.0 && mmy >= header_y && mmy <= header_y + 24.0;
                                let fond_cat = if survole { [0.25, 0.25, 0.36, 0.95] } else { [0.18, 0.18, 0.26, 0.9] };
                                m.ui_rect(px + 16.0, header_y, pw - 32.0, 24.0, fond_cat);
                                let twc = m.ui_text_largeur(c, 13.0);
                                m.ui_text(px + 24.0, header_y + m.ui_decalage_vertical(13.0, 24.0), c, 13.0, [0.9, 0.9, 0.95, 1.0]);
                                let _ = twc;
                                // Indicateur d'expansion.
                                let ouvert = if self.options_onglet == 0 {
                                    self.options_cat_general[idx]
                                } else {
                                    self.options_cat_raccourcis[idx]
                                };
                                let ind = if ouvert { "v" } else { ">" };
                                m.ui_text(px + pw - 40.0, header_y + m.ui_decalage_vertical(13.0, 24.0), ind, 13.0, [0.9, 0.9, 0.95, 1.0]);
                            }
                            cy += 30.0;
                            // Champs des emplacements si catégorie ouverte.
                            let ouvert = if self.options_onglet == 0 {
                                self.options_cat_general[idx]
                            } else {
                                self.options_cat_raccourcis[idx]
                            };
                            if ouvert && self.options_onglet == 1 && *c == "Menus" {
                                // Champ Ouvrir Inventaire.
                                {
                                    let row_y = cy;
                                    if row_y + 24.0 > content_top && row_y < content_bottom {
                                        m.ui_text(px + 24.0, row_y + 4.0, "Ouvrir Inventaire", 13.0, [0.9, 0.9, 0.95, 1.0]);
                                        let survole_champ = self.mouse_pos.0 >= px + 200.0 && self.mouse_pos.0 <= px + 200.0 + (pw - 272.0) && self.mouse_pos.1 >= row_y && self.mouse_pos.1 <= row_y + 24.0;
                                        let champ_actif = self.options_raccourci_actif == Some(15);
                                        let field_color = Self::couleur_champ(champ_actif, survole_champ);
                                        if champ_actif { m.ui_rect(px + 198.0, row_y - 2.0, pw - 212.0, 28.0, [0.18, 0.18, 0.34, 0.98]); }
                                        m.ui_rect(px + 200.0, row_y, pw - 272.0, 24.0, field_color);
let texte = if champ_actif {
                                            self.options_texte_raccourci.as_str()
                                        } else {
                                            self.options_raccourci_ouvrir_inventaire.as_str()
                                        };
                                        let mut affiche = if texte.is_empty() { "...".to_string() } else { texte.to_string() };
if champ_actif && curseur_visible { affiche.push('|'); }
                                        m.ui_text(px + 208.0, row_y + 4.0, &affiche, 13.0, [1.0, 1.0, 1.0, 1.0]);
                                        // Boutons : remettre par défaut / supprimer.
                                        let b1x = px + pw - 68.0;
                                        let b2x = px + pw - 40.0;
                                        let (mmx, mmy) = self.mouse_pos;
                                        let survol_b1 = mmx >= b1x && mmx <= b1x + 24.0 && mmy >= row_y && mmy <= row_y + 24.0;
                                        let survol_b2 = mmx >= b2x && mmx <= b2x + 24.0 && mmy >= row_y && mmy <= row_y + 24.0;
                                        let fond_b1 = if survol_b1 { [0.3, 0.34, 0.52, 1.0] } else { [0.22, 0.22, 0.32, 0.95] };
                                        let fond_b2 = if survol_b2 { [0.45, 0.25, 0.25, 1.0] } else { [0.28, 0.15, 0.15, 0.95] };
                                        m.ui_rect(b1x, row_y, 24.0, 24.0, fond_b1);
                                        m.ui_rect(b2x, row_y, 24.0, 24.0, fond_b2);
                                        m.ui_text(b1x + 7.0, row_y + 4.0, "R", 13.0, [1.0, 1.0, 1.0, 1.0]);
                                        m.ui_text(b2x + 7.0, row_y + 4.0, "X", 13.0, [1.0, 1.0, 1.0, 1.0]);
                                        if survol_b1 {
                                            Self::dessiner_infobulle_survol(m, mmx, mmy, "Mettre le raccourci par défaut");
                                        }
                                        if survol_b2 {
                                            Self::dessiner_infobulle_survol(m, mmx, mmy, "Supprimer le raccourci");
                                        }
                                    }
                                    cy += 28.0;
                                }
                                // Champ Fiche Caractéristiques.
                                {
                                    let row_y = cy;
                                    if row_y + 24.0 > content_top && row_y < content_bottom {
                                        m.ui_text(px + 24.0, row_y + 4.0, "Fiche Caractéristiques", 13.0, [0.9, 0.9, 0.95, 1.0]);
                                        let survole_champ = self.mouse_pos.0 >= px + 200.0 && self.mouse_pos.0 <= px + 200.0 + (pw - 272.0) && self.mouse_pos.1 >= row_y && self.mouse_pos.1 <= row_y + 24.0;
                                        let champ_actif = self.options_raccourci_actif == Some(14);
                                        let field_color = Self::couleur_champ(champ_actif, survole_champ);
                                        if champ_actif { m.ui_rect(px + 198.0, row_y - 2.0, pw - 212.0, 28.0, [0.18, 0.18, 0.34, 0.98]); }
                                        m.ui_rect(px + 200.0, row_y, pw - 272.0, 24.0, field_color);
let texte = if champ_actif {
                                            self.options_texte_raccourci.as_str()
                                        } else {
                                            self.options_raccourci_fiche_carac.as_str()
                                        };
                                        let mut affiche = if texte.is_empty() { "...".to_string() } else { texte.to_string() };
if champ_actif && curseur_visible { affiche.push('|'); }
                                        m.ui_text(px + 208.0, row_y + 4.0, &affiche, 13.0, [1.0, 1.0, 1.0, 1.0]);
                                        // Boutons : remettre par défaut / supprimer.
                                        let b1x = px + pw - 68.0;
                                        let b2x = px + pw - 40.0;
                                        let (mmx, mmy) = self.mouse_pos;
                                        let survol_b1 = mmx >= b1x && mmx <= b1x + 24.0 && mmy >= row_y && mmy <= row_y + 24.0;
                                        let survol_b2 = mmx >= b2x && mmx <= b2x + 24.0 && mmy >= row_y && mmy <= row_y + 24.0;
                                        let fond_b1 = if survol_b1 { [0.3, 0.34, 0.52, 1.0] } else { [0.22, 0.22, 0.32, 0.95] };
                                        let fond_b2 = if survol_b2 { [0.45, 0.25, 0.25, 1.0] } else { [0.28, 0.15, 0.15, 0.95] };
                                        m.ui_rect(b1x, row_y, 24.0, 24.0, fond_b1);
                                        m.ui_rect(b2x, row_y, 24.0, 24.0, fond_b2);
                                        m.ui_text(b1x + 7.0, row_y + 4.0, "R", 13.0, [1.0, 1.0, 1.0, 1.0]);
                                        m.ui_text(b2x + 7.0, row_y + 4.0, "X", 13.0, [1.0, 1.0, 1.0, 1.0]);
                                        if survol_b1 {
                                            Self::dessiner_infobulle_survol(m, mmx, mmy, "Mettre le raccourci par défaut");
                                        }
                                        if survol_b2 {
                                            Self::dessiner_infobulle_survol(m, mmx, mmy, "Supprimer le raccourci");
                                        }
                                    }
                                    cy += 28.0;
                                }
                                cy += 6.0;
                            }
                            if ouvert && self.options_onglet == 1 && *c == "Combat" {
                                // Champ Fin de tour.
                                {
                                    let row_y = cy;
                                    if row_y + 24.0 > content_top && row_y < content_bottom {
                                        m.ui_text(px + 24.0, row_y + 4.0, "Fin de tour", 13.0, [0.9, 0.9, 0.95, 1.0]);
                                        let survole_champ = self.mouse_pos.0 >= px + 200.0 && self.mouse_pos.0 <= px + 200.0 + (pw - 272.0) && self.mouse_pos.1 >= row_y && self.mouse_pos.1 <= row_y + 24.0;
                                        let champ_actif = self.options_raccourci_actif == Some(13);
                                        let field_color = Self::couleur_champ(champ_actif, survole_champ);
                                        if champ_actif { m.ui_rect(px + 198.0, row_y - 2.0, pw - 212.0, 28.0, [0.18, 0.18, 0.34, 0.98]); }
                                        m.ui_rect(px + 200.0, row_y, pw - 272.0, 24.0, field_color);
let texte = if champ_actif {
                                            self.options_texte_raccourci.as_str()
                                        } else {
                                            self.options_raccourci_fin_de_tour.as_str()
                                        };
                                        let mut affiche = if texte.is_empty() { "...".to_string() } else { texte.to_string() };
if champ_actif && curseur_visible { affiche.push('|'); }
                                        m.ui_text(px + 208.0, row_y + 4.0, &affiche, 13.0, [1.0, 1.0, 1.0, 1.0]);
                                        // Boutons : remettre par défaut / supprimer.
                                        let b1x = px + pw - 68.0;
                                        let b2x = px + pw - 40.0;
                                        let (mmx, mmy) = self.mouse_pos;
                                        let survol_b1 = mmx >= b1x && mmx <= b1x + 24.0 && mmy >= row_y && mmy <= row_y + 24.0;
                                        let survol_b2 = mmx >= b2x && mmx <= b2x + 24.0 && mmy >= row_y && mmy <= row_y + 24.0;
                                        let fond_b1 = if survol_b1 { [0.3, 0.34, 0.52, 1.0] } else { [0.22, 0.22, 0.32, 0.95] };
                                        let fond_b2 = if survol_b2 { [0.45, 0.25, 0.25, 1.0] } else { [0.28, 0.15, 0.15, 0.95] };
                                        m.ui_rect(b1x, row_y, 24.0, 24.0, fond_b1);
                                        m.ui_rect(b2x, row_y, 24.0, 24.0, fond_b2);
                                        m.ui_text(b1x + 7.0, row_y + 4.0, "R", 13.0, [1.0, 1.0, 1.0, 1.0]);
                                        m.ui_text(b2x + 7.0, row_y + 4.0, "X", 13.0, [1.0, 1.0, 1.0, 1.0]);
                                        if survol_b1 {
                                            Self::dessiner_infobulle_survol(m, mmx, mmy, "Mettre le raccourci par défaut");
                                        }
                                        if survol_b2 {
                                            Self::dessiner_infobulle_survol(m, mmx, mmy, "Supprimer le raccourci");
                                        }
                                    }
                                    cy += 28.0;
                                }
                                // Champ Corps à corps.
                                {
                                    let row_y = cy;
                                    if row_y + 24.0 > content_top && row_y < content_bottom {
                                        m.ui_text(px + 24.0, row_y + 4.0, "Corps à corps", 13.0, [0.9, 0.9, 0.95, 1.0]);
                                        let survole_champ = self.mouse_pos.0 >= px + 200.0 && self.mouse_pos.0 <= px + 200.0 + (pw - 272.0) && self.mouse_pos.1 >= row_y && self.mouse_pos.1 <= row_y + 24.0;
                                        let champ_actif = self.options_raccourci_actif == Some(12);
                                        let field_color = Self::couleur_champ(champ_actif, survole_champ);
                                        if champ_actif { m.ui_rect(px + 198.0, row_y - 2.0, pw - 212.0, 28.0, [0.18, 0.18, 0.34, 0.98]); }
                                        m.ui_rect(px + 200.0, row_y, pw - 272.0, 24.0, field_color);
let texte = if champ_actif {
                                            self.options_texte_raccourci.as_str()
                                        } else {
                                            self.options_raccourci_corps_a_corps.as_str()
                                        };
                                        let mut affiche = if texte.is_empty() { "...".to_string() } else { texte.to_string() };
if champ_actif && curseur_visible { affiche.push('|'); }
                                        m.ui_text(px + 208.0, row_y + 4.0, &affiche, 13.0, [1.0, 1.0, 1.0, 1.0]);
                                        // Boutons : remettre par défaut / supprimer.
                                        let b1x = px + pw - 68.0;
                                        let b2x = px + pw - 40.0;
                                        let (mmx, mmy) = self.mouse_pos;
                                        let survol_b1 = mmx >= b1x && mmx <= b1x + 24.0 && mmy >= row_y && mmy <= row_y + 24.0;
                                        let survol_b2 = mmx >= b2x && mmx <= b2x + 24.0 && mmy >= row_y && mmy <= row_y + 24.0;
                                        let fond_b1 = if survol_b1 { [0.3, 0.34, 0.52, 1.0] } else { [0.22, 0.22, 0.32, 0.95] };
                                        let fond_b2 = if survol_b2 { [0.45, 0.25, 0.25, 1.0] } else { [0.28, 0.15, 0.15, 0.95] };
                                        m.ui_rect(b1x, row_y, 24.0, 24.0, fond_b1);
                                        m.ui_rect(b2x, row_y, 24.0, 24.0, fond_b2);
                                        m.ui_text(b1x + 7.0, row_y + 4.0, "R", 13.0, [1.0, 1.0, 1.0, 1.0]);
                                        m.ui_text(b2x + 7.0, row_y + 4.0, "X", 13.0, [1.0, 1.0, 1.0, 1.0]);
                                        if survol_b1 {
                                            Self::dessiner_infobulle_survol(m, mmx, mmy, "Mettre le raccourci par défaut");
                                        }
                                        if survol_b2 {
                                            Self::dessiner_infobulle_survol(m, mmx, mmy, "Supprimer le raccourci");
                                        }
                                    }
                                    cy += 28.0;
                                }
                                cy += 6.0;
                            }
                            if ouvert && self.options_onglet == 1 && *c == "Barre de raccourcis rapide" {
                                for i in 0..12usize {
                                    let row_y = cy;
                                    if row_y + 24.0 > content_top && row_y < content_bottom {
                                        let label = format!("Emplacement 1.{}", i + 1);
                                        m.ui_text(px + 24.0, row_y + 4.0, &label, 13.0, [0.9, 0.9, 0.95, 1.0]);
                                        let survole_champ = self.mouse_pos.0 >= px + 200.0 && self.mouse_pos.0 <= px + 200.0 + (pw - 272.0) && self.mouse_pos.1 >= row_y && self.mouse_pos.1 <= row_y + 24.0;
                                        let champ_actif = self.options_raccourci_actif == Some(i);
                                        let field_color = Self::couleur_champ(champ_actif, survole_champ);
                                        if champ_actif { m.ui_rect(px + 198.0, row_y - 2.0, pw - 212.0, 28.0, [0.18, 0.18, 0.34, 0.98]); }
                                        m.ui_rect(px + 200.0, row_y, pw - 272.0, 24.0, field_color);
let texte = if champ_actif {
                                            self.options_texte_raccourci.as_str()
                                        } else {
                                            self.options_raccourcis[i].as_str()
                                        };
                                        let mut affiche = if texte.is_empty() { "...".to_string() } else { texte.to_string() };
if champ_actif && curseur_visible { affiche.push('|'); }
                                        m.ui_text(px + 208.0, row_y + 4.0, &affiche, 13.0, [1.0, 1.0, 1.0, 1.0]);
                                        // Boutons : remettre par défaut / supprimer.
                                        let b1x = px + pw - 68.0;
                                        let b2x = px + pw - 40.0;
                                        let (mmx, mmy) = self.mouse_pos;
                                        let survol_b1 = mmx >= b1x && mmx <= b1x + 24.0 && mmy >= row_y && mmy <= row_y + 24.0;
                                        let survol_b2 = mmx >= b2x && mmx <= b2x + 24.0 && mmy >= row_y && mmy <= row_y + 24.0;
                                        let fond_b1 = if survol_b1 { [0.3, 0.34, 0.52, 1.0] } else { [0.22, 0.22, 0.32, 0.95] };
                                        let fond_b2 = if survol_b2 { [0.45, 0.25, 0.25, 1.0] } else { [0.28, 0.15, 0.15, 0.95] };
                                        m.ui_rect(b1x, row_y, 24.0, 24.0, fond_b1);
                                        m.ui_rect(b2x, row_y, 24.0, 24.0, fond_b2);
                                        m.ui_text(b1x + 7.0, row_y + 4.0, "R", 13.0, [1.0, 1.0, 1.0, 1.0]);
                                        m.ui_text(b2x + 7.0, row_y + 4.0, "X", 13.0, [1.0, 1.0, 1.0, 1.0]);
                                        if survol_b1 {
                                            Self::dessiner_infobulle_survol(m, mmx, mmy, "Mettre le raccourci par défaut");
                                        }
                                        if survol_b2 {
                                            Self::dessiner_infobulle_survol(m, mmx, mmy, "Supprimer le raccourci");
                                        }
                                    }
                                    cy += 28.0;
                                }
                                // Ligne 2.
                                for i in 0..12usize {
                                    let row_y = cy;
                                    if row_y + 24.0 > content_top && row_y < content_bottom {
                                        let label = format!("Emplacement 2.{}", i + 1);
                                        m.ui_text(px + 24.0, row_y + 4.0, &label, 13.0, [0.9, 0.9, 0.95, 1.0]);
                                        let survole_champ = self.mouse_pos.0 >= px + 200.0 && self.mouse_pos.0 <= px + 200.0 + (pw - 272.0) && self.mouse_pos.1 >= row_y && self.mouse_pos.1 <= row_y + 24.0;
                                        let champ_actif = self.options_raccourci_actif == Some(16 + i);
                                        let field_color = Self::couleur_champ(champ_actif, survole_champ);
                                        if champ_actif { m.ui_rect(px + 198.0, row_y - 2.0, pw - 212.0, 28.0, [0.18, 0.18, 0.34, 0.98]); }
                                        m.ui_rect(px + 200.0, row_y, pw - 272.0, 24.0, field_color);
let texte = if champ_actif {
                                            self.options_texte_raccourci.as_str()
                                        } else {
                                            self.options_raccourcis2[i].as_str()
                                        };
                                        let mut affiche = if texte.is_empty() { "...".to_string() } else { texte.to_string() };
if champ_actif && curseur_visible { affiche.push('|'); }
                                        m.ui_text(px + 208.0, row_y + 4.0, &affiche, 13.0, [1.0, 1.0, 1.0, 1.0]);
                                        // Boutons : remettre par défaut / supprimer.
                                        let b1x = px + pw - 68.0;
                                        let b2x = px + pw - 40.0;
                                        let (mmx, mmy) = self.mouse_pos;
                                        let survol_b1 = mmx >= b1x && mmx <= b1x + 24.0 && mmy >= row_y && mmy <= row_y + 24.0;
                                        let survol_b2 = mmx >= b2x && mmx <= b2x + 24.0 && mmy >= row_y && mmy <= row_y + 24.0;
                                        let fond_b1 = if survol_b1 { [0.3, 0.34, 0.52, 1.0] } else { [0.22, 0.22, 0.32, 0.95] };
                                        let fond_b2 = if survol_b2 { [0.45, 0.25, 0.25, 1.0] } else { [0.28, 0.15, 0.15, 0.95] };
                                        m.ui_rect(b1x, row_y, 24.0, 24.0, fond_b1);
                                        m.ui_rect(b2x, row_y, 24.0, 24.0, fond_b2);
                                        m.ui_text(b1x + 7.0, row_y + 4.0, "R", 13.0, [1.0, 1.0, 1.0, 1.0]);
                                        m.ui_text(b2x + 7.0, row_y + 4.0, "X", 13.0, [1.0, 1.0, 1.0, 1.0]);
                                        if survol_b1 {
                                            Self::dessiner_infobulle_survol(m, mmx, mmy, "Mettre le raccourci par défaut");
                                        }
                                        if survol_b2 {
                                            Self::dessiner_infobulle_survol(m, mmx, mmy, "Supprimer le raccourci");
                                        }
                                    }
                                    cy += 28.0;
                                }
                                // Ligne 3.
                                for i in 0..12usize {
                                    let row_y = cy;
                                    if row_y + 24.0 > content_top && row_y < content_bottom {
                                        let label = format!("Emplacement 3.{}", i + 1);
                                        m.ui_text(px + 24.0, row_y + 4.0, &label, 13.0, [0.9, 0.9, 0.95, 1.0]);
                                        let survole_champ = self.mouse_pos.0 >= px + 200.0 && self.mouse_pos.0 <= px + 200.0 + (pw - 272.0) && self.mouse_pos.1 >= row_y && self.mouse_pos.1 <= row_y + 24.0;
                                        let champ_actif = self.options_raccourci_actif == Some(28 + i);
                                        let field_color = Self::couleur_champ(champ_actif, survole_champ);
                                        if champ_actif { m.ui_rect(px + 198.0, row_y - 2.0, pw - 212.0, 28.0, [0.18, 0.18, 0.34, 0.98]); }
                                        m.ui_rect(px + 200.0, row_y, pw - 272.0, 24.0, field_color);
let texte = if champ_actif {
                                            self.options_texte_raccourci.as_str()
                                        } else {
                                            self.options_raccourcis3[i].as_str()
                                        };
                                        let mut affiche = if texte.is_empty() { "...".to_string() } else { texte.to_string() };
if champ_actif && curseur_visible { affiche.push('|'); }
                                        m.ui_text(px + 208.0, row_y + 4.0, &affiche, 13.0, [1.0, 1.0, 1.0, 1.0]);
                                        // Boutons : remettre par défaut / supprimer.
                                        let b1x = px + pw - 68.0;
                                        let b2x = px + pw - 40.0;
                                        let (mmx, mmy) = self.mouse_pos;
                                        let survol_b1 = mmx >= b1x && mmx <= b1x + 24.0 && mmy >= row_y && mmy <= row_y + 24.0;
                                        let survol_b2 = mmx >= b2x && mmx <= b2x + 24.0 && mmy >= row_y && mmy <= row_y + 24.0;
                                        let fond_b1 = if survol_b1 { [0.3, 0.34, 0.52, 1.0] } else { [0.22, 0.22, 0.32, 0.95] };
                                        let fond_b2 = if survol_b2 { [0.45, 0.25, 0.25, 1.0] } else { [0.28, 0.15, 0.15, 0.95] };
                                        m.ui_rect(b1x, row_y, 24.0, 24.0, fond_b1);
                                        m.ui_rect(b2x, row_y, 24.0, 24.0, fond_b2);
                                        m.ui_text(b1x + 7.0, row_y + 4.0, "R", 13.0, [1.0, 1.0, 1.0, 1.0]);
                                        m.ui_text(b2x + 7.0, row_y + 4.0, "X", 13.0, [1.0, 1.0, 1.0, 1.0]);
                                        if survol_b1 {
                                            Self::dessiner_infobulle_survol(m, mmx, mmy, "Mettre le raccourci par défaut");
                                        }
                                        if survol_b2 {
                                            Self::dessiner_infobulle_survol(m, mmx, mmy, "Supprimer le raccourci");
                                        }
                                    }
                                    cy += 28.0;
                                }
                                cy += 6.0;
                            }
                        }
                        // Fin du découpage du contenu.
                        m.ui_clip_retirer();
                        // Barre de défilement.
                        if total_h > visible_h {
                            let track_x = px + pw - 14.0;
                            m.ui_rect(track_x, content_top, 6.0, visible_h, [0.15, 0.15, 0.22, 0.9]);
                            let ratio = visible_h / total_h;
                            let bar_h = (visible_h * ratio).max(20.0);
                            let bar_y = content_top + (scroll / max_scroll) * (visible_h - bar_h);
                            m.ui_rect(track_x, bar_y, 6.0, bar_h, [0.45, 0.45, 0.6, 0.95]);
                            // Métriques pour le glissement.
                            self.options_track_x = track_x;
                            self.options_track_y = content_top;
                            self.options_track_h = visible_h;
                        } else {
                            self.options_track_x = 0.0;
                            self.options_track_y = 0.0;
                            self.options_track_h = 0.0;
                        }
                        // Bouton Fermer.
                        let bw = 120.0f32;
                        let bh = 32.0f32;
                        let bx = px + (pw - bw) / 2.0;
                        let by = py + ph - bh - 16.0;
                        let (mmx, mmy) = self.mouse_pos;
                        let survol_fermer = mmx >= bx && mmx <= bx + bw && mmy >= by && mmy <= by + bh;
                        let fond_fermer = if survol_fermer { [0.3, 0.34, 0.52, 1.0] } else { [0.22, 0.22, 0.32, 1.0] };
                        m.ui_rect(bx, by, bw, bh, fond_fermer);
                        let twf = m.ui_text_largeur("Fermer", 14.0);
                        m.ui_text(bx + (bw - twf) / 2.0, by + m.ui_decalage_vertical(14.0, bh), "Fermer", 14.0, [1.0, 1.0, 1.0, 1.0]);
                    }
                }
                // Glisser-déposer d'un sort : affichage flottant.
                if let Some(m) = self.moteur.as_mut() {
                    if let Some(d) = &self.drag_sort {
                        let cell = 30.0f32;
                        let fx = d.mx - d.grab_x;
                        let fy = d.my - d.grab_y;
                        m.ui_rect(fx, fy, cell, cell, [0.15, 0.15, 0.3, 0.95]);
                        m.ui_text(fx + 2.0, fy + 14.0, &d.nom, 8.0, [1.0, 1.0, 1.0, 1.0]);
                    }
                }

                // Dessin différé des infobulles (au-dessus de tout).
                if let Some(m) = self.moteur.as_mut() {
                    let draws = std::mem::take(&mut m.ui_post_draws);
                    for draw in draws {
                        draw(m);
                    }
                }

                // Rendu
                if let Some(m) = self.moteur.as_mut() {
                    let mut cases = Vec::new();
                    let h = self.carte.hauteur as i32;
                    for y in 0..(self.carte.hauteur as i32) {
                        for x in 0..(self.carte.largeur as i32) {
                            let t = self.carte.case(&Position::nouveau(x, y)).unwrap_or(TypeCase::Herbe);
                            cases.push((x, (h - 1) - y, t));
                        }
                    }
                    let joueur_render = (self.hero_visuel.0, (h - 1) as f32 - self.hero_visuel.1);
                    let monstre_render = match self.mode {
                        Mode::Exploration => self.monstre_pos.map(|p| (p.x as f32, (h - 1) as f32 - p.y as f32)),
                        Mode::Combat => Some((self.monstre_visuel.0, (h - 1) as f32 - self.monstre_visuel.1)),
                        Mode::Multijoueur => None,
                    };
                    // extra cubes: editor cursor
                    let mut extra: Vec<(f32, f32, [f32; 3])> = Vec::new();
                    if self.mode_editeur {
                        extra.push((self.cursor.x as f32, (h - 1) as f32 - self.cursor.y as f32, [1.0, 1.0, 0.0]));
                    }
                    // Surbrillance des cases atteignables en combat.
                    let mut surbrillance: Vec<(i32, i32)> = Vec::new();
                    let mut couleur_surbrillance = [0.30, 0.62, 0.16];
                    let mut surbrillance2: Vec<(i32, i32)> = Vec::new();
                    let mut couleur_surbrillance2 = [0.90, 0.20, 0.20];
                    // Case survolée par la souris (destination PM / cible de sort).
                    let mut survol: Vec<(i32, i32)> = Vec::new();
                    let mut couleur_survol = [1.0, 1.0, 1.0];
                    if self.mode == Mode::Combat && !self.partie.combat_termine && !self.partie.placement_termine {
                        for p in self.partie.cases_de_placement_heros(&self.carte) {
                            surbrillance.push((p.x, (h - 1) - p.y));
                        }
                        couleur_surbrillance = [0.20, 0.40, 0.90];
                        for p in self.partie.cases_de_placement_monstre(&self.carte) {
                            surbrillance2.push((p.x, (h - 1) - p.y));
                        }
                        couleur_surbrillance2 = [0.90, 0.20, 0.20];
                    } else if self.mode == Mode::Combat && !self.partie.combat_termine && self.partie.placement_termine && self.partie.etat.est_tour_joueur() {
                        if self.sort_selectionne {
                            // Pendant un déplacement en cours, la portée (PO) est
                            // affichée sur la case d'arrivée finale (voir bloc
                            // plus bas) : on évite un double halo autour de la
                            // position intermédiaire du héros.
                            if !self.anim_en_cours {
                                for p in self.partie.cases_de_sort(&self.carte) {
                                    surbrillance.push((p.x, (h - 1) - p.y));
                                }
                                // Portée (PO) : violet, couleur du badge PO.
                                couleur_surbrillance = [0.54, 0.24, 0.82];
                            }
                        } else {
                            for p in self.partie.cases_de_deplacement(&self.carte) {
                                surbrillance.push((p.x, (h - 1) - p.y));
                            }
                            couleur_surbrillance = [0.30, 0.62, 0.16];
                        }
                    }
                    // Case survolée par la souris : mise en surbrillance si elle
                    // fait partie de la zone active (PM / sort / placement).
                    if let Some(pos_brut) = App::case_sous_souris(m, self.mouse_pos.0, self.mouse_pos.1) {
                            let pos = Position::nouveau(pos_brut.x, self.carte.hauteur as i32 - 1 - pos_brut.y);
                            if self.carte.est_dans(&pos) {
                                let dans_zone = if self.mode == Mode::Combat && !self.partie.combat_termine && !self.partie.placement_termine {
                                    self.partie.cases_de_placement_heros(&self.carte).contains(&pos)
                                } else if self.mode == Mode::Combat && !self.partie.combat_termine && self.partie.placement_termine && self.partie.etat.est_tour_joueur() {
                                    if self.sort_selectionne {
                                        self.partie.cases_de_sort(&self.carte).contains(&pos)
                                    } else {
                                        self.partie.cases_de_deplacement(&self.carte).contains(&pos)
                                    }
                                } else {
                                    false
                                };
                                if dans_zone {
                                    if self.mode == Mode::Combat && !self.partie.combat_termine && !self.partie.placement_termine {
                                        survol.push((pos.x, (h - 1) - pos.y));
                                        couleur_survol = [0.40, 0.70, 1.00];
                                    } else if self.sort_selectionne {
                                        // Prévisualisation en rouge de la zone d'effet du sort
                                        // centrée sur la case survolée (sans tuile orange).
                                        for p in cases_dans_zone(&pos, &self.partie.sort.forme, self.partie.sort.taille_zone, &self.carte) {
                                            surbrillance2.push((p.x, (h - 1) - p.y));
                                        }
                                        couleur_surbrillance2 = [0.90, 0.20, 0.20];
                                    } else {
                                        survol.push((pos.x, (h - 1) - pos.y));
                                        couleur_survol = [0.35, 0.95, 0.45];
                                    }
                                }
                            }
                    }
                    // Pendant un déplacement en cours, prévisualiser la zone du sort
                    // sur la case d'arrivée, en plus du survol de la souris.
                    if self.sort_selectionne && self.anim_en_cours {
                        // Case d'arrivée finale : celle cliquée pour le
                        // déplacement (ou la nouvelle cible en attente), pas la
                        // position intermédiaire du héros.
                        let dest = self
                            .cible_en_attente
                            .unwrap_or_else(|| self.chemin_anim.last().copied().unwrap_or(self.partie.pos_heros));
                        for p in cases_dans_zone(&dest, &self.partie.sort.forme, self.partie.sort.taille_zone, &self.carte) {
                            surbrillance2.push((p.x, (h - 1) - p.y));
                        }
                        couleur_surbrillance2 = [0.90, 0.20, 0.20];
                        // Prévisualisation de la PO (portée de lancement) sur la
                        // case d'arrivée finale : mêmes cases que si le héros
                        // était déjà à destination.
                        for p in self.partie.cases_de_sort_depuis(&self.carte, &dest) {
                            surbrillance.push((p.x, (h - 1) - p.y));
                        }
                        couleur_surbrillance = [0.54, 0.24, 0.82];
                    }
                    // Sorties de la carte courante.
                    let sorties: Vec<(i32, i32)> = self.carte.sorties.iter().map(|s| (s.x, (h - 1) - s.y)).collect();
                    m.rendre_frame(&cases, joueur_render, monstre_render, &extra, &surbrillance, couleur_surbrillance, &surbrillance2, couleur_surbrillance2, &survol, couleur_survol, &sorties);
                }

                if let Some(w) = self.window.as_ref() { w.request_redraw(); }
                self.mettre_a_jour_titre();
            }
            _ => {}
        }
    }
}

fn main() {
    let cartes_dispo = lister_cartes();
    let index_carte: usize = 0;
    let carte = App::nouvelle_carte(&cartes_dispo, index_carte);
    let carte_chemin = if cartes_dispo.is_empty() { String::new() } else { cartes_dispo[0].clone() };
    let monstre_pos = Some(carte.position_spawn_monstre());
    let heros = Heros::charger(CHEMIN_SAUVEGARDE).unwrap_or_else(|_| Heros::avec_classe("Dev"));
    let objets = charger_objets();
    let partie = Partie::nouvelle();
    let mut modules = ModulesHud::nouveau();
    modules.afficher(Module::MicroMenu, true);
    // Chargement des raccourcis de la barre rapide.
    let mut options_raccourcis: [String; 12] = Default::default();
    let mut options_raccourcis2: [String; 12] = Default::default();
    let mut options_raccourcis3: [String; 12] = Default::default();
    let mut options_raccourci_corps_a_corps: String = "²".to_string();
    let mut options_raccourci_fin_de_tour: String = "Espace".to_string();
    let mut options_raccourci_fiche_carac: String = "C".to_string();
    let mut options_raccourci_ouvrir_inventaire: String = "I".to_string();
    if let Ok(contenu) = std::fs::read_to_string("raccourcis.json") {
        if let Ok(vals) = serde_json::from_str::<Vec<String>>(&contenu) {
            if vals.len() >= 40 {
                // Nouveau format : 12 + 12 + 12 + 4.
                for (i, v) in vals.iter().enumerate().take(12) {
                    options_raccourcis[i] = v.clone();
                }
                for (i, v) in vals.iter().enumerate().skip(12).take(12) {
                    options_raccourcis2[i - 12] = v.clone();
                }
                for (i, v) in vals.iter().enumerate().skip(24).take(12) {
                    options_raccourcis3[i - 24] = v.clone();
                }
                if let Some(v) = vals.get(36) {
                    if !v.trim().is_empty() { options_raccourci_corps_a_corps = v.clone(); }
                }
                if let Some(v) = vals.get(37) {
                    if !v.trim().is_empty() { options_raccourci_fin_de_tour = v.clone(); }
                }
                if let Some(v) = vals.get(38) {
                    if !v.trim().is_empty() { options_raccourci_fiche_carac = v.clone(); }
                }
                if let Some(v) = vals.get(39) {
                    if !v.trim().is_empty() { options_raccourci_ouvrir_inventaire = v.clone(); }
                }
            } else if vals.len() >= 28 {
                // Format 12 + 12 + 4.
                for (i, v) in vals.iter().enumerate().take(12) {
                    options_raccourcis[i] = v.clone();
                }
                for (i, v) in vals.iter().enumerate().skip(12).take(12) {
                    options_raccourcis2[i - 12] = v.clone();
                }
                if let Some(v) = vals.get(24) {
                    if !v.trim().is_empty() { options_raccourci_corps_a_corps = v.clone(); }
                }
                if let Some(v) = vals.get(25) {
                    if !v.trim().is_empty() { options_raccourci_fin_de_tour = v.clone(); }
                }
                if let Some(v) = vals.get(26) {
                    if !v.trim().is_empty() { options_raccourci_fiche_carac = v.clone(); }
                }
                if let Some(v) = vals.get(27) {
                    if !v.trim().is_empty() { options_raccourci_ouvrir_inventaire = v.clone(); }
                }
            } else {
                // Ancien format : 12 + 4.
                for (i, v) in vals.iter().enumerate().take(12) {
                    options_raccourcis[i] = v.clone();
                }
                if let Some(v) = vals.get(12) {
                    if !v.trim().is_empty() { options_raccourci_corps_a_corps = v.clone(); }
                }
                if let Some(v) = vals.get(13) {
                    if !v.trim().is_empty() { options_raccourci_fin_de_tour = v.clone(); }
                }
                if let Some(v) = vals.get(14) {
                    if !v.trim().is_empty() { options_raccourci_fiche_carac = v.clone(); }
                }
                if let Some(v) = vals.get(15) {
                    if !v.trim().is_empty() { options_raccourci_ouvrir_inventaire = v.clone(); }
                }
            }
        }
    }
    // Valeurs par défaut pour les slots 1 à 9.
    for i in 0..9usize {
        if options_raccourcis[i].trim().is_empty() {
            options_raccourcis[i] = (i + 1).to_string();
        }
    }
    // Valeurs par défaut pour les slots 10, 11 et 12.
    if options_raccourcis[9].trim().is_empty() { options_raccourcis[9] = "0".to_string(); }
    if options_raccourcis[10].trim().is_empty() { options_raccourcis[10] = ")".to_string(); }
    if options_raccourcis[11].trim().is_empty() { options_raccourcis[11] = "=".to_string(); }
    // Valeurs par défaut pour la ligne 2 : 12 touches de la première ligne de lettres.
    let defaut_ligne2 = ["A", "Z", "E", "R", "T", "Y", "U", "I", "O", "P", "^", "$"];
    for i in 0..12usize {
        if options_raccourcis2[i].trim().is_empty() {
            options_raccourcis2[i] = defaut_ligne2[i].to_string();
        }
    }
    // Valeurs par défaut pour la ligne 3 : 12 touches de la ligne du milieu (AZERTY).
    let defaut_ligne3 = ["Q", "S", "D", "F", "G", "H", "J", "K", "L", "M", "Ù", "*"];
    for i in 0..12usize {
        if options_raccourcis3[i].trim().is_empty() {
            options_raccourcis3[i] = defaut_ligne3[i].to_string();
        }
    }
    if options_raccourci_fin_de_tour.trim().is_empty() { options_raccourci_fin_de_tour = "Espace".to_string(); }
    if options_raccourci_fiche_carac.trim().is_empty() { options_raccourci_fiche_carac = "C".to_string(); }
    if options_raccourci_ouvrir_inventaire.trim().is_empty() { options_raccourci_ouvrir_inventaire = "I".to_string(); }
    // Chargement des emplacements de la barre de sorts.
    let mut barre_sorts: [Option<String>; 12] = [const { None }; 12];
    let mut barre_sorts2: [Option<String>; 12] = [const { None }; 12];
    let mut barre_sorts3: [Option<String>; 12] = [const { None }; 12];
    let mut barre_sorts_charge = false;
    if let Ok(contenu) = std::fs::read_to_string("barre_sorts.json") {
        if let Ok(vals) = serde_json::from_str::<Vec<Option<String>>>(&contenu) {
            if vals.len() >= 36 {
                for i in 0..12usize { barre_sorts[i] = vals[i].clone(); }
                for i in 0..12usize { barre_sorts2[i] = vals[12 + i].clone(); }
                for i in 0..12usize { barre_sorts3[i] = vals[24 + i].clone(); }
            } else if vals.len() >= 24 {
                for i in 0..12usize { barre_sorts[i] = vals[i].clone(); }
                for i in 0..12usize { barre_sorts2[i] = vals[12 + i].clone(); }
            } else {
                for (i, v) in vals.into_iter().enumerate().take(12) {
                    barre_sorts[i] = v;
                }
            }
            barre_sorts_charge = true;
        }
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
    if let Ok(contenu) = std::fs::read_to_string("preferences.json") {
        if let Ok(prefs) = serde_json::from_str::<PreferencesHud>(&contenu) {
            modules.appliquer_preferences(&prefs);
        }
    }
    let event_loop = EventLoop::new().unwrap();
    let mut app = App {
        moteur: None, window: None, carte, carte_chemin, cartes_dispo, index_carte,
        pos_joueur: Position::nouveau(0, 0), pos_spawn: Position::nouveau(0, 0), hero_visuel: (0.0, 0.0),
        chemin_anim: Vec::new(), etape_anim: 0, progression_anim: 0.0, anim_en_cours: false, cible_en_attente: None,
        monstre_pos,
        monstre_visuel: (0.0, 0.0), monstre_chemin_anim: Vec::new(), monstre_etape_anim: 0, monstre_progression_anim: 0.0, monstre_anim_en_cours: false, monstre_nouvelle_pos: None,
        fin_tour_demandee: false,
        mode_editeur: false, type_selectionne: TypeCase::Herbe, cursor: Position::nouveau(0, 0), ctrl_down: false, shift_down: false, alt_down: false,
        partie, heros, objets,
        modules,
        modif_carac: [0; 6], champ_carac: None, texte_champ: String::new(), champ_nouveau: false,
        message_jeu: "Explore la carte. Approche le monstre pour combattre !".to_string(),
        message_panneau: String::new(),
        chat_messages: Vec::new(), chat_dernier_seq: 0,
        chat_seq_counter: 0,
        chat_canaux_actifs: [true; 4],
        chat_texte_saisi: String::new(),
        chat_saisie_active: false,
        temps_ui: 0.0,
        chat_notif: [0; 4],
        chat_scroll: 0.0,
        chat_auto_scroll: true,
        chat_scroll_dragging: false,
        chat_msg_top: 0.0,
        chat_msg_h: 0.0,
        chat_max_scroll: 0.0,
        chat_track_x: 0.0,
        chat_track_y: 0.0,
        chat_track_h: 0.0,
        sort_selectionne: false,
        mode: Mode::Exploration,
        monstre_attente: 0.0, combat_retourne: false,
        client: None,
        dernier_instant: None, mouse_pos: (0.0, 0.0), zoom_camera: 1.0,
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
        options_track_x: 0.0,
        options_track_y: 0.0,
        options_track_h: 0.0,
        options_cat_general: [true; 4],
        options_cat_raccourcis: [true; 8],
        options_raccourcis,
        options_raccourcis2,
        options_raccourcis3,
        options_raccourci_corps_a_corps,
        options_raccourci_fin_de_tour,
        options_raccourci_fiche_carac,
        options_raccourci_ouvrir_inventaire,
        barre_sorts,
        barre_sorts2,
        barre_sorts3,
        drag_sort: None,
        sort_dragging: false,
        drag_start: (0.0, 0.0),
        options_raccourci_actif: None,
        options_texte_raccourci: String::new(),
        options_raccourci_nouveau: false,
        curseur_taille_badges_actif: false,
        placement_timer: 30.0,
        placement_timer_actif: true,
    };
    event_loop.run_app(&mut app).unwrap();
}
