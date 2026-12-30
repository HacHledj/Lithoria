//! Lithoria — système de sorts : zones d'effet et calcul de dégâts.
//!
//! Ce module implémente les règles de combat du GDD :
//! - Les 5 formes de zone d'effet (Mono, Croix, Carre, Ligne, Disque).
//! - La formule de dégâts entière : 1 point de caractéristique = +1 % des
//!   dégâts du sort, puis bonus de niveau, réduite par la résistance et
//!   amplifiée en cas de critique. Le résultat est toujours un entier
//!   (partie entière de la division entière).
//!
//! ÉTAPE 9 : la zone ne colorie plus les cases non praticables (murs, eau,
//! menhirs en combat). Un mur reste donc "vide" dans la zone affichée.

use crate::{Contexte, Grille, Position};

/// Les 6 caractéristiques du GDD.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Caracteristique {
    Force,
    Agilite,
    Intelligence,
    Chance,
    Vitalite,
    Sagesse,
}

/// Les éléments du jeu, liés aux caractéristiques.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Element {
    Feu,
    Eau,
}

impl Element {
    /// Nom lisible de l'élément (ex. « Feu »).
    pub fn nom(&self) -> &'static str {
        match self {
            Element::Feu => "Feu",
            Element::Eau => "Eau",
        }
    }
}

impl Caracteristique {
    /// Élément lié à la caractéristique :
    /// Intelligence = Feu, Chance = Eau.
    pub fn element(&self) -> Option<Element> {
        match self {
            Caracteristique::Intelligence => Some(Element::Feu),
            Caracteristique::Chance => Some(Element::Eau),
            _ => None,
        }
    }
}

/// La forme de la zone d'effet d'un sort.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum FormeZone {
    Mono,
    Croix,
    Carre,
    Ligne,
    Disque,
}

impl FormeZone {
    /// Nom lisible de la forme (ex. « croix »).
    pub fn nom(&self) -> &'static str {
        match self {
            FormeZone::Mono => "mono",
            FormeZone::Croix => "croix",
            FormeZone::Carre => "carré",
            FormeZone::Ligne => "ligne",
            FormeZone::Disque => "disque",
        }
    }
}

/// Un sort du jeu.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Sort {
    pub nom: String,
    pub cout_pa: u32,
    pub portee_min: u32,
    pub portee_max: u32,
    #[serde(default = "default_forme")]
    pub forme: FormeZone,
    #[serde(default)]
    pub taille_zone: u32,
    pub degats_base: u32,
    pub caracteristique: Caracteristique,
    // Informations affichées dans l'infobulle.
    #[serde(default)]
    pub icone: String,
    #[serde(default = "default_rang")]
    pub rang: u32,
    #[serde(default)]
    pub lancable_en_ligne: bool,
    #[serde(default = "default_ligne_de_vue")]
    pub ligne_de_vue: bool,
    #[serde(default)]
    pub chance_critique: u32,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub effets: String,
    #[serde(default)]
    pub effets_critiques: String,
}

fn default_forme() -> FormeZone {
    FormeZone::Mono
}
fn default_rang() -> u32 {
    1
}
fn default_ligne_de_vue() -> bool {
    true
}

impl Sort {
    /// Le sort de départ du héros (données du GDD).
    pub fn boule_de_feu() -> Self {
        Sort {
            nom: "Boule de Feu".to_string(),
            cout_pa: 3,
            portee_min: 1,
            portee_max: 4,
            forme: FormeZone::Mono,
            taille_zone: 0,
            degats_base: 5,
            caracteristique: Caracteristique::Intelligence,
            icone: String::new(),
            rang: 1,
            lancable_en_ligne: false,
            ligne_de_vue: true,
            chance_critique: 5,
            description: "Lance une boule de feu sur la cible.".to_string(),
            effets: "Dégâts Feu 4.".to_string(),
            effets_critiques: "Dégâts x1,5.".to_string(),
        }
    }

