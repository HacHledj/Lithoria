//! Lithoria — contenu piloté par des fichiers de données (JSON).
//!
//! Les sorts, monstres et classes vivent dans `data/*.json`. Au démarrage on
//! lit ces fichiers (surcharge possible) ; si un fichier manque, on utilise
//! la copie embarquée (`include_str!`) pour garder un binaire autonome.

use crate::sort::Sort;
use serde::{Deserialize, Serialize};
use std::fs;
use std::sync::OnceLock;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Monstre {
    pub nom: String,
    pub pv_max: i32,
    pub pa: u32,
    pub pm: u32,
    pub degats_coup_de_poing: u32,
    pub resistance: u32,
    /// Expérience donnée à la victoire.
    #[serde(default)]
    pub experience: u32,
    /// Noms des objets que le monstre peut laisser (voir `objets.json`).
    #[serde(default)]
    pub butin: Vec<String>,
}

/// Emplacement d'équipement d'un objet.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Emplacement {
    Tete,
    Cou,
    EpauleG,
    EpauleD,
    Torse,
    Cape,
    PoignetG,
    PoignetD,
    MainsG,
    MainsD,
    ArmeG,
    ArmeD,
    Ceinture,
    Jambe,
    PiedG,
    PiedD,
    DoigtG,
    DoigtD,
    Pierre1,
    Pierre2,
    Pierre3,
    Pierre4,
    Pierre5,
    Pierre6,
}

impl Emplacement {
    /// Nom affiché de l'emplacement.
    pub fn nom(&self) -> &'static str {
        match self {
            Emplacement::Tete => "Tête",
            Emplacement::Cou => "Cou",
            Emplacement::EpauleG => "Épaules G",
            Emplacement::EpauleD => "Épaules D",
            Emplacement::Torse => "Torse",
            Emplacement::Cape => "Cape",
            Emplacement::PoignetG => "Poignets G",
            Emplacement::PoignetD => "Poignets D",
            Emplacement::MainsG => "Mains G",
            Emplacement::MainsD => "Mains D",
            Emplacement::ArmeG => "Arme G",
            Emplacement::ArmeD => "Arme D",
            Emplacement::Ceinture => "Ceinture",
            Emplacement::Jambe => "Jambes",
            Emplacement::PiedG => "Pieds G",
            Emplacement::PiedD => "Pieds D",
            Emplacement::DoigtG => "Doigt G",
            Emplacement::DoigtD => "Doigt D",
            Emplacement::Pierre1 => "Pierre 1",
            Emplacement::Pierre2 => "Pierre 2",
            Emplacement::Pierre3 => "Pierre 3",
            Emplacement::Pierre4 => "Pierre 4",
            Emplacement::Pierre5 => "Pierre 5",
            Emplacement::Pierre6 => "Pierre 6",
        }
    }
}

/// Bonus apportés par un objet équipé (tous à zéro par défaut).
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Bonus {
    #[serde(default)]
    pub pv: i32,
    #[serde(default)]
    pub pa: i32,
    #[serde(default)]
    pub pm: i32,
    #[serde(default)]
    pub po: i32,
    #[serde(default)]
    pub force: i32,
    #[serde(default)]
    pub agilite: i32,
    #[serde(default)]
    pub intelligence: i32,
    #[serde(default)]
    pub chance: i32,
    #[serde(default)]
    pub vitalite: i32,
    #[serde(default)]
    pub sagesse: i32,
}

impl Bonus {
    /// Ajoute un autre bonus à celui-ci (somme des objets équipés).
    pub fn cumuler(&mut self, autre: &Bonus) {
        self.pv += autre.pv;
        self.pa += autre.pa;
        self.pm += autre.pm;
        self.po += autre.po;
        self.force += autre.force;
        self.agilite += autre.agilite;
        self.intelligence += autre.intelligence;
        self.chance += autre.chance;
        self.vitalite += autre.vitalite;
        self.sagesse += autre.sagesse;
    }

