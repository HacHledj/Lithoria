//! Lithoria — HUD : socle commun des « modules » (panneaux flottants).
//!
//! Un module est un cadre flottant que l'on peut déplacer par sa barre de
//! titre. Le micro menu est le premier module converti ; les autres sont
//! préparés ici (identifiant, titre, taille par défaut) en attendant leur
//! contenu.

use crate::moteur3d::Moteur3D;
use serde::{Deserialize, Serialize};

type RectF4 = (f32, f32, f32, f32);

/// Hauteur commune de la barre de titre d'un module.
pub const HAUTEUR_BARRE: f32 = 30.0;

/// Bornes, pas et valeur par défaut du curseur « Taille badges » (en %).
pub const TAILLE_BADGES_MIN: f32 = 50.0;
pub const TAILLE_BADGES_MAX: f32 = 200.0;
pub const TAILLE_BADGES_PAS: f32 = 5.0;
pub const TAILLE_BADGES_DEFAUT: f32 = 120.0;
/// Hauteur réservée au curseur « Taille badges » dans le menu d'options.
pub const HAUTEUR_CURSEUR_TAILLE_BADGES: f32 = 44.0;

/// Identifiant d'un module du HUD.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Module {
    MicroMenu,
    JaugesExperiences,
    SuiviQuetes,
    MiniCarte,
    Emotes,
    Chat,
    VieCaracteristiques,
    BarreSortsObjets,
    BarreSortsObjets2,
    Groupe,
    Alterations,
    FicheHeros,
    Sorts,
    Inventaire,
    Quetes,
    Metiers,
    Succes,
    Encyclopedie,
    Contacts,
    Guilde,
    Boutique,
    Cosmetiques,
    OrdreCombattants,
    FinDeTour,
}

impl Module {
    /// Tous les modules, dans l'ordre d'affichage.
    pub const TOUS: [Module; 10] = [
        Module::MicroMenu,
        Module::JaugesExperiences,
        Module::SuiviQuetes,
        Module::MiniCarte,
        Module::Emotes,
        Module::Chat,
        Module::VieCaracteristiques,
        Module::BarreSortsObjets,
        Module::Groupe,
        Module::Alterations,
    ];

    /// Modules visibles uniquement en combat.
    pub const COMBAT: [Module; 2] = [Module::OrdreCombattants, Module::FinDeTour];

    /// Panneaux du héros et fenêtres du micro menu.
    pub const PANNEAUX: [Module; 11] = [
        Module::FicheHeros,
        Module::Sorts,
        Module::Inventaire,
        Module::Quetes,
        Module::Metiers,
        Module::Succes,
        Module::Encyclopedie,
        Module::Contacts,
        Module::Guilde,
        Module::Boutique,
        Module::Cosmetiques,
    ];

    /// Boutons du micro menu : libellé et panneau ouvert par le bouton.
    pub const MICRO_BOUTONS: [(&'static str, Module); 11] = [
        ("Fiche", Module::FicheHeros),
        ("Sorts", Module::Sorts),
        ("Inventaire", Module::Inventaire),
        ("Quêtes", Module::Quetes),
        ("Métiers", Module::Metiers),
        ("Succès", Module::Succes),
        ("Encyclopédie", Module::Encyclopedie),
        ("Contacts", Module::Contacts),
        ("Guilde", Module::Guilde),
        ("Boutique", Module::Boutique),
        ("Cosmétiques", Module::Cosmetiques),
    ];

    /// Description discrète affichée en infobulle au survol du bouton du micro menu.
    pub fn description_bouton(&self) -> &'static str {
        match self {
            Module::FicheHeros => "Voir les caractéristiques du personnage",
            Module::Sorts => "Voir et gérer les sorts",
            Module::Inventaire => "Voir le sac et l'équipement",
            Module::Quetes => "Voir les quêtes en cours",
            Module::Metiers => "Voir les métiers",
            Module::Succes => "Voir les succès",
            Module::Encyclopedie => "Voir l'encyclopédie",
            Module::Contacts => "Voir la liste des contacts",
            Module::Guilde => "Voir la guilde",
            Module::Boutique => "Ouvrir la boutique",
            Module::Cosmetiques => "Voir les cosmétiques",
            Module::MicroMenu => "Afficher ou masquer le micro menu",
            Module::JaugesExperiences => "Afficher les jauges d'expérience",
            Module::SuiviQuetes => "Suivi des quêtes",
            Module::MiniCarte => "Afficher la mini carte",
            Module::Emotes => "Afficher les emotes",
            Module::Chat => "Ouvrir le chat",
            Module::VieCaracteristiques => "Afficher les caractéristiques de vie",
            Module::BarreSortsObjets => "Afficher les barres de sorts et d'objets",
            Module::BarreSortsObjets2 => "Afficher la deuxième barre de sorts",
            Module::Groupe => "Afficher le groupe",
            Module::Alterations => "Afficher les altérations",
            _ => "",
        }
    }

    /// Vrai si le module est un panneau (fenêtre fermable du micro menu).
    pub fn est_panneau(&self) -> bool {
        matches!(
            self,
            Module::FicheHeros
                | Module::Sorts
                | Module::Inventaire
                | Module::Quetes
                | Module::Metiers
                | Module::Succes
                | Module::Encyclopedie
                | Module::Contacts
                | Module::Guilde
                | Module::Boutique
                | Module::Cosmetiques
        )
    }

    /// Titre affiché dans la barre de titre.
    pub fn titre(&self) -> &'static str {
        match self {
            Module::MicroMenu => "Micro Menu",
            Module::JaugesExperiences => "Expériences : personnage et métiers",
            Module::SuiviQuetes => "Suivi de quêtes",
            Module::MiniCarte => "Mini carte",
            Module::Emotes => "Emotes",
            Module::Chat => "Chat",
            Module::VieCaracteristiques => "Vie",
            Module::BarreSortsObjets => "Barre de sort / Barre d'objet",
            Module::BarreSortsObjets2 => "Deuxième barre de sorts",
            Module::Groupe => "Groupe",
            Module::Alterations => "Altérations",
            Module::FicheHeros => "FICHE CARACTÉRISTIQUES",
            Module::Sorts => "SORTS",
            Module::Inventaire => "INVENTAIRE",
            Module::Quetes => "QUÊTES",
            Module::Metiers => "MÉTIERS",
            Module::Succes => "SUCCÈS",
            Module::Encyclopedie => "ENCYCLOPÉDIE",
            Module::Contacts => "CONTACTS",
            Module::Guilde => "GUILDE",
            Module::Boutique => "BOUTIQUE",
            Module::Cosmetiques => "COSMÉTIQUES",
            Module::OrdreCombattants => "ORDRE DES COMBATTANTS",
            Module::FinDeTour => "Fin de tour",
        }
    }

    /// Libellé court du bouton fixe du module (en haut à droite).
    pub fn libelle_bouton(&self) -> &'static str {
        match self {
            Module::MicroMenu => "Micro menu",
            Module::JaugesExperiences => "Expériences",
            Module::SuiviQuetes => "Suivi de quêtes",
            Module::MiniCarte => "Mini carte",
            Module::Emotes => "Emotes",
            Module::Chat => "Chat",
            Module::VieCaracteristiques => "Vie",
            Module::BarreSortsObjets => "Barres",
            Module::BarreSortsObjets2 => "Barre 2",
            Module::Groupe => "Groupe",
            Module::Alterations => "Altérations",
            _ => self.titre(),
        }
    }

    /// Taille par défaut (largeur, hauteur) du module.
    pub fn taille_par_defaut(&self) -> (f32, f32) {
        match self {
            Module::MicroMenu => (44.0, 40.0 + Module::MICRO_BOUTONS.len() as f32 * 40.0),
            Module::JaugesExperiences => (160.0, 54.0),
            Module::SuiviQuetes => (280.0, 180.0),
            Module::MiniCarte => (220.0, 220.0),
            Module::Emotes => (204.0, 168.0),
            Module::Chat => (340.0, 170.0),
            Module::VieCaracteristiques => (126.0, 118.0),
            Module::BarreSortsObjets => (416.0, 140.0),
            Module::BarreSortsObjets2 => (416.0, 140.0),
            Module::Groupe => (220.0, 130.0),
            Module::Alterations => (240.0, 90.0),
            Module::FicheHeros => (520.0, 575.0),
            Module::Sorts => (940.0, 610.0),
            Module::Inventaire => (660.0, 700.0),
            Module::Quetes => (760.0, 560.0),
            Module::Metiers => (700.0, 560.0),
            Module::Succes => (760.0, 560.0),
            Module::Encyclopedie => (820.0, 600.0),
            Module::Contacts => (480.0, 520.0),
            Module::Guilde => (680.0, 540.0),
            Module::Boutique => (760.0, 600.0),
            Module::Cosmetiques => (720.0, 580.0),
            Module::OrdreCombattants => (220.0, 90.0),
            Module::FinDeTour => (200.0, 110.0),
        }
    }
}

/// Poignée de redimensionnement d'un module.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PoigneeRedimensionnement {
    Gauche,
    Droite,
    Haut,
    Bas,
    HautGauche,
    HautDroite,
    BasGauche,
    BasDroite,
}

/// Action choisie dans le menu d'options d'un module.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActionMenu {
    BasculerVerrou,
    BasculerBarreReduite,
    BasculerDeuxiemeBarreSorts,
    ReinitialiserPosition,
    ReinitialiserTaille,
    Fermer,
}

pub struct ModuleHud {
    pub module: Module,
    pub position: (f32, f32),
    pub taille: (f32, f32),
    pub visible: bool,
    /// Vrai si le module est activé par son bouton fixe.
    pub actif: bool,
    /// Vrai une fois le module centré (ou déplacé) pour la première fois.
    pub positionnee: bool,
    /// Vrai si l'utilisateur a déplacé le module à la main.
    pub deplace: bool,
    /// Vrai si le module est verrouillé (pas de déplacement/redimensionnement).
    pub verrouille: bool,
    /// Vrai si la barre de titre est réduite à 7 px.
    pub barre_reduite: bool,
    /// Taille minimale du contenu (hors barre de titre) observée au rendu.
    pub min_contenu: (f32, f32),
    /// Taille des badges du module Vie, en pourcentage (100 = taille de base).
    pub taille_badges: f32,
    /// Vrai si la deuxième barre de sorts est activée pour ce module.
    pub barre_sorts_seconde: bool,
    /// Dernière position relative (0 à 1) d'un module déplacé, conservée quand
    /// la fenêtre devient trop petite pour le contenir.
    ancrage: (f32, f32),
}