    /// Contenu abstrait de l'infobulle du sort, indépendant du rendu.
    ///
    /// Tous les sorts ont une infobulle : les champs vides reçoivent une
    /// valeur de repli lisible (effets, effets critiques).
    pub fn infobulle(&self) -> InfobulleSort {
        let element = self
            .caracteristique
            .element()
            .map(|e| format!("{} ", e.nom()))
            .unwrap_or_default();
        let effets = if self.effets.trim().is_empty() {
            if self.forme == FormeZone::Mono {
                format!("Dégâts {}{}.", element, self.degats_base)
            } else {
                format!(
                    "Dégâts {}{}. Zone {} de {} cases.",
                    element,
                    self.degats_base,
                    self.forme.nom(),
                    self.taille_zone
                )
            }
        } else {
            self.effets.clone()
        };
        let effets_critiques = if self.effets_critiques.trim().is_empty() {
            "-".to_string()
        } else {
            self.effets_critiques.clone()
        };
        let vue = if self.ligne_de_vue {
            "avec ligne de vue"
        } else {
            "sans ligne de vue"
        };
        InfobulleSort {
            nom: self.nom.clone(),
            rang: format!("Rang {}", self.rang),
            cout: format!("Coût : {} PA", self.cout_pa),
            portee: format!("Portée : {} à {}", self.portee_min, self.portee_max),
            lancer: format!("Lançable {}", vue),
            critique: format!("Critique : {} %", self.chance_critique),
            description: self.description.clone(),
            effets,
            effets_critiques,
        }
    }

    /// Sort de zone : Blizzard (disque de rayon 3).
    pub fn blizzard() -> Self {
        Sort {
            nom: "Blizzard".to_string(),
            cout_pa: 4,
            portee_min: 0,
            portee_max: 6,
            forme: FormeZone::Disque,
            taille_zone: 3,
            degats_base: 8,
            caracteristique: Caracteristique::Chance,
            icone: String::new(),
            rang: 1,
            lancable_en_ligne: false,
            ligne_de_vue: true,
            chance_critique: 5,
            description: "Invoque une tempête de glace sur une zone circulaire.".to_string(),
            effets: "Dégâts Eau 6. Zone en disque de 3 cases.".to_string(),
            effets_critiques: "Dégâts x1,5.".to_string(),
        }
    }
}

/// Contenu abstrait d'une infobulle de sort, indépendant du rendu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InfobulleSort {
    pub nom: String,
    pub rang: String,
    pub cout: String,
    pub portee: String,
    pub lancer: String,
    pub critique: String,
    pub description: String,
    pub effets: String,
    pub effets_critiques: String,
}

/// Retourne TOUTES les cases touchées par la zone d'effet centrée sur
/// `centre`, filtrées pour rester dans la grille ET praticables en combat.
pub fn cases_dans_zone(
    centre: &Position,
    forme: &FormeZone,
    taille: u32,
    grille: &Grille,
) -> Vec<Position> {
    let t = taille as i32;
    let mut cases = Vec::new();

    // On ajoute une case si elle est dans la grille ET praticable en combat.
    let ajouter = |p: Position, cases: &mut Vec<Position>| {
        if grille.est_dans(&p)
            && grille
                .case(&p)
                .is_some_and(|ty| ty.est_praticable_dans(&Contexte::Combat))
        {
            cases.push(p);
        }
    };

    match forme {
        FormeZone::Mono => {
            ajouter(*centre, &mut cases);
        }
        FormeZone::Croix => {
            ajouter(*centre, &mut cases);
            for i in 1..=t {
                ajouter(Position::nouveau(centre.x - i, centre.y), &mut cases);
                ajouter(Position::nouveau(centre.x + i, centre.y), &mut cases);
                ajouter(Position::nouveau(centre.x, centre.y - i), &mut cases);
                ajouter(Position::nouveau(centre.x, centre.y + i), &mut cases);
            }
        }
        FormeZone::Carre => {
            for dx in -t..=t {
                for dy in -t..=t {
                    ajouter(Position::nouveau(centre.x + dx, centre.y + dy), &mut cases);
                }
            }
        }
        FormeZone::Ligne => {
            // Hypothèse : ligne horizontale (orientation à ajouter plus tard).
            for dx in -t..=t {
                ajouter(Position::nouveau(centre.x + dx, centre.y), &mut cases);
            }
        }
        FormeZone::Disque => {
            // Cercle de rayon t : cases dont la distance euclidienne au centre est <= t.
            for dx in -t..=t {
                for dy in -t..=t {
                    if dx * dx + dy * dy <= t * t {
                        ajouter(Position::nouveau(centre.x + dx, centre.y + dy), &mut cases);
                    }
                }
            }
        }
    }

    cases
}

/// Dégâts bruts avant résistance :
/// ⌊d_base × (100 + carac) / 100⌋ + ⌊niveau/5⌋
/// Chaque point de caractéristique augmente les dégâts du sort de 1 %.
/// La division entière garde la partie entière : le résultat est un entier.
pub fn degats_bruts(d_base: u32, carac: u32, niveau: u32) -> u32 {
    let base_avec_carac = (d_base as u64 * (100 + carac as u64)) / 100;
    (base_avec_carac + (niveau / 5) as u64) as u32
}

