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
    perp: i32, // distance perpendiculaire à la ligne droite départ->arrivée (tie-break)
}

impl PartialEq for Noeud {
    fn eq(&self, autre: &Self) -> bool {
        self.f == autre.f
            && self.perp == autre.perp
            && self.g == autre.g
            && self.position == autre.position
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
            .then(self.perp.cmp(&autre.perp))
            .then(autre.g.cmp(&self.g))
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
    pathfinding_a_star_avec_obstacles(grille, depart, arrivee, contexte, &[])
}

/// Variante qui traite certaines cases comme infranchissables (ex. entités en combat).
pub fn pathfinding_a_star_avec_obstacles(
    grille: &Grille,
    depart: &Position,
    arrivee: &Position,
    contexte: &Contexte,
    bloques: &[Position],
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
    let dxg = arrivee.x - depart.x;
    let dyg = arrivee.y - depart.y;
    let mut file: BinaryHeap<Reverse<Noeud>> = BinaryHeap::new();
    file.push(Reverse(Noeud {
        position: *depart,
        g: 0,
        f: h0,
        perp: 0,
    }));

    while let Some(Reverse(courant)) = file.pop() {
        let i_courant = index_de(&courant.position);

        if courant.position == *arrivee {
            return Some(reconstruire_chemin(&parents, i_de, i_ar, grille.largeur));
        }

        if let Some(meilleur_g) = distances[i_courant]
            && courant.g > meilleur_g {
                continue;
            }

        for &(dx, dy) in VOISINS.iter() {
            let voisin =
                Position::nouveau(courant.position.x + dx, courant.position.y + dy);

            // En combat, une case occupée par une autre entité est un mur.
            if bloques.contains(&voisin) && voisin != *arrivee {
                continue;
            }

            // Corner cutting : un diagonal n'est pas autorisé si les deux
            // cases adjacentes sont toutes deux bloquantes (terrain ou entité).
            if courant.position.est_diagonale(&voisin) {
                let adj1 = Position::nouveau(voisin.x, courant.position.y);
                let adj2 = Position::nouveau(courant.position.x, voisin.y);
                let bloquant = |p: &Position| -> bool {
                    !grille.est_dans(p)
                        || !grille
                            .case(p)
                            .map(|t| t.est_praticable_dans(contexte))
                            .unwrap_or(false)
                        || (bloques.contains(p) && *p != *arrivee)
                };
                if bloquant(&adj1) && bloquant(&adj2) {
                    continue;
                }
            }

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
                let cross = (dxg * (voisin.y - depart.y) - dyg * (voisin.x - depart.x)).abs();
                file.push(Reverse(Noeud {
                    position: voisin,
                    g: g_voisin,
                    f: g_voisin + h,
                    perp: cross,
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

/// ÉTAPE 6 — Calcule TOUTES les cases atteignables depuis `depart` avec un
/// budget de `pm_max` PM. C'est l'algorithme de Dijkstra appliqué à la grille.
/// Retourne la liste des positions atteignables (incluant le départ).
pub fn cases_atteignables(
    grille: &Grille,
    depart: &Position,
    pm_max: u32,
    contexte: &Contexte,
) -> Vec<Position> {
    cases_atteignables_avec_obstacles(grille, depart, pm_max, contexte, &[])
}

/// Variante qui exclut les cases occupées par d'autres entités.
pub fn cases_atteignables_avec_obstacles(
    grille: &Grille,
    depart: &Position,
    pm_max: u32,
    contexte: &Contexte,
    bloques: &[Position],
) -> Vec<Position> {
    use std::collections::{BinaryHeap, HashMap};

    // On vérifie que la case de départ est praticable.
    if let Some(t) = grille.case(depart) {
        if !t.est_praticable_dans(contexte) {
            return vec![];
        }
    } else {
        return vec![];
    }

    let mut couts: HashMap<Position, u32> = HashMap::new();
    let mut file: BinaryHeap<Reverse<(u32, Position)>> = BinaryHeap::new();

    couts.insert(*depart, 0);
    file.push(Reverse((0, *depart)));

    while let Some(Reverse((cout_actuel, pos))) = file.pop() {
        // Si on a déjà trouvé un meilleur chemin pour cette case, on ignore.
        if let Some(&meilleur) = couts.get(&pos)
            && cout_actuel > meilleur {
                continue;
            }

        // On explore les 8 voisins.
        for &(dx, dy) in VOISINS.iter() {
            let voisin = Position::nouveau(pos.x + dx, pos.y + dy);

            // Une case occupée par une autre entité est infranchissable.
            if bloques.contains(&voisin) {
                continue;
            }

            // Corner cutting : un diagonal n'est pas autorisé si les deux
            // cases adjacentes sont toutes deux bloquantes (terrain ou entité).
            if pos.est_diagonale(&voisin) {
                let adj1 = Position::nouveau(voisin.x, pos.y);
                let adj2 = Position::nouveau(pos.x, voisin.y);
                let bloquant = |p: &Position| -> bool {
                    !grille.est_dans(p)
                        || !grille
                            .case(p)
                            .map(|t| t.est_praticable_dans(contexte))
                            .unwrap_or(false)
                        || bloques.contains(p)
                };
                if bloquant(&adj1) && bloquant(&adj2) {
                    continue;
                }
            }

            // Le coût du pas vient de nos règles du GDD.
            if let Some(cout_pas) = grille.cout_deplacement(&pos, &voisin, contexte) {
                let nouveau_cout = cout_actuel + cout_pas;
                
                if nouveau_cout <= pm_max {
                    let est_meilleur = couts
                        .get(&voisin)
                        .is_none_or(|&c| nouveau_cout < c);
                    
                    if est_meilleur {
                        couts.insert(voisin, nouveau_cout);
                        file.push(Reverse((nouveau_cout, voisin)));
                    }
                }
            }
        }
    }

    couts.into_keys().filter(|p| !bloques.contains(p)).collect()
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
    
    // --- Tests de la brique 6 : zone de déplacement (Dijkstra) ---
    #[test]
    fn zone_atteignable_3pm_combat() {
        let g = grille_5x5_herbe();
        let zone = cases_atteignables(&g, &Position::nouveau(2, 2), 3, &Contexte::Combat);
        // Avec 3 PM en combat, on peut faire des combinaisons orthogonal + diagonal.
        // Distance 0: 1 + Distance 1: 4 + Distance 2: 8 + Distance 3: 8 = 21 cases.
        assert_eq!(zone.len(), 21);
        assert!(zone.contains(&Position::nouveau(2, 2))); // centre
        assert!(zone.contains(&Position::nouveau(2, 0))); // 2 pas au nord
    }

    #[test]
    fn zone_atteignable_respecte_les_murs() {
        let mut g = Grille::nouvelle(5, 5, TypeCase::Herbe);
        // Mur vertical en x=3.
        for y in 0..5 {
            g.set_case(&Position::nouveau(3, y), TypeCase::Mur);
        }
        let zone = cases_atteignables(&g, &Position::nouveau(2, 2), 10, &Contexte::Combat);
        // Avec 10 PM, on ne peut PAS traverser le mur en x=3.
        assert!(!zone.contains(&Position::nouveau(4, 2)));
    }

    #[test]
    fn zone_atteignable_diagonale_coute_2_pm() {
        let g = grille_5x5_herbe();
        let zone = cases_atteignables(&g, &Position::nouveau(2, 2), 2, &Contexte::Combat);
        // Avec 2 PM en combat : on peut faire 2 orthogonaux (1+1) OU 1 diagonal (2).
        // Distance 0: 1 + Distance 1: 4 + Distance 2: 8 = 13 cases.
        assert_eq!(zone.len(), 13);
        assert!(zone.contains(&Position::nouveau(3, 3))); // diagonale
        assert!(zone.contains(&Position::nouveau(0, 2))); // 2 orthogonaux
    }
}