// État de redimensionnement conservé dans ModulesHud (pas dans ModuleHud).

impl ModuleHud {
    /// Crée un module masqué à la position par défaut (40, 160).
    /// Au départ, seuls le micro menu et le module de vie sont actifs.
    pub fn nouveau(module: Module) -> Self {
        let actif = module == Module::MicroMenu
            || module == Module::VieCaracteristiques
            || module == Module::MiniCarte
            || module == Module::Chat;
        ModuleHud {
            module,
            position: (40.0, 160.0),
            taille: module.taille_par_defaut(),
            visible: actif,
            actif,
            positionnee: false,
            deplace: false,
            verrouille: false,
            barre_reduite: false,
            min_contenu: (0.0, 0.0),
            taille_badges: TAILLE_BADGES_DEFAUT,
            barre_sorts_seconde: false,
            ancrage: (0.0, 0.0),
        }
    }

    /// Replace un module déplacé à la main quand la fenêtre change de taille,
    /// en gardant sa position relative et en l'accrochant aux bords proches.
    pub fn repositionner_deplace(&mut self, ancienne: (f32, f32), nouvelle: (f32, f32)) {
        let relative = |position: f32, libre: f32, memoire: f32| {
            if libre <= 0.0 {
                return memoire;
            }
            let f = (position / libre).clamp(0.0, 1.0);
            if f < 0.01 {
                0.0
            } else if f > 0.99 {
                1.0
            } else {
                f
            }
        };
        let (w, h) = self.taille;
        self.ancrage = (
            relative(self.position.0, ancienne.0 - w, self.ancrage.0),
            relative(self.position.1, ancienne.1 - h, self.ancrage.1),
        );
        self.position = (
            self.ancrage.0 * (nouvelle.0 - w).max(0.0),
            self.ancrage.1 * (nouvelle.1 - h).max(0.0),
        );
    }

    /// Règle la taille des badges (en %), bornée et arrondie au pas, sans
    /// modifier la taille du module.
    pub fn regler_taille_badges(&mut self, pct: f32) {
        self.taille_badges = ((pct / TAILLE_BADGES_PAS).round() * TAILLE_BADGES_PAS)
            .clamp(TAILLE_BADGES_MIN, TAILLE_BADGES_MAX);
    }

    /// Définit la taille des badges du module Vie (en %), bornée et arrondie
    /// au pas. Le module Vie est agrandi s'il est trop petit pour les contenir.
    pub fn definir_taille_badges(&mut self, pct: f32) {
        self.regler_taille_badges(pct);
        if self.module == Module::VieCaracteristiques {
            let e = self.taille_badges / 100.0;
            let w_min = 99.0 * e + 4.0;
            let h_min = self.hauteur_barre() + 84.0 * e + 4.0;
            let (w, h) = self.taille;
            if w < w_min || h < h_min {
                let nw = w.max(w_min);
                let nh = h.max(h_min);
                self.position = (
                    (self.position.0 + (w - nw) / 2.0).max(0.0),
                    (self.position.1 + h - nh).max(0.0),
                );
                self.taille = (nw, nh);
            }
        }
    }

    /// Taille minimale du module selon son contenu.
    /// Utilise la taille de contenu observée au rendu si elle est connue,
    /// sinon des valeurs par défaut.
    pub fn taille_minimale(&self) -> (f32, f32) {
        let (min_w, min_h) = if self.min_contenu.0 > 0.0 && self.min_contenu.1 > 0.0 {
            self.min_contenu
        } else {
            match self.module {
                Module::MiniCarte => (10.0, 10.0),
                Module::VieCaracteristiques => {
                    let e = self.taille_badges / 100.0;
                    ((99.0 * e + 4.0).max(10.0), (84.0 * e + 4.0).max(10.0))
                }
                Module::JaugesExperiences => (160.0, 24.0),
                // Module sans contenu mesuré : pas de minimum imposé, la taille
                // sauvegardée est conservée telle quelle.
                _ => (10.0, 10.0),
            }
        };
        if self.barre_a_gauche() {
            (min_w + self.hauteur_barre(), min_h.max(7.0))
        } else {
            (min_w, (min_h + self.hauteur_barre()).max(7.0))
        }
    }

    /// Taille appliquée par « Réinitialiser la taille » : la taille minimale
    /// du contenu, recalculée à chaque appel pour suivre les évolutions du
    /// contenu.
    pub fn taille_reinitialisation(&self) -> (f32, f32) {
        self.taille_minimale()
    }

    /// Enregistre la taille minimale du contenu observée au rendu.
    pub fn enregistrer_min_contenu(&mut self, w: f32, h: f32) {
        if w > 0.0 && h > 0.0 {
            self.min_contenu = (w, h);
        }
    }

    /// Rectangle du module : (x, y, largeur, hauteur).
    pub fn rect(&self) -> (f32, f32, f32, f32) {
        (
            self.position.0,
            self.position.1,
            self.taille.0,
            self.taille.1,
        )
    }

    /// Vrai si le point (mx, my) est dans le module.
    pub fn contient(&self, mx: f32, my: f32) -> bool {
        let (x, y, w, h) = self.rect();
        mx >= x && mx <= x + w && my >= y && my <= y + h
    }

    /// Hauteur actuelle de la barre de titre du module.
    pub fn hauteur_barre(&self) -> f32 {
        if self.barre_reduite {
            7.0
        } else {
            HAUTEUR_BARRE
        }
    }

    /// Vrai si la barre de titre du module est placée à gauche (verticale).
    pub fn barre_a_gauche(&self) -> bool {
        self.module == Module::OrdreCombattants
    }

    /// Largeur de la barre de titre à gauche (0 si la barre est en haut).
    pub fn largeur_barre_gauche(&self) -> f32 {
        if self.barre_a_gauche() {
            self.hauteur_barre()
        } else {
            0.0
        }
    }

    /// Vrai si la taille minimale du contenu est mesurée automatiquement
    /// à partir des éléments réellement dessinés dans le module. Les modules
    /// à mise en page adaptative (contenu qui épouse la taille du module)
    /// gardent une taille minimale propre.
    pub fn min_contenu_auto(&self) -> bool {
        !matches!(
            self.module,
            Module::VieCaracteristiques
                | Module::JaugesExperiences
                | Module::FicheHeros
                | Module::Sorts
                | Module::Inventaire
                | Module::MiniCarte
                | Module::Chat
                | Module::FinDeTour
        )
    }

    /// Vrai si le point (mx, my) est dans la barre de titre du module.
    pub fn dans_barre(&self, mx: f32, my: f32) -> bool {
        let (x, y, w, h) = self.rect();
        if self.barre_a_gauche() {
            let lb = self.hauteur_barre();
            mx >= x && mx <= x + lb && my >= y && my <= y + h
        } else {
            mx >= x && mx <= x + w && my >= y && my <= y + self.hauteur_barre()
        }
    }

    /// Centre le module dans la fenêtre.
    pub fn centrer(&mut self, largeur_fenetre: f32, hauteur_fenetre: f32) {
        self.position = (
            (largeur_fenetre - self.taille.0) / 2.0,
            (hauteur_fenetre - self.taille.1) / 2.0,
        );
        self.positionnee = true;
        self.deplace = false;
    }

    /// Place le module centré en bas de la fenêtre.
    pub fn placer_en_bas_centre(&mut self, largeur_fenetre: f32, hauteur_fenetre: f32) {
        self.position = (
            (largeur_fenetre - self.taille.0) / 2.0,
            hauteur_fenetre - self.taille.1,
        );
        self.positionnee = true;
        self.deplace = false;
    }

    /// Place le module contre le bord droit de la fenêtre, centré en hauteur.
    pub fn placer_a_droite(&mut self, largeur_fenetre: f32, hauteur_fenetre: f32) {
        self.position = (
            largeur_fenetre - self.taille.0 - 10.0,
            (hauteur_fenetre - self.taille.1) / 2.0,
        );
        self.positionnee = true;
        self.deplace = false;
    }

    /// Place le module dans le coin inférieur droit de la fenêtre.
    pub fn placer_en_bas_droite(&mut self, largeur_fenetre: f32, hauteur_fenetre: f32) {
        self.position = (
            largeur_fenetre - self.taille.0,
            hauteur_fenetre - self.taille.1,
        );
        self.positionnee = true;
        self.deplace = false;
    }

    /// Place le module dans le coin inférieur gauche de la fenêtre.
    pub fn placer_en_bas_gauche(&mut self, _largeur_fenetre: f32, hauteur_fenetre: f32) {
        self.position = (0.0, hauteur_fenetre - self.taille.1);
        self.positionnee = true;
        self.deplace = false;
    }

    /// Place le module en haut au centre de la fenêtre, collé au bord supérieur.
    pub fn placer_en_haut_centre(&mut self, largeur_fenetre: f32, _hauteur_fenetre: f32) {
        self.position = ((largeur_fenetre - self.taille.0) / 2.0, 0.0);
        self.positionnee = true;
        self.deplace = false;
    }

    /// Place le module à gauche de l'écran, à 200 px du haut.
    pub fn placer_a_gauche_200(&mut self, _largeur_fenetre: f32, hauteur_fenetre: f32) {
        let y = 200.0_f32.min((hauteur_fenetre - self.taille.1).max(0.0));
        self.position = (0.0, y);
        self.positionnee = true;
        self.deplace = false;
    }