/// Application de la résistance r (en %) : ⌈d × (1 − r/100)⌉ en arithmétique entière.
pub fn appliquer_resistance(d: u32, r: u32) -> u32 {
    (d * (100 - r)).div_ceil(100)
}

/// Application du coup critique (×1,5) : ⌈d × 1,5⌉ = ⌈3d/2⌉ en arithmétique entière.
pub fn appliquer_critique(d: u32) -> u32 {
    (3 * d).div_ceil(2)
}

/// Chaîne complète : dégâts bruts → résistance → (critique éventuel).
pub fn calculer_degats(
    sort: &Sort,
    carac: u32,
    niveau: u32,
    resistance: u32,
    critique: bool,
) -> u32 {
    let brut = degats_bruts(sort.degats_base, carac, niveau);
    let apres_res = appliquer_resistance(brut, resistance);
    if critique {
        appliquer_critique(apres_res)
    } else {
        apres_res
    }
}

// ============================================================
//  TESTS UNITAIRES — valeurs recalculées À LA MAIN.
// ============================================================
#[cfg(test)]
mod tests {
    use super::*;
    use crate::TypeCase;

    fn grille_5x5() -> Grille {
        Grille::nouvelle(5, 5, TypeCase::Herbe)
    }

    // --- Zones d'effet ---

    #[test]
    fn croix_taille_1_a_5_cases() {
        let g = grille_5x5();
        let z = cases_dans_zone(&Position::nouveau(2, 2), &FormeZone::Croix, 1, &g);
        assert_eq!(z.len(), 5);
        assert!(z.contains(&Position::nouveau(1, 2)));
        assert!(z.contains(&Position::nouveau(2, 3)));
    }

    #[test]
    fn croix_taille_2_a_9_cases() {
        let g = grille_5x5();
        let z = cases_dans_zone(&Position::nouveau(2, 2), &FormeZone::Croix, 2, &g);
        assert_eq!(z.len(), 9);
        assert!(z.contains(&Position::nouveau(0, 2)));
        assert!(z.contains(&Position::nouveau(4, 2)));
    }

    #[test]
    fn croix_en_coin_est_bordee_par_la_grille() {
        let g = grille_5x5();
        let z = cases_dans_zone(&Position::nouveau(0, 0), &FormeZone::Croix, 2, &g);
        // (0,0),(1,0),(2,0),(0,1),(0,2) = 5 (les négatifs sortent).
        assert_eq!(z.len(), 5);
    }

    #[test]
    fn carre_taille_1_a_9_cases() {
        let g = grille_5x5();
        let z = cases_dans_zone(&Position::nouveau(2, 2), &FormeZone::Carre, 1, &g);
        assert_eq!(z.len(), 9);
        assert!(z.contains(&Position::nouveau(1, 1)));
        assert!(z.contains(&Position::nouveau(3, 3)));
    }

    #[test]
    fn disque_taille_2_a_13_cases() {
        let g = grille_5x5();
        let z = cases_dans_zone(&Position::nouveau(2, 2), &FormeZone::Disque, 2, &g);
        assert_eq!(z.len(), 13);
        assert!(z.contains(&Position::nouveau(0, 2)));
        assert!(z.contains(&Position::nouveau(4, 2)));
        assert!(z.contains(&Position::nouveau(2, 0)));
        assert!(z.contains(&Position::nouveau(2, 4)));
        // Un coin à distance euclidienne > 2 ne doit pas être inclus.
        assert!(!z.contains(&Position::nouveau(0, 0)));
    }

    #[test]
    fn carre_taille_0_est_mono() {
        let g = grille_5x5();
        let z = cases_dans_zone(&Position::nouveau(2, 2), &FormeZone::Carre, 0, &g);
        assert_eq!(z.len(), 1);
    }

    #[test]
    fn ligne_taille_2_a_5_cases_horizontales() {
        let g = grille_5x5();
        let z = cases_dans_zone(&Position::nouveau(2, 2), &FormeZone::Ligne, 2, &g);
        assert_eq!(z.len(), 5);
        assert!(z.contains(&Position::nouveau(0, 2)));
        assert!(z.contains(&Position::nouveau(4, 2)));
        assert!(!z.contains(&Position::nouveau(2, 1))); // pas vertical
    }

    // --- ÉTAPE 9 : la zone exclut les murs ---

