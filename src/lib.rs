//! Lithoria — cœur du moteur de jeu (structures et règles de déplacement)
//!
//! Ce fichier définit les briques fondamentales issues du GDD :
//! - `Position` : une case de la grille (coordonnées entières).
//! - `TypeCase` : le type de terrain d'une case.
//! - `Contexte` : le mode de jeu (exploration ou combat), qui change les règles.
//! - `Grille` : la carte, avec la méthode `cout_deplacement` qui applique
//!   STRICTEMENT les règles du GDD (diagonale = 2 PM en combat, = 1 en RP).

pub mod cartes;
pub mod chemins;
pub mod client;
pub mod combat;
#[cfg(feature = "server")]
pub mod comptes;
pub mod donnees;
pub mod formes;
pub mod ia;
#[cfg(feature = "client")]
pub mod modules;
#[cfg(feature = "client")]
pub mod moteur3d;
pub mod partie;
pub mod pathfinding;
pub mod personnage;
pub mod reseau;
#[cfg(feature = "server")]
pub mod serveur;
pub mod sim;
pub mod sort;

pub use sim::*;

/// Représente la position d'une case sur la grille.
/// On utilise `i32` (entiers signés) pour pouvoir calculer des distances
/// avec `abs()` sans risque, et autoriser des coordonnées négatives si
/// un jour une map dépasse le coin (0,0).
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    PartialOrd,
    Ord,
    Default,
    serde::Serialize,
    serde::Deserialize,
)]
pub struct Position {
    pub x: i32,
    pub y: i32,
}

impl Position {
    /// Crée une nouvelle position.
    pub fn nouveau(x: i32, y: i32) -> Self {
        Position { x, y }
    }

    /// Distance de Chebyshev : nombre minimal de pas en autorisant les
    /// diagonales (utilisée pour la Map RP et pour tester l'adjacence).
    /// d = max(|dx|, |dy|)
    pub fn distance_chebyshev(&self, autre: &Position) -> i32 {
        let dx = (autre.x - self.x).abs();
        let dy = (autre.y - self.y).abs();
        if dx > dy { dx } else { dy }
    }

    /// Distance de Manhattan : somme des écarts (heuristique admissible
    /// pour le pathfinding A* en Map Combat).
    /// d = |dx| + |dy|
    pub fn distance_manhattan(&self, autre: &Position) -> i32 {
        (autre.x - self.x).abs() + (autre.y - self.y).abs()
    }

    /// Vrai si `autre` est une case voisine immédiate (les 8 directions).
    pub fn est_voisine(&self, autre: &Position) -> bool {
        self.distance_chebyshev(autre) == 1
    }

    /// Vrai si le déplacement self -> autre est une diagonale pure
    /// (dx = 1 ET dy = 1).
    pub fn est_diagonale(&self, autre: &Position) -> bool {
        let dx = (autre.x - self.x).abs();
        let dy = (autre.y - self.y).abs();
        dx == 1 && dy == 1
    }
}

/// Le type de terrain d'une case.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum TypeCase {
    Herbe,
    Eau,
    Mur,
    Menhir,
}

impl TypeCase {
    /// Indique si une case est franchissable dans un contexte donné.
    ///
    /// Hypothèses de départ (à ajuster selon le GDD final) :
    /// - Exploration : on marche sur l'herbe et les menhirs ; l'eau et les
    ///   murs bloquent.
    /// - Combat : seule l'herbe est libre ; l'eau, les murs et les menhirs
    ///   sont des obstacles.
    pub fn est_praticable_dans(&self, contexte: &Contexte) -> bool {
        match self {
            TypeCase::Herbe => true,
            TypeCase::Eau => false,
            TypeCase::Mur => false,
            TypeCase::Menhir => match contexte {
                Contexte::Exploration => true,
                Contexte::Combat => false,
            },
        }
    }

