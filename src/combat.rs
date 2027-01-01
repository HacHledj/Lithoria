//! Lithoria — état du combat au tour par tour (PA, PM, alternance des camps).
//!
//! Cet état est PUR (aucun rendu) : il ne fait que répondre à des questions
//! du type "le joueur a-t-il assez de PA pour ce sort ?" ou "que se passe-t-il
//! quand on termine le tour ?". C'est la logique qu'on teste, pas l'affichage.

use crate::sort::Sort;

/// Le camp dont c'est le tour.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Camp {
    Joueur,
    Monstre,
}

/// L'état courant d'un combat au tour par tour.
#[derive(Debug, Clone)]
pub struct EtatCombat {
    pub camp_actif: Camp,
    pub pa_restants: u32,
    pub pm_restants: u32,
    pub num_tour: u32,
    pub pa_max: u32,
    pub pm_max: u32,
}

impl EtatCombat {
    /// Un nouveau combat : c'est au joueur, avec son budget complet.
    pub fn nouveau() -> Self {
        EtatCombat {
            camp_actif: Camp::Joueur,
            pa_restants: 6,
            pm_restants: 3,
            num_tour: 1,
            pa_max: 6,
            pm_max: 3,
        }
    }

    /// Vrai si c'est au joueur d'agir.
    pub fn est_tour_joueur(&self) -> bool {
        self.camp_actif == Camp::Joueur
    }

    /// Consomme des PM pour un déplacement. `false` si budget insuffisant.
    pub fn consommer_pm(&mut self, cout: u32) -> bool {
        if cout <= self.pm_restants {
            self.pm_restants -= cout;
            true
        } else {
            false
        }
    }

    /// Consomme des PA pour un sort. `false` si budget insuffisant.
    pub fn consommer_pa(&mut self, cout: u32) -> bool {
        if cout <= self.pa_restants {
            self.pa_restants -= cout;
            true
        } else {
            false
        }
    }

    /// Vérifie si le sort est lançable (PA suffisants), SANS les consommer.
    pub fn peut_lancer(&self, sort: &Sort) -> bool {
        sort.cout_pa <= self.pa_restants
    }

    /// Termine le tour courant et passe au camp adverse.
    /// Le budget PM/PA se régénère à chaque passage. Le compteur de tour
    /// s'incrémente uniquement quand on REVIENT au joueur (un "tour" = un
    /// cycle complet joueur + monstre).
    pub fn fin_de_tour(&mut self) {
        match self.camp_actif {
            Camp::Joueur => {
                self.camp_actif = Camp::Monstre;
                self.pa_restants = self.pa_max;
                self.pm_restants = self.pm_max;
            }
            Camp::Monstre => {
                self.camp_actif = Camp::Joueur;
                self.num_tour += 1;
                self.pa_restants = self.pa_max;
                self.pm_restants = self.pm_max;
            }
        }
    }
}

// ============================================================
//  TESTS UNITAIRES
// ============================================================
#[cfg(test)]
mod tests {
    use super::*;
    use crate::sort::{Caracteristique, FormeZone};

    fn sort_cout_3pa() -> Sort {
        Sort {
            nom: "Test".to_string(),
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
        }
    }

    #[test]
    fn etat_initial() {
        let e = EtatCombat::nouveau();
        assert_eq!(e.camp_actif, Camp::Joueur);
        assert_eq!(e.pa_restants, 6);
        assert_eq!(e.pm_restants, 3);
        assert_eq!(e.num_tour, 1);
        assert!(e.est_tour_joueur());
    }

    #[test]
    fn consommer_pm_ok() {
        let mut e = EtatCombat::nouveau();
        assert!(e.consommer_pm(2));
        assert_eq!(e.pm_restants, 1);
    }

    #[test]
    fn consommer_pm_insuffisant_ne_change_rien() {
        let mut e = EtatCombat::nouveau();
        e.pm_restants = 1;
        assert!(!e.consommer_pm(2));
        assert_eq!(e.pm_restants, 1);
    }

    #[test]
    fn peut_lancer_selon_pa() {
        let mut e = EtatCombat::nouveau();
        let s = sort_cout_3pa();
        assert!(e.peut_lancer(&s)); // 3 <= 6
        e.pa_restants = 2;
        assert!(!e.peut_lancer(&s)); // 3 > 2
    }

    #[test]
    fn fin_de_tour_alternance_et_regeneration() {
        let mut e = EtatCombat::nouveau();
        e.consommer_pm(2); // pm = 1
        e.consommer_pa(3); // pa = 3
        e.fin_de_tour();
        assert_eq!(e.camp_actif, Camp::Monstre);
        assert_eq!(e.pm_restants, 3); // régénéré (nouvelle valeur)
        assert_eq!(e.pa_restants, 6);
        assert_eq!(e.num_tour, 1);
        e.fin_de_tour();
        assert_eq!(e.camp_actif, Camp::Joueur);
        assert_eq!(e.num_tour, 2);
        assert_eq!(e.pm_restants, 3);
        assert_eq!(e.pa_restants, 6);
    }
}