    /// Place le module juste à droite d'un autre module, en alignant les bas.
    pub fn placer_a_droite_de(
        &mut self,
        autre_position: (f32, f32),
        autre_taille: (f32, f32),
        largeur_fenetre: f32,
        hauteur_fenetre: f32,
    ) {
        let x = autre_position.0 + autre_taille.0 + 0.0;
        let y = autre_position.1 + autre_taille.1 - self.taille.1;
        let max_x = (largeur_fenetre - self.taille.0).max(0.0);
        let max_y = (hauteur_fenetre - self.taille.1).max(0.0);
        self.position = (x.clamp(0.0, max_x), y.clamp(0.0, max_y));
        self.positionnee = true;
        self.deplace = false;
    }

    /// Place le module juste à gauche d'un autre module, en alignant les bas.
    pub fn placer_a_gauche_de(
        &mut self,
        autre_position: (f32, f32),
        autre_taille: (f32, f32),
        largeur_fenetre: f32,
        hauteur_fenetre: f32,
    ) {
        let x = autre_position.0 - self.taille.0;
        let y = autre_position.1 + autre_taille.1 - self.taille.1;
        let max_x = (largeur_fenetre - self.taille.0).max(0.0);
        let max_y = (hauteur_fenetre - self.taille.1).max(0.0);
        self.position = (x.clamp(0.0, max_x), y.clamp(0.0, max_y));
        self.positionnee = true;
        self.deplace = false;
    }

    /// Dessine le fond, la barre de titre (titre centré), le bouton d'options
    /// et la croix de fermeture du module. Le bouton sous la souris est mis en
    /// surbrillance.
    pub fn dessiner_cadre(&self, moteur: &mut Moteur3D, souris: (f32, f32)) {
        let (x, y, w, h) = self.rect();
        let hb = self.hauteur_barre();
        let options = self.bouton_options();
        let survol_options = options.contient(souris.0, souris.1);
        moteur.ui_rect(x, y, w, h, [0.05, 0.05, 0.1, 0.95]);
        if self.barre_a_gauche() {
            // Barre de titre verticale à gauche, sans titre.
            moteur.ui_rect(x, y, hb, h, [0.15, 0.15, 0.3, 0.95]);
            options.dessiner_options_vertical_survol(moteur, survol_options);
            if let Some(croix) = self.bouton_fermer() {
                croix.dessiner_survol(moteur, croix.contient(souris.0, souris.1));
            }
            return;
        }
        moteur.ui_rect(x, y, w, hb, [0.15, 0.15, 0.3, 0.95]);
        options.dessiner_survol(moteur, survol_options);
        if let Some(croix) = self.bouton_fermer() {
            croix.dessiner_survol(moteur, croix.contient(souris.0, souris.1));
        }
        if !self.barre_reduite {
            let ty = y + moteur.ui_decalage_vertical(14.0, hb);
            moteur.ui_text_centre(
                x + w / 2.0,
                ty,
                self.module.titre(),
                14.0,
                [1.0, 1.0, 1.0, 1.0],
            );
        }
    }

    /// Boutons cliquables du module (pour l'instant ceux du micro menu).
    pub fn boutons(&self) -> Vec<Bouton> {
        match self.module {
            Module::MicroMenu => {
                let (x, y, _, _) = self.rect();
                Module::MICRO_BOUTONS
                    .iter()
                    .enumerate()
                    .map(|(i, (label, _))| {
                        Bouton::nouveau(
                            x + 6.0,
                            y + self.hauteur_barre() + 6.0 + i as f32 * 40.0,
                            32.0,
                            32.0,
                            label,
                        )
                    })
                    .collect()
            }
            _ => Vec::new(),
        }
    }

    /// Bouton de fermeture (croix) des panneaux du héros.
    pub fn bouton_fermer(&self) -> Option<Bouton> {
        if self.module.est_panneau() {
            let (x, y, w, _) = self.rect();
            let (by, bh) = if self.barre_reduite {
                (y, 7.0)
            } else {
                (y + 3.0, 24.0)
            };
            Some(Bouton::nouveau(x + w - 28.0, by, 24.0, bh, "X"))
        } else {
            None
        }
    }

    /// Bouton d'options (engrenage / trois points) à droite de la barre de titre.
    pub fn bouton_options(&self) -> Bouton {
        let (x, y, w, h) = self.rect();
        if self.barre_a_gauche() {
            // En bas de la barre de titre verticale.
            let lb = self.hauteur_barre();
            let (bx, by, bw, bh) = if self.barre_reduite {
                (x, y + h - 24.0, lb, 24.0)
            } else {
                (x + (lb - 24.0) / 2.0, y + h - 24.0 - 3.0, 24.0, 24.0)
            };
            return Bouton::nouveau(bx, by, bw, bh, "...");
        }
        let bx = if self.module.est_panneau() {
            x + w - 56.0
        } else {
            x + w - 32.0
        };
        // Le bouton rétrécit avec la barre réduite ; seuls les points gardent leur taille.
        let (by, bh) = if self.barre_reduite {
            (y, 7.0)
        } else {
            (y + 3.0, 24.0)
        };
        Bouton::nouveau(bx, by, 24.0, bh, "...")
    }

    /// Options disponibles pour ce module.
    pub fn options_menu(&self) -> Vec<(ActionMenu, &'static str)> {
        let mut items = Vec::new();
        if self.verrouille {
            items.push((ActionMenu::BasculerVerrou, "Déverrouiller"));
        } else {
            items.push((ActionMenu::BasculerVerrou, "Verrouiller"));
        }
        if self.barre_reduite {
            items.push((
                ActionMenu::BasculerBarreReduite,
                "Agrandir la barre de titre",
            ));
        } else {
            items.push((
                ActionMenu::BasculerBarreReduite,
                "Réduire la barre de titre",
            ));
        }
        items.push((
            ActionMenu::ReinitialiserPosition,
            "Réinitialiser la position",
        ));
        items.push((ActionMenu::ReinitialiserTaille, "Réinitialiser la taille"));
        if self.module == Module::BarreSortsObjets {
            if self.barre_sorts_seconde {
                items.push((
                    ActionMenu::BasculerDeuxiemeBarreSorts,
                    "Désactiver la deuxième barre de sorts",
                ));
            } else {
                items.push((
                    ActionMenu::BasculerDeuxiemeBarreSorts,
                    "Activer la deuxième barre de sorts",
                ));
            }
        }
        if self.module.est_panneau() {
            items.push((ActionMenu::Fermer, "Fermer"));
        }
        items
    }
}

/// Bouton cliquable à l'intérieur d'un module.
#[derive(Debug, Clone)]
pub struct Bouton {
    pub rect: (f32, f32, f32, f32),
    pub libelle: String,
    /// Compteur de notification affiché en badge rouge (0 = aucun badge).
    pub badge: u32,
}

impl Bouton {
    pub fn nouveau(x: f32, y: f32, largeur: f32, hauteur: f32, libelle: &str) -> Self {
        Bouton {
            rect: (x, y, largeur, hauteur),
            libelle: libelle.to_string(),
            badge: 0,
        }
    }

    /// Vrai si le point (mx, my) est sur le bouton.
    pub fn contient(&self, mx: f32, my: f32) -> bool {
        let (x, y, w, h) = self.rect;
        mx >= x && mx <= x + w && my >= y && my <= y + h
    }

    /// Dessine le bouton et son libellé.
    pub fn dessiner(&self, moteur: &mut Moteur3D) {
        self.dessiner_survol(moteur, false);
    }

    /// Dessine le bouton et son libellé ; le fond est éclairci si `survole`.
    pub fn dessiner_survol(&self, moteur: &mut Moteur3D, survole: bool) {
        let (x, y, w, h) = self.rect;
        let fond = if survole {
            [0.26, 0.3, 0.52, 0.95]
        } else {
            [0.15, 0.15, 0.3, 0.9]
        };
        moteur.ui_rect(x, y, w, h, fond);
        // Le libellé « ... » garde toujours sa taille, même dans une barre réduite.
        let (taille, decalage_x) = if self.libelle == "..." {
            (14.0, 8.0)
        } else if h < 10.0 {
            (6.0, 4.0)
        } else {
            (14.0, 8.0)
        };
        let mut ty = y + moteur.ui_decalage_vertical(taille, h);
        // Les trois points ont leur glyphe en bas de ligne : on remonte de 4 px pour les centrer.
        if self.libelle == "..." {
            ty -= 4.0;
        }
        moteur.ui_text(
            x + decalage_x,
            ty,
            &self.libelle,
            taille,
            [1.0, 1.0, 1.0, 1.0],
        );
    }

    /// Variante avec surbrillance au survol du bouton d'options vertical.
    pub fn dessiner_options_vertical_survol(&self, moteur: &mut Moteur3D, survole: bool) {
        let (x, y, w, h) = self.rect;
        let fond = if survole {
            [0.26, 0.3, 0.52, 0.95]
        } else {
            [0.15, 0.15, 0.3, 0.9]
        };
        moteur.ui_rect(x, y, w, h, fond);
        let cx = x + w / 2.0;
        for i in 0..3 {
            let ty = y + h / 2.0 - 18.5 + i as f32 * 6.0;
            moteur.ui_text_centre(cx, ty, ".", 14.0, [1.0, 1.0, 1.0, 1.0]);
        }
    }

    /// Dessine le bouton d'un module, coloré selon son état actif ; le fond
    /// est éclairci si `survole`.
    pub fn dessiner_etat(&self, moteur: &mut Moteur3D, actif: bool, survole: bool) {
        let (x, y, w, h) = self.rect;
        let fond = match (actif, survole) {
            (true, true) => [0.28, 0.58, 0.34, 0.98],
            (true, false) => [0.2, 0.45, 0.25, 0.95],
            (false, true) => [0.3, 0.3, 0.38, 0.98],
            (false, false) => [0.2, 0.2, 0.25, 0.95],
        };
        let texte = if actif {
            [1.0, 1.0, 1.0, 1.0]
        } else {
            [0.6, 0.6, 0.6, 1.0]
        };
        moteur.ui_rect(x, y, w, h, fond);
        let ty = y + moteur.ui_decalage_vertical(12.0, h);
        moteur.ui_text(x + 8.0, ty, &self.libelle, 12.0, texte);
    }
}