    /// Indique si ce type de case bloque la ligne de vue (portée PO).
    /// Les obstacles qui bloquent la ligne de vue (murs, menhirs) bloquent
    /// la portée : la portée contourne. Les autres (eau) ne bloquent pas :
    /// la portée passe à travers.
    pub fn bloque_ligne_de_vue(&self) -> bool {
        match self {
            TypeCase::Mur => true,
            TypeCase::Menhir => true,
            TypeCase::Eau => false,
            TypeCase::Herbe => false,
        }
    }
}

/// Le mode de jeu, qui détermine les règles de déplacement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Contexte {
    Exploration,
    Combat,
}

/// Une sortie de carte : case qui mène à une autre carte.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Sortie {
    pub x: i32,
    pub y: i32,
    pub destination: String,
    pub spawn_x: i32,
    pub spawn_y: i32,
}

/// Une carte rectangulaire composée de cases.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Grille {
    pub largeur: usize,
    pub hauteur: usize,
    /// Stockée en tableau plat : index = y * largeur + x.
    /// (Plus simple et plus rapide qu'un Vec<Vec<...>>.)
    cases: Vec<TypeCase>,
    /// Sorties de la carte (positions qui mènent à une autre carte).
    #[serde(default)]
    pub sorties: Vec<Sortie>,
}

impl Grille {
    /// Crée une grille de `largeur` x `hauteur`, remplie d'une case par défaut.
    pub fn nouvelle(largeur: usize, hauteur: usize, defaut: TypeCase) -> Self {
        Grille {
            largeur,
            hauteur,
            cases: vec![defaut; largeur * hauteur],
            sorties: Vec::new(),
        }
    }

    /// Vrai si la position est à l'intérieur de la grille.
    pub fn est_dans(&self, pos: &Position) -> bool {
        pos.x >= 0
            && pos.y >= 0
            && (pos.x as usize) < self.largeur
            && (pos.y as usize) < self.hauteur
    }

    /// Retourne la sortie située sur la case, le cas échéant.
    pub fn sortie_a(&self, pos: &Position) -> Option<&Sortie> {
        self.sorties.iter().find(|s| s.x == pos.x && s.y == pos.y)
    }

    /// Si `pos` est une sortie, retourne la carte de destination et la
    /// position d'apparition. Sinon `None`.
    pub fn transition_sortie(&self, pos: &Position) -> Option<(String, Position)> {
        self.sortie_a(pos).map(|s| {
            (
                s.destination.clone(),
                Position::nouveau(s.spawn_x, s.spawn_y),
            )
        })
    }

    /// Choisit une case sûre pour faire apparaître le monstre : on évite
    /// toute sortie (sinon le monstre se téléporterait en changeant de carte)
    /// et on préfère une case d'herbe. Recherche depuis le coin bas-droit.
    pub fn position_spawn_monstre(&self) -> Position {
        let mut repli: Option<Position> = None;
        for y in (0..self.hauteur as i32).rev() {
            for x in (0..self.largeur as i32).rev() {
                let pos = Position::nouveau(x, y);
                if self.sortie_a(&pos).is_some() {
                    continue;
                }
                if repli.is_none() {
                    repli = Some(pos);
                }
                if self.case(&pos) == Some(TypeCase::Herbe) {
                    return pos;
                }
            }
        }
        repli.unwrap_or_else(|| Position::nouveau(0, 0))
    }

    /// Retourne le type de la case, ou `None` si hors grille.
    pub fn case(&self, pos: &Position) -> Option<TypeCase> {
        if self.est_dans(pos) {
            let index = (pos.y as usize) * self.largeur + (pos.x as usize);
            Some(self.cases[index])
        } else {
            None
        }
    }

    /// Change le type d'une case.
    pub fn set_case(&mut self, pos: &Position, valeur: TypeCase) -> bool {
        if self.est_dans(pos) {
            let index = (pos.y as usize) * self.largeur + (pos.x as usize);
            self.cases[index] = valeur;
            true
        } else {
            false
        }
    }

