//! Lithoria — algorithme A* (pathfinding) respectant les règles du GDD.
//!
//! On réutilise le `cout_deplacement` de la `Grille` pour que l'A* applique
//! AUTOMATIQUEMENT tes règles (diagonale = 2 PM en combat, = 1 en exploration,
//! obstacles, etc.). L'heuristique est choisie selon le contexte pour rester
//! admissible -> le chemin retourné est GARANTI optimal.

use crate::{Contexte, Grille, Position};
use std::cmp::{Ordering, Reverse};
use std::collections::BinaryHeap;

/// Les 8 directions possibles (4 orthogonaux + 4 diagonaux).
const VOISINS: [(i32, i32); 8] = [
    (1, 0), (-1, 0), (0, 1), (0, -1),   // orthogonaux
    (1, 1), (1, -1), (-1, 1), (-1, -1), // diagonaux
];

/// Un nœud de la file de priorité de l'A*.
struct Noeud {
    position: Position,
    g: u32, // coût réel depuis le départ
    f: u32, // f = g + h
}

// On implémente Ord pour que BinaryHeap sache trier.
// NB : BinaryHeap est un MAX-heap. Comme on emballe les nœuds dans `Reverse`,
// le nœud au plus PETIT f sera extrait en premier. D'où un Ord "naturel" ici.
impl PartialEq for Noeud {
    fn eq(&self, autre: &Self) -> bool {
        self.f == autre.f && self.g == autre.g
    }
}
impl Eq for Noeud {}

impl PartialOrd for Noeud {
    fn partial_cmp(&self, autre: &Self) -> Option<Ordering> {
        Some(self.cmp(autre))
    }
}

impl Ord for Noeud {
    fn cmp(&self, autre: &Self) -> Ordering {
        self.f
            .cmp(&autre.f)
            .then(self.g.cmp(&autre.g))
            .then(self.position.x.cmp(&autre.position.x))
            .then(self.position.y.cmp(&autre.position.y))
    }
}

/// Heuristique admissible selon le contexte (règles du GDD).
fn heuristique(contexte: &Contexte, a: &Position, b: &Position) -> u32 {
    match contexte {
        // Exploration : diagonale = 1 pas -> Chebyshev est exact.
        Contexte::Exploration => a.distance_chebyshev(b) as u32,
        // Combat : diagonale = 2 PM -> Manhattan est exact.
        Contexte::Combat => a.distance_manhattan(b) as u32,
    }
}

/// Reconstruit le chemin en remontant la table des parents, puis l'inverse.
fn reconstruire_chemin(
    parents: &[Option<usize>],
    i_de: usize,
    i_ar: usize,
    largeur: usize,
) -> Vec<Position> {
    let mut chemin = Vec::new();
    let mut courant = i_ar;
    loop {
        let x = (courant % largeur) as i32;
        let y = (courant / largeur) as i32;
        chemin.push(Position::nouveau(x, y));
        if courant == i_de {
            break;
        }
        courant = parents[courant].expect("chemin corrompu : parent manquant");
    }
    chemin.reverse();
    chemin
}

/// Calcule le chemin optimal (en coût de PM) entre deux cases via A*.
///
/// Retourne `None` si aucun chemin n'existe (but inaccessible, case de départ
/// ou d'arrivée non praticable, etc.), sinon `Some(chemin)` où `chemin`
/// inclut le départ ET l'arrivée.
pub fn pathfinding_a_star(
    grille: &Grille,
    depart: &Position,
    arrivee: &Position,
    contexte: &Contexte,
) -> Option<Vec<Position>> {
    // 1. Les deux cases doivent exister et être praticables dans ce contexte.
    let type_depart = grille.case(depart)?;
    let type_arrivee = grille.case(arrivee)?;
    if !type_depart.est_praticable_dans(contexte)
        || !type_arrivee.est_praticable_dans(contexte)
    {
        return None;
    }

    // 2. Cas trivial : on est déjà sur la case but.
    if depart == arrivee {
        return Some(vec![*depart]);
    }

    let nb_cases = grille.largeur * grille.hauteur;
    let index_de = |p: &Position| -> usize {
        (p.y as usize) * grille.largeur + (p.x as usize)
    };

    let i_de = index_de(depart);
    let i_ar = index_de(arrivee);

    // 3. Tables de suivi.
    let mut distances: Vec<Option<u32>> = vec![None; nb_cases]; // meilleur g connu
    let mut parents: Vec<Option<usize>> = vec![None; nb_cases]; // case d'où l'on vient
    distances[i_de] = Some(0);

    // 4. File de priorité (min-heap via Reverse).
    let h0 = heuristique(contexte, depart, arrivee);
    let mut file: BinaryHeap<Reverse<Noeud>> = BinaryHeap::new();
    file.push(Reverse(Noeud {
        position: *depart,
        g: 0,
        f: h0,
    }));

    // 5. Boucle principale.
    while let Some(Reverse(courant)) = file.pop() {
        let i_courant = index_de(&courant.position);

        // But atteint -> on reconstruit le chemin.
        if courant.position == *arrivee {
            return Some(reconstruire_chemin(&parents, i_de, i_ar, grille.largeur));
        }

        // Nœud obsolète (on a trouvé un meilleur g depuis) -> on l'ignore.
        if let Some(meilleur_g) = distances[i_courant] {
            if courant.g > meilleur_g {
                continue;
            }
        }

        // On explore les 8 voisins.
        for &(dx, dy) in VOISINS.iter() {
            let voisin = Position::nouveau(courant.position.x + dx, courant.position.y + dy);

            // Le coût d'UN pas vient DIRECTEMENT de tes règles du GDD.
            let cout_pas = match grille.cout_deplacement(&courant.position, &voisin, contexte) {
                Some(c) => c,
                None => continue, // voisin hors grille / non adjacent / infranchissable
            };

            let g_voisin = courant.g + cout_pas;
            let i_voisin = index_de(&voisin);

            let est_amelioration = match distances[i_voisin] {
                None => true,
                Some(g_existant) => g_voisin < g_existant,
            };

            if est_amelioration {
                distances[i_voisin] = Some(g_voisin);
                parents[i_voisin] = Some(i_courant);
                let h = heuristique(contexte, &voisin, arrivee);
                file.push(Reverse(Noeud {
                    position: voisin,
                    g: g_voisin,
                    f: g_voisin + h,
                }));
            }
        }
    }

    // 6. File vidée sans atteindre le but -> aucun chemin.
    None
}