/// Largeur fixe d'un bouton de module selon son libellé.
pub fn largeur_bouton_fixe(libelle: &str) -> f32 {
    16.0 + libelle.chars().count() as f32 * 7.0
}

fn taille_badges_par_defaut() -> f32 {
    TAILLE_BADGES_DEFAUT
}

/// Ensemble des modules du HUD, avec le glissement en cours.
/// État sauvegardé d'un module.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModulePrefs {
    pub module: Module,
    pub position: (f32, f32),
    pub taille: (f32, f32),
    pub visible: bool,
    pub actif: bool,
    pub positionnee: bool,
    pub deplace: bool,
    #[serde(default)]
    pub verrouille: bool,
    #[serde(default)]
    pub barre_reduite: bool,
    #[serde(default = "taille_badges_par_defaut")]
    pub taille_badges: f32,
    #[serde(default)]
    pub barre_sorts_seconde: bool,
    #[serde(default)]
    pub ancrage: (f32, f32),
}

/// Préférences complètes du HUD.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PreferencesHud {
    #[serde(default)]
    pub modules: Vec<ModulePrefs>,
}

pub struct ModulesHud {
    modules: Vec<ModuleHud>,
    /// Affiche ou masque les boutons fixes des modules en haut à droite.
    boutons_modules_visibles: bool,
    /// Index du module glissé et décalage du clic dans son cadre.
    glissage: Option<(usize, (f32, f32))>,
    /// Redimensionnement en cours : (module, poignée, rect initial).
    pub redimensionnement: Option<(Module, PoigneeRedimensionnement, RectF4)>,
    /// Aperçu de l'emplacement magnétique pendant le glissement.
    apercu_glissement: Option<(f32, f32, f32, f32)>,
    /// Module dont le menu d'options est ouvert.
    pub menu_options: Option<Module>,
}

impl ModulesHud {
    /// Ajoute un module s'il n'est pas déjà présent (idempotent).
    pub fn ajouter_module(&mut self, module: Module) {
        if !self.contient_module(module) {
            self.modules.push(ModuleHud::nouveau(module));
        }
    }

    pub fn nouveau() -> Self {
        ModulesHud {
            // Tous les modules de l'énumération sont créés ici : `get` et
            // `get_mut` trouvent donc toujours leur cible. La deuxième barre
            // de sorts est optionnelle à l'affichage mais toujours instanciée.
            modules: Module::TOUS
                .iter()
                .chain(Module::PANNEAUX.iter())
                .chain(Module::COMBAT.iter())
                .chain(std::iter::once(&Module::BarreSortsObjets2))
                .map(|m| ModuleHud::nouveau(*m))
                .collect(),
            boutons_modules_visibles: true,
            glissage: None,
            redimensionnement: None,
            apercu_glissement: None,
            menu_options: None,
        }
    }

    /// Retourne le module demandé. Tous les modules de l'énumération sont
    /// toujours présents (voir `ModulesHud::nouveau`) ; le repli sur le
    /// premier module est inatteignable et supprime le panic gratuit.
    pub fn get(&self, module: Module) -> &ModuleHud {
        match self.try_get(module) {
            Some(m) => m,
            None => &self.modules[0],
        }
    }

    /// Retourne le module demandé s'il existe.
    pub fn try_get(&self, module: Module) -> Option<&ModuleHud> {
        self.modules.iter().find(|m| m.module == module)
    }

    /// Indique si un module optionnel (ajouté dynamiquement) est présent.
    pub fn contient_module(&self, module: Module) -> bool {
        self.modules.iter().any(|m| m.module == module)
    }

    /// Version mutable de `try_get`, sans panic.
    pub fn try_get_mut(&mut self, module: Module) -> Option<&mut ModuleHud> {
        self.modules.iter_mut().find(|m| m.module == module)
    }

    /// Retourne le module demandé en version mutable. Le repli sur le premier
    /// module est inatteignable (tous les modules sont toujours présents).
    pub fn get_mut(&mut self, module: Module) -> &mut ModuleHud {
        match self.modules.iter().position(|m| m.module == module) {
            Some(i) => &mut self.modules[i],
            None => &mut self.modules[0],
        }
    }