    #[test]
    fn croix_ne_traverse_pas_les_murs() {
        let mut g = Grille::nouvelle(5, 5, TypeCase::Herbe);
        g.set_case(&Position::nouveau(3, 2), TypeCase::Mur); // mur à droite du centre
        let z = cases_dans_zone(&Position::nouveau(2, 2), &FormeZone::Croix, 2, &g);
        // Le mur (3,2) est EXCLU de la zone.
        assert!(!z.contains(&Position::nouveau(3, 2)));
        // 9 cases candidates - 1 mur = 8.
        assert_eq!(z.len(), 8);
        // (4,2) est herbe : elle reste incluse (on ne bloque pas la propagation
        // derrière un mur, on exclut juste la case mur elle-même).
        assert!(z.contains(&Position::nouveau(4, 2)));
    }

    // --- Dégâts ---

    #[test]
    fn degats_bruts_terre() {
        // d_base=5, carac=30 -> 5 x 130 / 100 = 6 (partie entière), niveau=20 -> 4 => 10
        assert_eq!(degats_bruts(5, 30, 20), 10);
    }

    #[test]
    fn degats_bruts_un_pourcent_par_point_de_caracteristique() {
        // d_base=5, carac=1 -> 5 x 101 / 100 = 5 (partie entière), sans niveau
        assert_eq!(degats_bruts(5, 1, 0), 5);
        // d_base=100, carac=1 -> 101
        assert_eq!(degats_bruts(100, 1, 0), 101);
        // d_base=100, carac=50 -> 150
        assert_eq!(degats_bruts(100, 50, 0), 150);
    }

    #[test]
    fn infobulle_boule_de_feu() {
        let i = Sort::boule_de_feu().infobulle();
        assert_eq!(i.nom, "Boule de Feu");
        assert_eq!(i.rang, "Rang 1");
        assert_eq!(i.cout, "Coût : 3 PA");
        assert_eq!(i.portee, "Portée : 1 à 4");
        assert_eq!(i.lancer, "Lançable avec ligne de vue");
        assert_eq!(i.critique, "Critique : 5 %");
        assert_eq!(i.effets, "Dégâts Feu 4.");
        assert_eq!(i.effets_critiques, "Dégâts x1,5.");
    }

    #[test]
    fn infobulle_toujours_remplie_meme_sans_donnees() {
        let mut s = Sort::blizzard();
        s.effets = String::new();
        s.effets_critiques = String::new();
        let i = s.infobulle();
        assert_eq!(i.effets, "Dégâts Eau 8. Zone disque de 3 cases.");
        assert_eq!(i.effets_critiques, "-");
    }

    #[test]
    fn resistance_partielle() {
        // 12 avec 25% de résist => 9
        assert_eq!(appliquer_resistance(12, 25), 9);
    }

    #[test]
    fn resistance_totale_annule_les_degats() {
        assert_eq!(appliquer_resistance(35, 100), 0);
    }

    #[test]
    fn critique_x1_5() {
        assert_eq!(appliquer_critique(9), 14);
        assert_eq!(appliquer_critique(35), 53);
        assert_eq!(appliquer_critique(0), 0);
    }

    #[test]
    fn chaine_complete_sans_critique() {
        let s = Sort {
            nom: "Boule de Feu".to_string(),
            cout_pa: 3,
            portee_min: 1,
            portee_max: 4,
            forme: FormeZone::Croix,
            taille_zone: 1,
            degats_base: 5,
            caracteristique: Caracteristique::Intelligence,
            icone: String::new(),
            rang: 1,
            lancable_en_ligne: false,
            ligne_de_vue: true,
            chance_critique: 5,
            description: String::new(),
            effets: String::new(),
            effets_critiques: String::new(),
        };
        assert_eq!(calculer_degats(&s, 30, 20, 25, false), 8);
    }

    #[test]
    fn chaine_complete_avec_critique() {
        let s = Sort {
            nom: "Boule de Feu".to_string(),
            cout_pa: 3,
            portee_min: 1,
            portee_max: 4,
            forme: FormeZone::Croix,
            taille_zone: 1,
            degats_base: 5,
            caracteristique: Caracteristique::Intelligence,
            icone: String::new(),
            rang: 1,
            lancable_en_ligne: false,
            ligne_de_vue: true,
            chance_critique: 5,
            description: String::new(),
            effets: String::new(),
            effets_critiques: String::new(),
        };
        assert_eq!(calculer_degats(&s, 30, 20, 25, true), 12);
    }
}
