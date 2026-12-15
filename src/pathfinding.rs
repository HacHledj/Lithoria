//! Lithoria — algorithme A* (pathfinding) respectant les règles du GDD.
//!
//! Ce module centralise TOUT ce qui touche au chemin et au budget de PM :
//! - `pathfinding_a_star` : le chemin optimal (A* admissible).
//! - `cases_parcourables` : combien de cases du chemin le héros peut atteindre
//!   avec un budget de PM donné (applique les règles 1/2 PM du GDD).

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
        Contexte::Exploration => a.distance_chebyshev(b) as u32,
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
pub fn pathfinding_a_star(
    grille: &Grille,
    depart: &Position,
    arrivee: &Position,
    contexte: &Contexte,
) -> Option<Vec<Position>> {
    let type_depart = grille.case(depart)?;
    let type_arrivee = grille.case(arrivee)?;
    if !type_depart.est_praticable_dans(contexte)
        || !type_arrivee.est_praticable_dans(contexte)
    {
        return None;
    }

    if depart == arrivee {
        return Some(vec![*depart]);
    }

    let nb_cases = grille.largeur * grille.hauteur;
    let index_de = |p: &Position| -> usize {
        (p.y as usize) * grille.largeur + (p.x as usize)
    };

    let i_de = index_de(depart);
    let i_ar = index_de(arrivee);

    let mut distances: Vec<Option<u32>> = vec![None; nb_cases];
    let mut parents: Vec<Option<usize>> = vec![None; nb_cases];
    distances[i_de] = Some(0);

    let h0 = heuristique(contexte, depart, arrivee);
    let mut file: BinaryHeap<Reverse<Noeud>> = BinaryHeap::new();
    file.push(Reverse(Noeud {
        position: *depart,
        g: 0,
        f: h0,
    }));

    while let Some(Reverse(courant)) = file.pop() {
        let i_courant = index_de(&courant.position);

        if courant.position == *arrivee {
            return Some(reconstruire_chemin(&parents, i_de, i_ar, grille.largeur));
        }

        if let Some(meilleur_g) = distances[i_courant] {
            if courant.g > meilleur_g {
                continue;
            }
        }

        for &(dx, dy) in VOISINS.iter() {
            let voisin =
                Position::nouveau(courant.position.x + dx, courant.position.y + dy);

            let cout_pas = match grille.cout_deplacement(&courant.position, &voisin, contexte) {
                Some(c) => c,
                None => continue,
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

    None
}

/// ÉTAPE 5 — Combien de cases du chemin le héros peut-il atteindre avec un
/// budget de PM donné ? Retourne le nombre de cases en INCLUANT le départ
/// (chemin[0]). Applique STRICTEMENT les règles du GDD (diagonale = 2 PM en
/// combat, = 1 en exploration) via `cout_deplacement`.
pub fn cases_parcourables(
    chemin: &[Position],
    grille: &Grille,
    contexte: &Contexte,
    pm_initial: u32,
) -> usize {
    if chemin.is_empty() {
        return 0;
    }
    let mut pm_restant = pm_initial;
    let mut nb = 1; // on est déjà sur chemin[0]
    for w in chemin.windows(2) {
        match grille.cout_deplacement(&w[0], &w[1], contexte) {
            Some(c) if c <= pm_restant => {
                pm_restant -= c;
                nb += 1;
            }
            _ => break, // PM insuffisant ou pas adjacent
        }
    }
    nb
}

// ============================================================
//  TESTS UNITAIRES
// ============================================================
#[cfg(test)]
mod tests {
    use super::*;
    use crate::TypeCase;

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
        assert_eq!(chemin.first().unwrap(), &Position::nouveau(0, 0));
        assert_eq!(chemin.last().unwrap(), &Position::nouveau(4, 4));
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
        assert_eq!(cout_chemin(&g, &chemin, &Contexte::Exploration), 4);
    }

    #[test]
    fn chemin_evite_le_mur() {
        let mut g = Grille::nouvelle(3, 3, TypeCase::Herbe);
        g.set_case(&Position::nouveau(1, 0), TypeCase::Mur);
        let chemin = pathfinding_a_star(
            &g,
            &Position::nouveau(0, 0),
            &Position::nouveau(2, 0),
            &Contexte::Combat,
        )
        .expect("un chemin doit exister en contournant le mur");
        assert!(!chemin.contains(&Position::nouveau(1, 0)));
        assert_eq!(cout_chemin(&g, &chemin, &Contexte::Combat), 4);
    }

    #[test]
    fn but_inaccessible_retourne_none() {
        let mut g = Grille::nouvelle(3, 3, TypeCase::Herbe);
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

    // --- Tests de la brique 5 : budget de PM ---

    #[test]
    fn budget_pm_tronque_le_chemin_en_combat() {
        let g = grille_5x5_herbe();
        let chemin = vec![
            Position::nouveau(0, 0),
            Position::nouveau(1, 0),
            Position::nouveau(2, 0),
            Position::nouveau(3, 0),
        ]; // 3 pas orthogonaux = 3 PM au total
        // Avec 2 PM : départ + 2 pas = 3 cases atteignables.
        assert_eq!(cases_parcourables(&chemin, &g, &Contexte::Combat, 2), 3);
        // Avec 0 PM : on ne bouge pas.
        assert_eq!(cases_parcourables(&chemin, &g, &Contexte::Combat, 0), 1);
        // Avec 10 PM : tout le chemin (4 cases).
        assert_eq!(cases_parcourables(&chemin, &g, &Contexte::Combat, 10), 4);
    }

    #[test]
    fn budget_pm_respecte_la_diagonale_a_2_pm() {
        let g = grille_5x5_herbe();
        let chemin = vec![Position::nouveau(0, 0), Position::nouveau(1, 1)]; // 1 diagonale = 2 PM
        // 1 PM ne suffit pas pour la diagonale -> on reste au départ.
        assert_eq!(cases_parcourables(&chemin, &g, &Contexte::Combat, 1), 1);
        // 2 PM suffisent -> on atteint la case diagonale.
        assert_eq!(cases_parcourables(&chemin, &g, &Contexte::Combat, 2), 2);
    }
}