    pub fn iter_mut(&mut self) -> std::slice::IterMut<'_, ModuleHud> {
        self.modules.iter_mut()
    }

    pub fn visibles_mut(&mut self) -> impl Iterator<Item = &mut ModuleHud> {
        self.modules.iter_mut().filter(|m| m.visible)
    }

    /// Affiche ou masque un module.
    pub fn afficher(&mut self, module: Module, visible: bool) {
        self.get_mut(module).visible = visible;
    }

    /// Active ou désactive un module (bouton fixe en haut à droite).
    pub fn basculer_module(&mut self, module: Module) {
        let m = self.get_mut(module);
        m.actif = !m.actif;
        m.visible = m.actif;
    }

    /// Boutons fixes des modules, alignés en haut à droite de la fenêtre.
    /// Retourne (module, bouton, actif).
    /// Affiche ou masque la liste des boutons fixes des modules.
    pub fn boutons_modules_visibles(&self) -> bool {
        self.boutons_modules_visibles
    }

    /// Bascule l'affichage de la liste des boutons fixes des modules.
    pub fn basculer_boutons_modules(&mut self) {
        self.boutons_modules_visibles = !self.boutons_modules_visibles;
    }

    /// Rectangle du bouton carré qui affiche ou masque la liste des boutons
    /// fixes des modules (entre cette liste et le bouton Menu Principal).
    pub fn bouton_toggle_modules(&self, largeur_fenetre: f32) -> Bouton {
        let taille = 30.0;
        let x = largeur_fenetre - 5.0 - 150.0 - 6.0 - taille;
        let y = 5.0;
        let symbole = if self.boutons_modules_visibles {
            "-"
        } else {
            "+"
        };
        Bouton::nouveau(x, y, taille, taille, symbole)
    }

    pub fn boutons_fixes(&self, largeur_fenetre: f32) -> Vec<(Module, Bouton, bool)> {
        if !self.boutons_modules_visibles {
            return Vec::new();
        }
        let hauteur = 26.0;
        let y = 5.0;
        let marge = 5.0;
        let espace = 4.0;
        // Décalage pour laisser la place au bouton Menu Principal et au bouton
        // carré qui affiche ou masque la liste des boutons des modules.
        let mut x = largeur_fenetre - marge - 150.0 - 6.0 - 30.0 - 6.0;
        let mut boutons = Vec::new();
        for module in Module::TOUS.iter().rev() {
            let libelle = module.libelle_bouton();
            let w = self::largeur_bouton_fixe(libelle);
            x -= w;
            let actif = self.get(*module).actif;
            boutons.push((*module, Bouton::nouveau(x, y, w, hauteur, libelle), actif));
            x -= espace;
        }
        boutons.reverse();
        boutons
    }

    /// Active ou désactive le module dont le bouton fixe est sous (mx, my).
    /// Retourne vrai si un bouton a été cliqué.
    pub fn clic_bouton_fixe(&mut self, mx: f32, my: f32, largeur_fenetre: f32) -> bool {
        let cible = self
            .boutons_fixes(largeur_fenetre)
            .into_iter()
            .find(|(_, b, _)| b.contient(mx, my))
            .map(|(m, _, _)| m);
        if let Some(module) = cible {
            self.basculer_module(module);
            true
        } else {
            false
        }
    }

    /// Itère sur les modules visibles.
    pub fn visibles(&self) -> impl Iterator<Item = &ModuleHud> {
        self.modules.iter().filter(|m| m.visible)
    }

    /// Ferme le panneau dont la croix de fermeture est sous (mx, my).
    /// Retourne le module fermé.
    pub fn fermer_sous(&mut self, mx: f32, my: f32) -> Option<Module> {
        for i in (0..self.modules.len()).rev() {
            let m = &self.modules[i];
            if !m.visible {
                continue;
            }
            if let Some(b) = m.bouton_fermer()
                && b.contient(mx, my)
            {
                let module = m.module;
                self.modules[i].visible = false;
                return Some(module);
            }
        }
        None
    }

    /// Commence le glissement si le clic touche la barre de titre d'un module
    /// visible. Le dernier module de la liste (le plus en avant) est testé
    /// en premier. Retourne vrai si un glissement a démarré.
    pub fn commencer_glissement(&mut self, mx: f32, my: f32) -> bool {
        let mut trouve = None;
        for (i, m) in self.modules.iter().enumerate().rev() {
            if m.visible && !m.verrouille && m.dans_barre(mx, my) {
                trouve = Some((i, (mx - m.position.0, my - m.position.1)));
                break;
            }
        }
        if let Some(t) = trouve {
            self.glissage = Some(t);
            true
        } else {
            false
        }
    }

    /// Seuil de magnétisme, en pixels.
    const SEUIL_MAGNET: f32 = 20.0;

    /// Déplace le module en cours de glissement, sans sortir de la fenêtre.
    /// Le magnétisme est actif sauf si `magnetisme` est faux (CTRL maintenu).
    pub fn glisser(
        &mut self,
        mx: f32,
        my: f32,
        largeur_fenetre: f32,
        hauteur_fenetre: f32,
        magnetisme: bool,
    ) {
        if let Some((i, (ox, oy))) = self.glissage {
            let (w, h) = self.modules[i].taille;
            let ancien = self.modules[i].position;
            let mut x = mx - ox;
            let mut y = my - oy;
            let max_x = (largeur_fenetre - w).max(0.0);
            let max_y = (hauteur_fenetre - h).max(0.0);
            x = x.clamp(0.0, max_x);
            y = y.clamp(0.0, max_y);
            self.modules[i].position = (x, y);
            if (x, y) != ancien {
                self.modules[i].deplace = true;
                self.modules[i].positionnee = true;
            }
            if magnetisme {
                // Candidats d'aimantation : bords de la fenêtre et bords/centres des autres modules.
                let mut candidats_x = vec![0.0_f32, max_x];
                let mut candidats_y = vec![0.0_f32, max_y];
                for (j, autre) in self.modules.iter().enumerate() {
                    if j == i || !autre.visible {
                        continue;
                    }
                    let (ox, oy) = autre.position;
                    let (ow, oh) = autre.taille;
                    // Magnétisme local : on ne vise les bords d'un autre module
                    // que s'il est proche sur l'axe perpendiculaire.
                    let proche_vertical =
                        y + h + Self::SEUIL_MAGNET >= oy && oy + oh + Self::SEUIL_MAGNET >= y;
                    let proche_horizontal =
                        x + w + Self::SEUIL_MAGNET >= ox && ox + ow + Self::SEUIL_MAGNET >= x;
                    if proche_vertical {
                        candidats_x.push(ox);
                        candidats_x.push(ox + ow - w);
                        candidats_x.push(ox + ow);
                        candidats_x.push(ox - w);
                    }
                    if proche_horizontal {
                        candidats_y.push(oy);
                        candidats_y.push(oy + oh - h);
                        candidats_y.push(oy + oh);
                        candidats_y.push(oy - h);
                    }
                }
                let mut meilleur_x = x;
                let mut aimante_x = false;
                let mut meilleure_dist_x = Self::SEUIL_MAGNET;
                for c in candidats_x {
                    let c = c.clamp(0.0, max_x);
                    let d = (x - c).abs();
                    if d <= Self::SEUIL_MAGNET && d < meilleure_dist_x {
                        meilleure_dist_x = d;
                        meilleur_x = c;
                        aimante_x = true;
                    }
                }
                let mut meilleur_y = y;
                let mut aimante_y = false;
                let mut meilleure_dist_y = Self::SEUIL_MAGNET;
                for c in candidats_y {
                    let c = c.clamp(0.0, max_y);
                    let d = (y - c).abs();
                    if d <= Self::SEUIL_MAGNET && d < meilleure_dist_y {
                        meilleure_dist_y = d;
                        meilleur_y = c;
                        aimante_y = true;
                    }
                }
                if aimante_x || aimante_y {
                    self.apercu_glissement = Some((meilleur_x, meilleur_y, w, h));
                } else {
                    self.apercu_glissement = None;
                }
            } else {
                self.apercu_glissement = None;
            }
        }
    }

    /// Arrête le glissement en cours et applique l'emplacement magnétique.
    pub fn fin_glissement(&mut self) {
        if let Some((i, _)) = self.glissage {
            if let Some((x, y, _, _)) = self.apercu_glissement {
                self.modules[i].position = (x, y);
            }
            self.modules[i].deplace = true;
            self.modules[i].positionnee = true;
        }
        self.glissage = None;
        self.apercu_glissement = None;
    }

    /// Annule l'aperçu magnétique (CTRL maintenu).
    pub fn annuler_apercu(&mut self) {
        self.apercu_glissement = None;
    }

    /// Retourne l'aperçu magnétique en cours, s'il existe.
    pub fn apercu_glissement(&self) -> Option<(f32, f32, f32, f32)> {
        self.apercu_glissement
    }

    /// Vrai si un module est en cours de glissement.
    pub fn en_glissement(&self) -> bool {
        self.glissage.is_some()
    }

    const MARGE_REDIM: f32 = 8.0;

    /// Poignée de redimensionnement sous le point.
    fn poignee_pour(module: &ModuleHud, mx: f32, my: f32) -> Option<PoigneeRedimensionnement> {
        if !module.visible {
            return None;
        }
        let (x, y, w, h) = module.rect();
        let m = Self::MARGE_REDIM;
        let in_x = mx >= x - m && mx <= x + w + m;
        let in_y = my >= y - m && my <= y + h + m;
        if !in_x || !in_y {
            return None;
        }
        let on_left = (mx - x).abs() <= m;
        let on_right = (mx - (x + w)).abs() <= m;
        // Bord haut : uniquement au-dessus du module. La bande intérieure
        // appartient à la barre de titre (glissement), sinon un liseré sous
        // la barre réduite (7 px) restait en mode redimensionnement.
        let on_top = my <= y && y - my <= m;
        let on_bottom = (my - (y + h)).abs() <= m;
        // L'intérieur de la barre de titre reste une zone de glissement.
        if module.barre_a_gauche() {
            let lb = module.hauteur_barre();
            if mx >= x && mx <= x + lb && my > y + m && my < y + h - m {
                return None;
            }
        } else if my >= y && my <= y + module.hauteur_barre() && mx > x + m && mx < x + w - m {
            return None;
        }
        if on_top && on_left {
            Some(PoigneeRedimensionnement::HautGauche)
        } else if on_top && on_right {
            Some(PoigneeRedimensionnement::HautDroite)
        } else if on_bottom && on_left {
            Some(PoigneeRedimensionnement::BasGauche)
        } else if on_bottom && on_right {
            Some(PoigneeRedimensionnement::BasDroite)
        } else if on_left {
            Some(PoigneeRedimensionnement::Gauche)
        } else if on_right {
            Some(PoigneeRedimensionnement::Droite)
        } else if on_top {
            Some(PoigneeRedimensionnement::Haut)
        } else if on_bottom {
            Some(PoigneeRedimensionnement::Bas)
        } else {
            None
        }
    }

    /// Poignée sous le point (pour le curseur).
    pub fn poignee_sous(&self, mx: f32, my: f32) -> Option<PoigneeRedimensionnement> {
        // Si le point est à l'intérieur d'un module plus en avant, les modules
        // en arrière-plan sont masqués : pas de poignée de redimensionnement.
        if self.sous(mx, my).is_some() {
            return None;
        }
        self.modules.iter().rev().find_map(|m| {
            if m.visible {
                Self::poignee_pour(m, mx, my)
            } else {
                None
            }
        })
    }

    /// Commence un redimensionnement si le point touche un bord d'un module.
    pub fn commencer_redimensionnement(&mut self, mx: f32, my: f32) -> Option<Module> {
        // Si le point est à l'intérieur d'un module plus en avant, les modules
        // en arrière-plan sont masqués : pas de redimensionnement.
        if self.sous(mx, my).is_some() {
            return None;
        }
        for m in self.modules.iter().rev() {
            if !m.visible || m.verrouille {
                continue;
            }
            if let Some(poignee) = Self::poignee_pour(m, mx, my) {
                self.redimensionnement = Some((
                    m.module,
                    poignee,
                    (m.position.0, m.position.1, m.taille.0, m.taille.1),
                ));
                return Some(m.module);
            }
        }
        None
    }

    /// Applique le redimensionnement en cours.
    pub fn redimensionner(&mut self, mx: f32, my: f32, largeur_fenetre: f32, hauteur_fenetre: f32) {
        let Some((module, poignee, (ix, iy, iw, ih))) = self.redimensionnement else {
            return;
        };
        let (min_w, min_h) = self.get(module).taille_minimale();
        let mut x = ix;
        let mut y = iy;
        let mut w = iw;
        let mut h = ih;
        let right0 = ix + iw;
        let bottom0 = iy + ih;
        match poignee {
            PoigneeRedimensionnement::Droite => {
                w = (mx - x).max(min_w).min((largeur_fenetre - x).max(min_w));
            }
            PoigneeRedimensionnement::Gauche => {
                let new_x = mx.min(right0 - min_w);
                x = new_x.max(0.0);
                w = (right0 - x).max(min_w);
            }
            PoigneeRedimensionnement::Bas => {
                h = (my - y).max(min_h).min((hauteur_fenetre - y).max(min_h));
            }
            PoigneeRedimensionnement::Haut => {
                let new_y = my.min(bottom0 - min_h);
                y = new_y.max(0.0);
                h = (bottom0 - y).max(min_h);
            }
            PoigneeRedimensionnement::BasDroite => {
                w = (mx - x).max(min_w).min((largeur_fenetre - x).max(min_w));
                h = (my - y).max(min_h).min((hauteur_fenetre - y).max(min_h));
            }
            PoigneeRedimensionnement::BasGauche => {
                let new_x = mx.min(right0 - min_w);
                x = new_x.max(0.0);
                w = (right0 - x).max(min_w);
                h = (my - y).max(min_h).min((hauteur_fenetre - y).max(min_h));
            }
            PoigneeRedimensionnement::HautDroite => {
                w = (mx - x).max(min_w).min((largeur_fenetre - x).max(min_w));
                let new_y = my.min(bottom0 - min_h);
                y = new_y.max(0.0);
                h = (bottom0 - y).max(min_h);
            }
            PoigneeRedimensionnement::HautGauche => {
                let new_x = mx.min(right0 - min_w);
                x = new_x.max(0.0);
                w = (right0 - x).max(min_w);
                let new_y = my.min(bottom0 - min_h);
                y = new_y.max(0.0);
                h = (bottom0 - y).max(min_h);
            }
        }
        // Bornes fenêtre.
        if x + w > largeur_fenetre {
            w = (largeur_fenetre - x).max(min_w);
        }
        if y + h > hauteur_fenetre {
            h = (hauteur_fenetre - y).max(min_h);
        }
        if x < 0.0 {
            x = 0.0;
        }
        if y < 0.0 {
            y = 0.0;
        }
        let etat = self.get_mut(module);
        etat.position = (x, y);
        etat.taille = (w, h);
        etat.deplace = true;
        etat.positionnee = true;
    }

    /// Arrête le redimensionnement en cours.
    pub fn fin_redimensionnement(&mut self) {
        self.redimensionnement = None;
    }

    /// Vrai si un redimensionnement est en cours.
    pub fn en_redimensionnement(&self) -> bool {
        self.redimensionnement.is_some()
    }

    /// Exporte l'état actuel des modules.
    pub fn vers_preferences(&self) -> PreferencesHud {
        PreferencesHud {
            modules: self
                .modules
                .iter()
                .map(|m| ModulePrefs {
                    module: m.module,
                    position: m.position,
                    taille: m.taille,
                    visible: m.visible,
                    actif: m.actif,
                    positionnee: m.positionnee,
                    deplace: m.deplace,
                    verrouille: m.verrouille,
                    barre_reduite: m.barre_reduite,
                    taille_badges: m.taille_badges,
                    barre_sorts_seconde: m.barre_sorts_seconde,
                    ancrage: m.ancrage,
                })
                .collect(),
        }
    }

    /// Applique des préférences chargées.
    pub fn appliquer_preferences(&mut self, prefs: &PreferencesHud) {
        for saved in &prefs.modules {
            if let Some(m) = self.modules.iter_mut().find(|m| m.module == saved.module) {
                m.position = saved.position;
                m.taille = saved.taille;
                m.visible = saved.visible;
                m.actif = saved.actif;
                m.positionnee = saved.positionnee;
                m.deplace = saved.deplace;
                m.verrouille = saved.verrouille;
                m.barre_reduite = saved.barre_reduite;
                // La taille sauvegardée est déjà la taille affichée (barre
                // réduite comprise) : on la reprend telle quelle, sans jamais
                // redimensionner le module au chargement.
                m.taille = saved.taille;
                m.regler_taille_badges(saved.taille_badges);
                m.barre_sorts_seconde = saved.barre_sorts_seconde;
                m.ancrage = saved.ancrage;
            }
        }
    }

    /// Place un module à sa position par défaut dans la fenêtre. Les modules
    /// dépendants (Barre de sort après Vie, Emotes après Chat) se placent par
    /// rapport à la position réelle du module de référence.
    pub fn placer_par_defaut(&mut self, module: Module, largeur: f32, hauteur: f32) {
        let vie = {
            let v = self.get(Module::VieCaracteristiques);
            (v.position, v.taille)
        };
        let chat = {
            let c = self.get(Module::Chat);
            (c.position, c.taille)
        };
        let etat = self.get_mut(module);
        match module {
            Module::MicroMenu => etat.placer_a_droite(largeur, hauteur),
            Module::VieCaracteristiques => etat.placer_en_bas_centre(largeur, hauteur),
            Module::BarreSortsObjets => etat.placer_a_gauche_de(vie.0, vie.1, largeur, hauteur),
            Module::BarreSortsObjets2 => etat.placer_a_droite_de(vie.0, vie.1, largeur, hauteur),
            Module::Emotes => etat.placer_a_droite_de(chat.0, chat.1, largeur, hauteur),
            Module::MiniCarte => etat.placer_en_bas_droite(largeur, hauteur),
            Module::Chat => etat.placer_en_bas_gauche(largeur, hauteur),
            Module::SuiviQuetes => etat.placer_a_gauche_200(largeur, hauteur),
            Module::Alterations => etat.placer_en_haut_centre(largeur, hauteur),
            _ => etat.centrer(largeur, hauteur),
        }
    }

    /// Module dont le bouton d'options contient le point.
    pub fn bouton_options_sous(&self, mx: f32, my: f32) -> Option<Module> {
        self.modules
            .iter()
            .rev()
            .find(|m| m.visible && m.bouton_options().contient(mx, my))
            .map(|m| m.module)
    }

    /// Ouvre le menu d'options d'un module.
    pub fn ouvrir_menu_options(&mut self, module: Module) {
        self.menu_options = Some(module);
    }

    /// Ferme le menu d'options.
    pub fn fermer_menu_options(&mut self) {
        self.menu_options = None;
    }

    /// Retourne le module dont le menu d'options est ouvert.
    pub fn menu_options_ouvert(&self) -> Option<Module> {
        self.menu_options
    }

    /// Hauteur réservée en haut du menu d'options au curseur « Taille badges ».
    pub fn extra_menu_options(module: Module) -> f32 {
        if module == Module::VieCaracteristiques {
            HAUTEUR_CURSEUR_TAILLE_BADGES
        } else {
            0.0
        }
    }

    /// Rectangle de la piste du curseur « Taille badges » dans le menu d'options.
    pub fn rect_curseur_taille_badges(menu: (f32, f32, f32, f32)) -> (f32, f32, f32, f32) {
        let (mx, my, mw, _) = menu;
        (mx + 14.0, my + 30.0, mw - 28.0, 6.0)
    }

    /// Convertit une abscisse de souris en pourcentage de taille des badges.
    pub fn valeur_curseur_taille_badges(mx: f32, menu: (f32, f32, f32, f32)) -> f32 {
        let (tx, _, tw, _) = Self::rect_curseur_taille_badges(menu);
        let ratio = ((mx - tx) / tw.max(1.0)).clamp(0.0, 1.0);
        TAILLE_BADGES_MIN + ratio * (TAILLE_BADGES_MAX - TAILLE_BADGES_MIN)
    }

    /// Module du menu d'options dont la zone du curseur « Taille badges » est sous le point.
    pub fn curseur_taille_badges_sous(
        &self,
        mx: f32,
        my: f32,
        largeur: f32,
        hauteur: f32,
    ) -> Option<Module> {
        let module = self.menu_options?;
        if module != Module::VieCaracteristiques {
            return None;
        }
        let (x, y, w, _) = self.rect_menu_options(module, largeur, hauteur);
        let row_y = y + 4.0;
        if mx >= x + 4.0
            && mx <= x + w - 4.0
            && my >= row_y
            && my <= row_y + HAUTEUR_CURSEUR_TAILLE_BADGES
        {
            Some(module)
        } else {
            None
        }
    }

    /// Rectangle du menu d'options ouvert.
    pub fn rect_menu_options(
        &self,
        module: Module,
        largeur: f32,
        hauteur: f32,
    ) -> (f32, f32, f32, f32) {
        let m = self.get(module);
        let b = m.bouton_options();
        let (bx, by, _bw, bh) = b.rect;
        let items = m.options_menu();
        let menu_w = 220.0;
        let item_h = 24.0;
        let menu_h = items.len() as f32 * item_h + 8.0 + Self::extra_menu_options(module);
        let mut x = bx;
        let mut y = by + bh + 2.0;
        if x + menu_w > largeur {
            x = (largeur - menu_w).max(0.0);
        }
        if y + menu_h > hauteur {
            y = (by - menu_h - 2.0).max(0.0);
        }
        (x, y, menu_w, menu_h)
    }

    /// Index de l'item du menu sous le point, s'il y en a un.
    pub fn item_menu_options_sous(
        &self,
        mx: f32,
        my: f32,
        largeur: f32,
        hauteur: f32,
    ) -> Option<usize> {
        let module = self.menu_options?;
        let m = self.get(module);
        if !m.visible {
            return None;
        }
        let (x, y, w, _) = self.rect_menu_options(module, largeur, hauteur);
        if mx < x || mx > x + w || my < y {
            return None;
        }
        let items = m.options_menu();
        let item_h = 24.0;
        let debut = y + 4.0 + Self::extra_menu_options(module);
        if my < debut {
            return None;
        }
        let idx = ((my - debut) / item_h) as usize;
        if idx < items.len() && my <= debut + (idx as f32 + 1.0) * item_h {
            Some(idx)
        } else {
            None
        }
    }

    /// Retourne le module dont la barre de titre contient le point.
    pub fn module_de_barre(&self, mx: f32, my: f32) -> Option<Module> {
        self.modules
            .iter()
            .rev()
            .find(|m| m.visible && m.dans_barre(mx, my))
            .map(|m| m.module)
    }

    /// Retourne le module visible sous le point (le plus en avant).
    pub fn sous(&self, mx: f32, my: f32) -> Option<Module> {
        self.modules
            .iter()
            .rev()
            .find(|m| m.visible && m.contient(mx, my))
            .map(|m| m.module)
    }

    /// Met un module au premier plan (dernier dessiné).
    pub fn mettre_au_devant(&mut self, module: Module) {
        if let Some(i) = self.modules.iter().position(|m| m.module == module) {
            let m = self.modules.remove(i);
            self.modules.push(m);
        }
    }

    /// Met au premier plan le module visible sous (mx, my).
    /// Retourne le module mis au premier plan.
    pub fn mettre_au_devant_sous(&mut self, mx: f32, my: f32) -> Option<Module> {
        let module = self.sous(mx, my)?;
        self.mettre_au_devant(module);
        Some(module)
    }
}