    /// Texte lisible du bonus, ex. « +1 PO, +2 Intelligence ».
    pub fn texte(&self) -> String {
        let liste = [
            ("PV", self.pv),
            ("PA", self.pa),
            ("PM", self.pm),
            ("PO", self.po),
            ("Force", self.force),
            ("Agilité", self.agilite),
            ("Intelligence", self.intelligence),
            ("Chance", self.chance),
            ("Vitalité", self.vitalite),
            ("Sagesse", self.sagesse),
        ];
        let parts: Vec<String> = liste
            .iter()
            .filter(|(_, v)| *v != 0)
            .map(|(nom, v)| format!("{:+} {}", v, nom))
            .collect();
        if parts.is_empty() {
            "aucun bonus".to_string()
        } else {
            parts.join(", ")
        }
    }
}

/// Un objet du jeu (équipable).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Objet {
    pub nom: String,
    pub emplacement: Emplacement,
    #[serde(default)]
    pub bonus: Bonus,
}

/// Contenu abstrait de l'infobulle d'un objet, indépendant du rendu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InfobulleObjet {
    pub nom: String,
    pub emplacement: String,
    pub bonus: String,
}

impl Objet {
    /// Contenu abstrait de l'infobulle. Toujours rempli : le bonus vide
    /// donne « aucun bonus ».
    pub fn infobulle(&self) -> InfobulleObjet {
        InfobulleObjet {
            nom: self.nom.clone(),
            emplacement: format!("Emplacement : {}", self.emplacement.nom()),
            bonus: format!("Bonus : {}", self.bonus.texte()),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Classe {
    pub nom: String,
    pub pv_max: i32,
    pub pa: u32,
    pub pm: u32,
    #[serde(default = "carac_defaut")]
    pub force: u32,
    #[serde(default = "carac_defaut")]
    pub agilite: u32,
    #[serde(default = "carac_defaut")]
    pub intelligence: u32,
    #[serde(default = "carac_defaut")]
    pub chance: u32,
    #[serde(default = "carac_defaut")]
    pub vitalite: u32,
    #[serde(default = "carac_defaut")]
    pub sagesse: u32,
    #[serde(default = "niveau_defaut")]
    pub niveau: u32,
    /// Bonus de portée des sorts (+PO), 0 par défaut.
    #[serde(default = "po_defaut")]
    pub po: u32,
    /// Points d'initiative (PI), 1 par défaut.
    #[serde(default = "pi_defaut")]
    pub pi: u32,
    pub sorts: Vec<String>,
}

fn carac_defaut() -> u32 {
    30
}
fn niveau_defaut() -> u32 {
    20
}
fn po_defaut() -> u32 {
    0
}
fn pi_defaut() -> u32 {
    1
}

fn lire_ou_defaut(chemin: &str, defaut: &str) -> String {
    fs::read_to_string(chemin).unwrap_or_else(|_| defaut.to_string())
}

// Les données sont lues une seule fois : le HUD les consulte à chaque image.

pub fn charger_sorts() -> Vec<Sort> {
    static SORTS: OnceLock<Vec<Sort>> = OnceLock::new();
    SORTS
        .get_or_init(|| {
            let json = lire_ou_defaut("data/sorts.json", include_str!("../data/sorts.json"));
            serde_json::from_str(&json).unwrap_or_else(|_| vec![Sort::boule_de_feu()])
        })
        .clone()
}

pub fn charger_monstres() -> Vec<Monstre> {
    static MONSTRES: OnceLock<Vec<Monstre>> = OnceLock::new();
    MONSTRES
        .get_or_init(|| {
            let json = lire_ou_defaut("data/monstres.json", include_str!("../data/monstres.json"));
            serde_json::from_str(&json).unwrap_or_default()
        })
        .clone()
}

/// Charge les objets de `data/objets.json` (repli : liste embarquée).
pub fn charger_objets() -> Vec<Objet> {
    static OBJETS: OnceLock<Vec<Objet>> = OnceLock::new();
    OBJETS
        .get_or_init(|| {
            let json = lire_ou_defaut("data/objets.json", include_str!("../data/objets.json"));
            serde_json::from_str(&json).unwrap_or_default()
        })
        .clone()
}

pub fn charger_classes() -> Vec<Classe> {
    static CLASSES: OnceLock<Vec<Classe>> = OnceLock::new();
    CLASSES
        .get_or_init(|| {
            let json = lire_ou_defaut("data/classes.json", include_str!("../data/classes.json"));
            let mut classes: Vec<Classe> = serde_json::from_str(&json).unwrap_or_default();
            classes.retain(|c| cfg!(feature = "dev") || c.nom != CLASSE_DEV);
            classes
        })
        .clone()
}

/// Classe réservée au développeur (feature Cargo `dev`).
pub const CLASSE_DEV: &str = "Dev";

/// Noms des sorts communs à toutes les classes (ex. Coup de Poing).
pub fn sorts_communs() -> Vec<String> {
    vec!["Coup de Poing".to_string()]
}

/// Indique si un sort est commun à toutes les classes.
pub fn est_sort_commun(nom: &str) -> bool {
    sorts_communs().iter().any(|n| n == nom)
}

pub fn monstre_par_defaut() -> Monstre {
    charger_monstres().into_iter().next().unwrap_or(Monstre {
        nom: "Monstre".to_string(),
        pv_max: 100,
        pa: 6,
        pm: 3,
        degats_coup_de_poing: 8,
        resistance: 25,
        experience: 60,
        butin: Vec::new(),
    })
}

pub fn classe_par_defaut() -> Classe {
    charger_classes().into_iter().next().unwrap_or(Classe {
        nom: "Héros".to_string(),
        pv_max: 100,
        pa: 6,
        pm: 3,
        force: 30,
        agilite: 30,
        intelligence: 30,
        chance: 30,
        vitalite: 30,
        sagesse: 30,
        niveau: 20,
        po: 0,
        pi: 1,
        sorts: vec![],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sorts_charges() {
        let sorts = charger_sorts();
        assert!(!sorts.is_empty());
        assert_eq!(sorts[0].nom, "Boule de Feu");
    }

    #[test]
    fn monstres_charges() {
        let monstres = charger_monstres();
        assert!(!monstres.is_empty());
    }

    #[test]
    fn infobulle_objet_remplie() {
        let o = Objet {
            nom: "Bâton noueux".to_string(),
            emplacement: Emplacement::ArmeD,
            bonus: Bonus {
                po: 1,
                intelligence: 2,
                ..Bonus::default()
            },
        };
        let i = o.infobulle();
        assert_eq!(i.nom, "Bâton noueux");
        assert_eq!(i.emplacement, "Emplacement : Arme D");
        assert_eq!(i.bonus, "Bonus : +1 PO, +2 Intelligence");
        let o2 = Objet {
            bonus: Bonus::default(),
            ..o
        };
        assert_eq!(o2.infobulle().bonus, "Bonus : aucun bonus");
    }

    #[test]
    fn classes_chargees() {
        let classes = charger_classes();
        assert!(!classes.is_empty());
        // Valeurs par défaut : PI = 1 (pentagone orange), PO = 0 (hexagone violet).
        for c in &classes {
            assert_eq!(c.pi, 1, "PI de la classe {}", c.nom);
            assert_eq!(c.po, 0, "PO de la classe {}", c.nom);
        }
        let repli = Classe {
            nom: "Repli".to_string(),
            ..classe_par_defaut()
        };
        assert_eq!(repli.pi, 1);
        assert_eq!(repli.po, 0);
    }

    #[test]
    fn fichiers_livres_parsent() {
        // Sorts
        let sorts = charger_sorts();
        assert!(sorts.iter().any(|s| s.nom == "Boule de Feu"));
        // Monstres
        let monstres = charger_monstres();
        assert!(!monstres.is_empty());
        assert!(monstres.iter().all(|m| m.pv_max > 0));
        // Classes
        let classes = charger_classes();
        assert!(!classes.is_empty());
        assert!(classes.iter().all(|c| c.pa > 0 && c.pm > 0));
        // Carte de départ
        let carte = crate::cartes::charger_map("data/map_depart.json").expect("map_depart.json");
        assert!(carte.largeur > 0 && carte.hauteur > 0);
    }
}