    /// COEUR DES REGLES DU GDD : calcule le coût en PM (ou en "pas") pour
    /// aller de `depuis` vers `vers` dans un `contexte` donné.
    ///
    /// Retourne `None` si le déplacement est impossible (hors grille,
    /// non adjacent, ou case de destination infranchissable).
    pub fn cout_deplacement(
        &self,
        depuis: &Position,
        vers: &Position,
        contexte: &Contexte,
    ) -> Option<u32> {
        // 1. Les deux cases doivent exister sur la carte.
        if !self.est_dans(depuis) || !self.est_dans(vers) {
            return None;
        }

        // 2. On ne peut aller que vers soi-même (coût 0) ou une voisine.
        if depuis == vers {
            return Some(0);
        }
        if !depuis.est_voisine(vers) {
            return None;
        }

        // 3. La case de destination doit être praticable dans ce contexte.
        let type_destination = self.case(vers)?;
        if !type_destination.est_praticable_dans(contexte) {
            return None;
        }

        // 3bis. Corner cutting : un déplacement diagonal n'est pas autorisé
        // si les deux cases adjacentes (les "côtés") sont toutes deux
        // infranchissables dans ce contexte (murs/obstacles). On ne peut
        // pas passer entre deux cases bloquantes.
        if depuis.est_diagonale(vers) {
            let adj1 = Position::nouveau(vers.x, depuis.y);
            let adj2 = Position::nouveau(depuis.x, vers.y);
            let bloquant = |p: &Position| -> bool {
                !self.est_dans(p)
                    || !self
                        .case(p)
                        .map(|t| t.est_praticable_dans(contexte))
                        .unwrap_or(false)
            };
            if bloquant(&adj1) && bloquant(&adj2) {
                return None;
            }
        }

        // 4. Application des règles de coût du GDD.
        match contexte {
            // En exploration, diagonale et orthogonal coûtent pareil : 1.
            Contexte::Exploration => Some(1),
            // En combat, la diagonale coûte 2 PM, l'orthogonal 1 PM.
            Contexte::Combat => {
                if depuis.est_diagonale(vers) {
                    Some(2)
                } else {
                    Some(1)
                }
            }
        }
    }
}

impl Grille {
    /// Coût en PO (portée) d'un pas d'une case à une case voisine.
    /// Retourne None si le pas est impossible (hors grille, non adjacent,
    /// ou case de destination qui bloque la ligne de vue : mur, menhir).
    /// Le coût diagonal est de 2 PO, l'orthogonal de 1 PO.
    /// Les cases non bloquantes (eau) sont traversables (coût normal).
    pub fn cout_portee(&self, depuis: &Position, vers: &Position) -> Option<u32> {
        if !self.est_dans(depuis) || !self.est_dans(vers) {
            return None;
        }
        if depuis == vers {
            return Some(0);
        }
        if !depuis.est_voisine(vers) {
            return None;
        }
        let type_destination = self.case(vers)?;
        if type_destination.bloque_ligne_de_vue() {
            return None;
        }
        // Corner cutting : un diagonal n'est pas autorisé si les deux cases
        // adjacentes bloquent toutes deux la ligne de vue.
        if depuis.est_diagonale(vers) {
            let adj1 = Position::nouveau(vers.x, depuis.y);
            let adj2 = Position::nouveau(depuis.x, vers.y);
            let bloquant = |p: &Position| -> bool {
                !self.est_dans(p)
                    || self
                        .case(p)
                        .map(|t| t.bloque_ligne_de_vue())
                        .unwrap_or(true)
            };
            if bloquant(&adj1) && bloquant(&adj2) {
                return None;
            }
        }
        if depuis.est_diagonale(vers) {
            Some(2)
        } else {
            Some(1)
        }
    }
}

// ============================================================
//  TESTS UNITAIRES — ils PROUVENT que les règles du GDD sont
//  respectées. Lancer avec :  cargo test
// ============================================================
#[cfg(test)]
mod tests {
    use super::*;

    // Grille de test 3x3, tout en herbe, sauf quelques cases spéciales.
    fn grille_test() -> Grille {
        let mut g = Grille::nouvelle(3, 3, TypeCase::Herbe);
        g.set_case(&Position::nouveau(1, 1), TypeCase::Mur);
        g.set_case(&Position::nouveau(2, 0), TypeCase::Eau);
        g.set_case(&Position::nouveau(0, 2), TypeCase::Menhir);
        g
    }