// ============================================================
//  TESTS UNITAIRES
// ============================================================
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tous_les_modules_ont_un_titre_et_une_taille() {
        assert_eq!(Module::TOUS.len(), 10);
        for m in Module::TOUS {
            assert!(!m.titre().is_empty());
            let (w, h) = m.taille_par_defaut();
            assert!(w > 0.0 && h > 0.0);
        }
    }

    #[test]
    fn deuxieme_barre_de_sort_toujours_instanciee_sans_panic() {
        let mut hud = ModulesHud::nouveau();
        assert!(hud.contient_module(Module::BarreSortsObjets2));
        // get/get_mut ne paniquent pas et renvoient le bon module.
        assert_eq!(
            hud.get(Module::BarreSortsObjets2).module,
            Module::BarreSortsObjets2
        );
        assert_eq!(
            hud.get_mut(Module::BarreSortsObjets2).module,
            Module::BarreSortsObjets2
        );
        // Tous les modules de l'énumération sont présents (get ne peut pas paniquer).
        let tous = [
            Module::MicroMenu,
            Module::JaugesExperiences,
            Module::SuiviQuetes,
            Module::MiniCarte,
            Module::Emotes,
            Module::Chat,
            Module::VieCaracteristiques,
            Module::BarreSortsObjets,
            Module::BarreSortsObjets2,
            Module::Groupe,
            Module::Alterations,
            Module::FicheHeros,
            Module::Sorts,
            Module::Inventaire,
            Module::Quetes,
            Module::Metiers,
            Module::Succes,
            Module::Encyclopedie,
            Module::Contacts,
            Module::Guilde,
            Module::Boutique,
            Module::Cosmetiques,
            Module::OrdreCombattants,
            Module::FinDeTour,
        ];
        for m in tous {
            assert!(hud.try_get(m).is_some(), "module absent : {:?}", m);
        }
        // ajouter_module est idempotent : pas de doublon.
        let avant = hud.iter_mut().count();
        hud.ajouter_module(Module::BarreSortsObjets2);
        assert_eq!(hud.iter_mut().count(), avant);
    }

    #[test]
    fn glissement_par_la_barre_de_titre() {
        let mut hud = ModulesHud::nouveau();
        hud.afficher(Module::VieCaracteristiques, false);
        hud.afficher(Module::MiniCarte, false);
        hud.afficher(Module::Chat, false);
        hud.afficher(Module::MicroMenu, true);
        let pos = hud.get(Module::MicroMenu).position;
        // Clic dans la barre de titre (y + 10).
        assert!(hud.commencer_glissement(pos.0 + 20.0, pos.1 + 10.0));
        assert!(hud.en_glissement());
        hud.glisser(pos.0 + 120.0, pos.1 + 60.0, 10000.0, 10000.0, false);
        // Le décalage du clic est conservé : le module a bougé de (+100, +50).
        assert_eq!(
            hud.get(Module::MicroMenu).position,
            (pos.0 + 100.0, pos.1 + 50.0)
        );
        hud.fin_glissement();
        assert!(!hud.en_glissement());
    }

    #[test]
    fn clic_hors_barre_ne_glisse_pas() {
        let mut hud = ModulesHud::nouveau();
        hud.afficher(Module::MicroMenu, true);
        let pos = hud.get(Module::MicroMenu).position;
        // Clic dans le corps du module (pas la barre).
        assert!(!hud.commencer_glissement(pos.0 + 20.0, pos.1 + 60.0));
        assert!(!hud.en_glissement());
    }

    #[test]
    fn module_masque_ignore_par_les_clics() {
        let mut hud = ModulesHud::nouveau();
        hud.afficher(Module::MicroMenu, false);
        hud.afficher(Module::VieCaracteristiques, false);
        hud.afficher(Module::MiniCarte, false);
        hud.afficher(Module::Chat, false);
        let pos = hud.get(Module::MiniCarte).position;
        assert!(hud.sous(pos.0 + 20.0, pos.1 + 20.0).is_none());
        assert!(!hud.commencer_glissement(pos.0 + 20.0, pos.1 + 10.0));
    }

    #[test]
    fn boutons_micro_menu_cliquables() {
        let hud = ModulesHud::nouveau();
        let m = hud.get(Module::MicroMenu);
        let boutons = m.boutons();
        assert_eq!(boutons.len(), Module::MICRO_BOUTONS.len());
        for b in &boutons {
            let (x, y, w, h) = b.rect;
            assert!(b.contient(x + w / 2.0, y + h / 2.0));
            assert!(m.contient(x + w / 2.0, y + h / 2.0));
        }
        // Chaque bouton ouvre un panneau centré et fermable.
        for (_, module) in Module::MICRO_BOUTONS {
            assert!(module.est_panneau());
            assert!(Module::PANNEAUX.contains(&module));
        }
    }

    #[test]
    fn micro_menu_place_au_bord_droit() {
        let mut hud = ModulesHud::nouveau();
        let m = hud.get_mut(Module::MicroMenu);
        m.placer_a_droite(1000.0, 800.0);
        let (x, y, w, h) = m.rect();
        assert!(m.positionnee);
        assert_eq!(x, 1000.0 - w - 10.0);
        assert_eq!(y, (800.0 - h) / 2.0);
        assert!(x + w <= 1000.0 && x >= 0.0 && y >= 0.0 && y + h <= 800.0);
    }

    #[test]
    fn clic_met_le_module_au_premier_plan() {
        let mut hud = ModulesHud::nouveau();
        hud.afficher(Module::MicroMenu, false);
        hud.afficher(Module::VieCaracteristiques, false);
        hud.afficher(Module::MiniCarte, false);
        hud.afficher(Module::Chat, false);
        for p in [Module::FicheHeros, Module::Sorts, Module::Inventaire] {
            hud.afficher(p, true);
        }
        // Panneaux décalés pour que chacun ait une zone visible.
        hud.get_mut(Module::FicheHeros).position = (10.0, 10.0);
        hud.get_mut(Module::Sorts).position = (60.0, 40.0);
        hud.get_mut(Module::Inventaire).position = (110.0, 70.0);
        // Ordre de superposition : Fiche < Sorts < Inventaire.
        let ordre =
            |hud: &ModulesHud| -> Vec<Module> { hud.visibles().map(|m| m.module).collect() };
        assert_eq!(
            ordre(&hud),
            vec![Module::FicheHeros, Module::Sorts, Module::Inventaire]
        );
        // Clic sur une zone découverte de Fiche : Inventaire < Sorts < Fiche.
        assert_eq!(
            hud.mettre_au_devant_sous(30.0, 25.0),
            Some(Module::FicheHeros)
        );
        assert_eq!(
            ordre(&hud),
            vec![Module::Sorts, Module::Inventaire, Module::FicheHeros]
        );
        // Clic sur une zone découverte de Sorts : Inventaire < Fiche < Sorts.
        assert_eq!(hud.mettre_au_devant_sous(600.0, 50.0), Some(Module::Sorts));
        assert_eq!(
            ordre(&hud),
            vec![Module::Inventaire, Module::FicheHeros, Module::Sorts]
        );
        // Clic dans le vide : rien ne change.
        assert_eq!(hud.mettre_au_devant_sous(5.0, 5.0), None);
        assert_eq!(
            ordre(&hud),
            vec![Module::Inventaire, Module::FicheHeros, Module::Sorts]
        );
    }

    #[test]
    fn boutons_fixes_des_modules_en_haut_a_droite() {
        let mut hud = ModulesHud::nouveau();
        let boutons = hud.boutons_fixes(1000.0);
        // Un bouton par module, aucun pour les panneaux.
        assert_eq!(boutons.len(), Module::TOUS.len());
        for (m, b, _) in &boutons {
            assert!(Module::TOUS.contains(m));
            assert!(!m.est_panneau());
            let (x, y, w, h) = b.rect;
            assert!(x >= 0.0 && y == 5.0 && x + w <= 1000.0 - 5.0 + 0.01 && h > 0.0);
        }
        // Le dernier bouton touche le bord droit et les boutons ne se chevauchent pas.
        let dernier = &boutons[boutons.len() - 1].1.rect;
        assert!((dernier.0 + dernier.2 - (1000.0 - 5.0 - 150.0 - 6.0 - 30.0 - 6.0)).abs() < 0.01);
        for i in 1..boutons.len() {
            let a = boutons[i - 1].1.rect;
            let b = boutons[i].1.rect;
            assert!(a.0 + a.2 <= b.0);
        }
        // Au départ, le micro menu, le module de vie, la mini carte et le chat sont actifs.
        assert!(hud.get(Module::MicroMenu).actif);
        assert!(hud.get(Module::VieCaracteristiques).actif);
        assert!(hud.get(Module::MiniCarte).actif);
        assert!(hud.get(Module::Chat).actif);
        assert!(boutons.iter().all(|(m, _, actif)| {
            *actif
                == (*m == Module::MicroMenu
                    || *m == Module::VieCaracteristiques
                    || *m == Module::MiniCarte
                    || *m == Module::Chat)
        }));
        // Un clic sur le bouton Chat l'active, un second le désactive.
        let chat = boutons
            .iter()
            .find(|(m, _, _)| *m == Module::Chat)
            .unwrap()
            .1
            .rect;
        let (cx, cy) = (chat.0 + chat.2 / 2.0, chat.1 + chat.3 / 2.0);
        assert!(hud.clic_bouton_fixe(cx, cy, 1000.0));
        assert!(!hud.get(Module::Chat).actif && !hud.get(Module::Chat).visible);
        assert!(hud.clic_bouton_fixe(cx, cy, 1000.0));
        assert!(hud.get(Module::Chat).actif && hud.get(Module::Chat).visible);
        // Un clic hors des boutons ne change rien.
        assert!(!hud.clic_bouton_fixe(500.0, 500.0, 1000.0));
    }

    #[test]
    fn bouton_toggle_modules_affiche_masque() {
        let mut hud = ModulesHud::nouveau();
        // Par défaut, les boutons des modules sont affichés.
        assert!(hud.boutons_modules_visibles());
        assert_eq!(hud.boutons_fixes(1000.0).len(), Module::TOUS.len());
        // Le bouton carré affiche « - » quand la liste est visible.
        assert_eq!(hud.bouton_toggle_modules(1000.0).libelle, "-");
        // Basculer masque la liste et le pictogramme devient « + ».
        hud.basculer_boutons_modules();
        assert!(!hud.boutons_modules_visibles());
        assert!(hud.boutons_fixes(1000.0).is_empty());
        assert_eq!(hud.bouton_toggle_modules(1000.0).libelle, "+");
        // Un second basculement réaffiche la liste.
        hud.basculer_boutons_modules();
        assert!(hud.boutons_modules_visibles());
        assert_eq!(hud.boutons_fixes(1000.0).len(), Module::TOUS.len());
    }

    #[test]
    fn module_de_vie_centre_en_bas() {
        let mut hud = ModulesHud::nouveau();
        let m = hud.get_mut(Module::VieCaracteristiques);
        assert!(m.visible && m.actif);
        m.placer_en_bas_centre(1000.0, 800.0);
        let (x, y, w, h) = m.rect();
        assert!(m.positionnee);
        assert_eq!(x, (1000.0 - w) / 2.0);
        assert_eq!(y, 800.0 - h);
        assert!(x >= 0.0 && y >= 0.0 && x + w <= 1000.0 && y + h <= 800.0);
    }

    #[test]
    fn panneaux_centres_et_fermes_par_la_croix() {
        let mut hud = ModulesHud::nouveau();
        for p in Module::PANNEAUX {
            assert!(p.est_panneau());
            let m = hud.get_mut(p);
            m.centrer(1000.0, 800.0);
            assert!(m.positionnee);
            assert_eq!(
                m.position,
                ((1000.0 - m.taille.0) / 2.0, (800.0 - m.taille.1) / 2.0)
            );
            let pos = m.position;
            m.visible = true;
            let b = m.bouton_fermer().expect("croix de fermeture");
            let (bx, by, bw, bh) = b.rect;
            let (cx, cy) = (bx + bw / 2.0, by + bh / 2.0);
            // La croix est dans la barre de titre et dans le panneau.
            assert!(m.dans_barre(cx, cy));
            assert!(m.contient(cx, cy));
            assert_eq!(hud.fermer_sous(cx, cy), Some(p));
            assert!(!hud.get(p).visible);
            assert_eq!(hud.get(p).position, pos);
        }
        // Le micro menu n'a pas de croix de fermeture.
        assert!(hud.get(Module::MicroMenu).bouton_fermer().is_none());
    }

    #[test]
    fn curseur_taille_badges_pour_le_module_vie() {
        let mut hud = ModulesHud::nouveau();
        let labels: Vec<&str> = hud
            .get(Module::VieCaracteristiques)
            .options_menu()
            .into_iter()
            .map(|(_, l)| l)
            .collect();
        assert!(!labels.contains(&"Grands badges"));
        assert!(!labels.contains(&"Petits badges"));
        // Le menu du module Vie est plus haut pour accueillir le curseur.
        let autres = hud.rect_menu_options(Module::MiniCarte, 1000.0, 800.0);
        let vie = hud.rect_menu_options(Module::VieCaracteristiques, 1000.0, 800.0);
        assert_eq!(vie.3 - autres.3, HAUTEUR_CURSEUR_TAILLE_BADGES);
        // Valeur bornée, arrondie au pas de 5 %.
        let m = hud.get_mut(Module::VieCaracteristiques);
        m.definir_taille_badges(148.0);
        assert_eq!(m.taille_badges, 150.0);
        m.definir_taille_badges(10.0);
        assert_eq!(m.taille_badges, TAILLE_BADGES_MIN);
        m.definir_taille_badges(999.0);
        assert_eq!(m.taille_badges, TAILLE_BADGES_MAX);
        // Un petit module Vie est agrandi pour contenir les grands badges.
        m.taille = (100.0, 100.0);
        m.position = (900.0, 700.0);
        m.definir_taille_badges(180.0);
        assert!(m.taille.0 >= 99.0 * 1.8);
        assert_eq!(m.position.1 + m.taille.1, 800.0);
        // La piste du curseur convertit l'abscisse en pourcentage.
        let menu = (100.0, 100.0, 220.0, 200.0);
        let (tx, _, tw, _) = ModulesHud::rect_curseur_taille_badges(menu);
        assert!(
            (ModulesHud::valeur_curseur_taille_badges(tx, menu) - TAILLE_BADGES_MIN).abs() < 0.01
        );
        assert!(
            (ModulesHud::valeur_curseur_taille_badges(tx + tw, menu) - TAILLE_BADGES_MAX).abs()
                < 0.01
        );
    }

    #[test]
    fn chargement_ne_redimensionne_pas_le_module_vie() {
        let mut hud = ModulesHud::nouveau();
        let m = hud.get_mut(Module::VieCaracteristiques);
        m.taille_badges = 150.0;
        m.barre_reduite = true;
        m.position = (900.0, 600.0);
        m.taille = (200.0, 111.8);
        m.deplace = true;
        m.positionnee = true;
        let prefs = hud.vers_preferences();
        let mut hud2 = ModulesHud::nouveau();
        hud2.appliquer_preferences(&prefs);
        let v = hud2.get(Module::VieCaracteristiques);
        assert_eq!(v.taille, (200.0, 111.8));
        assert_eq!(v.position, (900.0, 600.0));
        assert_eq!(v.taille_badges, 150.0);
        // Le minimum respecte la hauteur de la barre réduite.
        let (_, min_h) = v.taille_minimale();
        assert!(min_h <= 7.0 + 84.0 * 1.5 + 4.0 + 0.01);
        assert!(min_h >= 7.0 + 84.0 * 1.5 + 4.0 - 0.01);
    }

    #[test]
    fn barre_de_sort_se_place_a_gauche_de_la_vie_deplacee() {
        let mut hud = ModulesHud::nouveau();
        let v = hud.get_mut(Module::VieCaracteristiques);
        v.position = (500.0, 400.0);
        v.taille = (150.0, 120.0);
        v.deplace = true;
        let b = hud.get_mut(Module::BarreSortsObjets);
        b.deplace = true;
        b.position = (10.0, 10.0);
        hud.placer_par_defaut(Module::BarreSortsObjets, 1400.0, 800.0);
        let b = hud.get(Module::BarreSortsObjets);
        assert_eq!(b.position, (500.0 - b.taille.0, 400.0 + 120.0 - b.taille.1));
        assert!(!b.deplace);
    }

    #[test]
    fn deuxieme_barre_de_sort_se_place_a_droite_de_la_vie() {
        let mut hud = ModulesHud::nouveau();
        hud.ajouter_module(Module::BarreSortsObjets2);
        let v = hud.get_mut(Module::VieCaracteristiques);
        v.position = (500.0, 400.0);
        v.taille = (150.0, 120.0);
        v.deplace = true;
        let b = hud.get_mut(Module::BarreSortsObjets2);
        b.deplace = true;
        b.position = (10.0, 10.0);
        hud.placer_par_defaut(Module::BarreSortsObjets2, 1400.0, 800.0);
        let b = hud.get(Module::BarreSortsObjets2);
        assert_eq!(b.position, (500.0 + 150.0, 400.0 + 120.0 - b.taille.1));
        assert!(!b.deplace);
    }

    #[test]
    fn preferences_conservent_position_et_taille() {
        let mut hud = ModulesHud::nouveau();
        let m = hud.get_mut(Module::Sorts);
        m.position = (123.0, 45.0);
        m.taille = (500.0, 400.0);
        m.deplace = true;
        m.positionnee = true;
        let j = hud.get_mut(Module::JaugesExperiences);
        j.barre_reduite = true;
        j.position = (10.0, 20.0);
        j.taille = (236.0, 80.0);
        let prefs = hud.vers_preferences();
        let mut hud2 = ModulesHud::nouveau();
        hud2.appliquer_preferences(&prefs);
        assert_eq!(hud2.get(Module::Sorts).position, (123.0, 45.0));
        assert_eq!(hud2.get(Module::Sorts).taille, (500.0, 400.0));
        assert_eq!(hud2.get(Module::JaugesExperiences).position, (10.0, 20.0));
        assert_eq!(hud2.get(Module::JaugesExperiences).taille, (236.0, 80.0));
    }

    #[test]
    fn module_plus_large_que_la_fenetre_retrouve_sa_place() {
        let mut m = ModuleHud::nouveau(Module::JaugesExperiences);
        m.position = (1442.0, 861.0);
        m.taille = (954.0, 31.0);
        m.repositionner_deplace((3840.0, 1009.0), (800.0, 600.0));
        assert_eq!(m.position.0, 0.0);
        // La place d'origine survit à un redémarrage en petite fenêtre.
        let mut hud = ModulesHud::nouveau();
        let cible = hud
            .modules
            .iter_mut()
            .find(|x| x.module == Module::JaugesExperiences)
            .unwrap();
        *cible = m;
        let prefs = hud.vers_preferences();
        let mut relance = ModulesHud::nouveau();
        relance.appliquer_preferences(&prefs);
        let m = relance
            .modules
            .iter_mut()
            .find(|x| x.module == Module::JaugesExperiences)
            .unwrap();
        m.repositionner_deplace((800.0, 600.0), (800.0, 600.0));
        m.repositionner_deplace((800.0, 600.0), (3840.0, 1009.0));
        assert!((m.position.0 - 1442.0).abs() < 0.1);
        assert!((m.position.1 - 861.0).abs() < 0.1);
    }

    #[test]
    fn barre_reduite_glisse_au_lieu_de_redimensionner() {
        let mut hud = ModulesHud::nouveau();
        hud.afficher(Module::MicroMenu, false);
        hud.afficher(Module::MiniCarte, false);
        hud.afficher(Module::Chat, false);
        let (x, y, w, _) = hud.get(Module::VieCaracteristiques).rect();
        hud.get_mut(Module::VieCaracteristiques).barre_reduite = true;
        let cx = x + w / 2.0;
        let cy = y + 3.0;
        // Le milieu de la barre réduite sert au glissement.
        assert_eq!(hud.poignee_sous(cx, cy), None);
        assert!(hud.commencer_redimensionnement(cx, cy).is_none());
        assert!(hud.commencer_glissement(cx, cy));
        hud.fin_glissement();
        // Le liseré juste sous la barre réduite (y+7 à y+8) ne redimensionne pas.
        assert_eq!(hud.poignee_sous(cx, y + 7.5), None);
        assert_eq!(hud.poignee_sous(cx, y + 7.0), None);
        assert!(hud.commencer_redimensionnement(cx, y + 7.5).is_none());
        // Le bord haut extérieur reste une poignée.
        assert_eq!(
            hud.poignee_sous(x - 2.0, y - 2.0),
            Some(PoigneeRedimensionnement::HautGauche)
        );
        assert_eq!(
            hud.poignee_sous(cx, y - 2.0),
            Some(PoigneeRedimensionnement::Haut)
        );
        // Barre de titre normale : le haut de la barre glisse, ne redimensionne pas.
        hud.get_mut(Module::VieCaracteristiques).barre_reduite = false;
        assert_eq!(hud.poignee_sous(cx, y + 4.0), None);
        assert_eq!(
            hud.poignee_sous(cx, y - 2.0),
            Some(PoigneeRedimensionnement::Haut)
        );
        hud.get_mut(Module::VieCaracteristiques).barre_reduite = true;
        // Le bord gauche reste une poignée de redimensionnement.
        assert_eq!(
            hud.poignee_sous(x - 2.0, y + 20.0),
            Some(PoigneeRedimensionnement::Gauche)
        );
        // Le bouton d'options rétrécit avec la barre réduite.
        let b = hud.get(Module::VieCaracteristiques).bouton_options();
        assert_eq!(b.rect.3, 7.0);
        hud.get_mut(Module::VieCaracteristiques).barre_reduite = false;
        let b = hud.get(Module::VieCaracteristiques).bouton_options();
        assert_eq!(b.rect.3, 24.0);
    }
}