// ============================================================
//  TESTS UNITAIRES — on PROUVE l'optimalité et la correction.
// ============================================================
#[cfg(test)]
mod tests {
    use super::*;
    use crate::TypeCase;

    /// Somme des coûts de chaque pas du chemin (via les règles du GDD).
    fn cout_chemin(g: &Grille, chemin: &[Position], c: &Contexte) -> u32 {
        chemin
            .windows(2)
            .map(|w| g.cout_deplacement(&w[0], &w[1], c).expect("pas du chemin invalide"))
            .sum()
    }

    fn grille_5x5_herbe() -> Grille {
        Grille::nouvelle(5, 5, TypeCase::Herbe)
    }

    #[test]
    fn chemin_optimal_en_combat_autour_des_diagonales() {
        let g = grille_5x5_herbe();
        let chemin = pathfinding_a_star(
            &g,
            &Position::nouveau(0, 0),
            &Position::nouveau(4, 4),
            &Contexte::Combat,
        )
        .expect("un chemin doit exister");

        // Bornes du chemin.
        assert_eq!(chemin.first().unwrap(), &Position::nouveau(0, 0));
        assert_eq!(chemin.last().unwrap(), &Position::nouveau(4, 4));

        // Coût optimal attendu = Manhattan(0,0 -> 4,4) = 8.
        assert_eq!(cout_chemin(&g, &chemin, &Contexte::Combat), 8);
    }

    #[test]
    fn chemin_optimal_en_exploration_via_diagonales() {
        let g = grille_5x5_herbe();
        let chemin = pathfinding_a_star(
            &g,
            &Position::nouveau(0, 0),
            &Position::nouveau(4, 4),
            &Contexte::Exploration,
        )
        .expect("un chemin doit exister");

        // Coût optimal attendu = Chebyshev(0,0 -> 4,4) = 4 (4 diagonales).
        assert_eq!(cout_chemin(&g, &chemin, &Contexte::Exploration), 4);
    }

    #[test]
    fn chemin_evite_le_mur() {
        let mut g = Grille::nouvelle(3, 3, TypeCase::Herbe);
        g.set_case(&Position::nouveau(1, 0), TypeCase::Mur); // bloque le passage direct

        let chemin = pathfinding_a_star(
            &g,
            &Position::nouveau(0, 0),
            &Position::nouveau(2, 0),
            &Contexte::Combat,
        )
        .expect("un chemin doit exister en contournant le mur");

        // Le chemin ne traverse JAMAIS le mur.
        assert!(!chemin.contains(&Position::nouveau(1, 0)));
        // Coût optimal en contournant = 4 PM.
        assert_eq!(cout_chemin(&g, &chemin, &Contexte::Combat), 4);
    }

    #[test]
    fn but_inaccessible_retourne_none() {
        let mut g = Grille::nouvelle(3, 3, TypeCase::Herbe);
        // Mur vertical complet en x=1 -> isole la colonne de droite.
        for y in 0..3 {
            g.set_case(&Position::nouveau(1, y), TypeCase::Mur);
        }

        let chemin = pathfinding_a_star(
            &g,
            &Position::nouveau(0, 0),
            &Position::nouveau(2, 0),
            &Contexte::Combat,
        );
        assert_eq!(chemin, None);
    }

    #[test]
    fn depart_non_praticable_retourne_none() {
        let mut g = Grille::nouvelle(3, 3, TypeCase::Herbe);
        g.set_case(&Position::nouveau(0, 0), TypeCase::Mur);

        let chemin = pathfinding_a_star(
            &g,
            &Position::nouveau(0, 0),
            &Position::nouveau(2, 2),
            &Contexte::Combat,
        );
        assert_eq!(chemin, None);
    }

    #[test]
    fn depart_egal_arrivee() {
        let g = grille_5x5_herbe();
        let chemin = pathfinding_a_star(
            &g,
            &Position::nouveau(2, 2),
            &Position::nouveau(2, 2),
            &Contexte::Combat,
        );
        assert_eq!(chemin, Some(vec![Position::nouveau(2, 2)]));
    }
}