    #[test]
    fn distances() {
        let a = Position::nouveau(0, 0);
        let ortho = Position::nouveau(1, 0);
        let diag = Position::nouveau(1, 1);
        let loin = Position::nouveau(3, 2);

        assert_eq!(a.distance_chebyshev(&ortho), 1);
        assert_eq!(a.distance_chebyshev(&diag), 1); // diagonale = 1 pas
        assert_eq!(a.distance_manhattan(&diag), 2); // |1| + |1| = 2
        assert_eq!(a.distance_chebyshev(&loin), 3); // max(3,2) = 3
        assert_eq!(a.distance_manhattan(&loin), 5); // 3 + 2 = 5
    }

    #[test]
    fn orthogonal_en_combat_coute_1_pm() {
        let g = grille_test();
        let cout = g.cout_deplacement(
            &Position::nouveau(0, 0),
            &Position::nouveau(1, 0),
            &Contexte::Combat,
        );
        assert_eq!(cout, Some(1));
    }

    #[test]
    fn diagonal_en_combat_coute_2_pm() {
        let g = grille_test();
        // (1,0) -> (0,1) : diagonale vers une case d'herbe, un seul côté bloquant.
        let cout = g.cout_deplacement(
            &Position::nouveau(1, 0),
            &Position::nouveau(0, 1),
            &Contexte::Combat,
        );
        assert_eq!(cout, Some(2));
    }

    #[test]
    fn diagonal_en_exploration_coute_1() {
        let g = grille_test();
        let cout = g.cout_deplacement(
            &Position::nouveau(1, 0),
            &Position::nouveau(0, 1),
            &Contexte::Exploration,
        );
        assert_eq!(cout, Some(1)); // en RP, diagonale = 1
    }

    #[test]
    fn deplacement_non_adjacent_impossible() {
        let g = grille_test();
        let cout = g.cout_deplacement(
            &Position::nouveau(0, 0),
            &Position::nouveau(2, 2),
            &Contexte::Combat,
        );
        assert_eq!(cout, None); // trop loin, pas voisin
    }

    #[test]
    fn deplacement_sur_mur_impossible() {
        let g = grille_test();
        let cout = g.cout_deplacement(
            &Position::nouveau(0, 1),
            &Position::nouveau(1, 1), // (1,1) = Mur
            &Contexte::Combat,
        );
        assert_eq!(cout, None);
    }

    #[test]
    fn deplacement_sur_eau_impossible() {
        let g = grille_test();
        let cout = g.cout_deplacement(
            &Position::nouveau(1, 0),
            &Position::nouveau(2, 0), // (2,0) = Eau
            &Contexte::Combat,
        );
        assert_eq!(cout, None);
    }

    #[test]
    fn menhir_praticable_en_exploration_pas_en_combat() {
        let g = grille_test();
        // (0,2) = Menhir, voisin (0,1) = Herbe.
        let rp = g.cout_deplacement(
            &Position::nouveau(0, 1),
            &Position::nouveau(0, 2),
            &Contexte::Exploration,
        );
        assert_eq!(rp, Some(1)); // praticable en RP

        let combat = g.cout_deplacement(
            &Position::nouveau(0, 1),
            &Position::nouveau(0, 2),
            &Contexte::Combat,
        );
        assert_eq!(combat, None); // bloquant en combat
    }

    #[test]
    fn hors_grille_impossible() {
        let g = grille_test();
        let cout = g.cout_deplacement(
            &Position::nouveau(0, 0),
            &Position::nouveau(5, 5), // hors 3x3
            &Contexte::Combat,
        );
        assert_eq!(cout, None);
    }

    #[test]
    fn diagonal_coin_bloque_impossible() {
        let g = grille_test();
        // (1,0) -> (2,1) : les deux cases adjacentes (2,0)=Eau et (1,1)=Mur
        // sont bloquantes -> passage diagonal interdit.
        let cout = g.cout_deplacement(
            &Position::nouveau(1, 0),
            &Position::nouveau(2, 1),
            &Contexte::Combat,
        );
        assert_eq!(cout, None);
    }
}
