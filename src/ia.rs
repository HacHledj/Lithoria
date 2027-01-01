//! Lithoria — IA minimale du monstre (approche + coup de poing).
//!
//! L'IA suit 2 phases par tour :
//! 1. Déplacement vers la case atteignable la plus proche du héros avec le
//!    budget PM (SANS marcher sur le héros, sans traverser d'obstacle).
//! 2. Si adjacent au héros après déplacement, attaque au corps à corps.

use crate::pathfinding::{cases_atteignables_avec_obstacles, pathfinding_a_star_avec_obstacles};
use crate::{Contexte, Grille, Position};

/// Résultat d'un tour d'IA.
#[derive(Debug, Clone)]
pub struct TourIA {
    /// Nouvelle position du monstre après déplacement.
    pub nouvelle_position: Position,
    /// Chemin parcouru par le monstre (positions case par case).
    pub chemin: Vec<Position>,
    /// Dégâts infligés au héros (0 si pas d'attaque).
    pub degats_infliges: u32,
    /// Message descriptif pour le HUD.
    pub message: String,
}

/// Calcule le tour d'IA du monstre.
pub fn calculer_tour_ia(
    grille: &Grille,
    pos_monstre: &Position,
    pos_heros: &Position,
    pm_monstre: u32,
    degats_coup_de_poing: u32,
) -> TourIA {
    // Phase 2 : consommer les PM de façon cohérente. On cherche, parmi les
    // cases atteignables avec le budget PM, celle qui rapproche le plus du
    // héros (distance de Manhattan minimale), sans jamais marcher sur lui ni
    // traverser d'obstacle. On s'y déplace via le chemin A* correspondant,
    // ce qui évite de gaspiller les PM restants sur un pas trop cher.
    let mut pos_courante = *pos_monstre;
    let mut pm_restants = pm_monstre;
    // Chemin réellement parcouru par le monstre (sans la case du héros).
    let mut chemin_parcouru: Vec<Position> = vec![*pos_monstre];

    if pm_monstre > 0 {
        let atteignables = cases_atteignables_avec_obstacles(
            grille,
            pos_monstre,
            pm_monstre,
            &Contexte::Combat,
            &[*pos_heros],
        );
        // Case atteignable la plus proche du héros : distance de Manhattan
        // minimale, départagée par la distance de Chebyshev puis par les
        // coordonnées (choix déterministe, indépendant de l'ordre des cases).
        let cle = |p: &Position| {
            (
                p.distance_manhattan(pos_heros),
                p.distance_chebyshev(pos_heros),
                p.x,
                p.y,
            )
        };
        let mut meilleure_case: Option<Position> = None;
        let mut meilleure_cle = cle(pos_monstre);
        for cell in &atteignables {
            if *cell == *pos_monstre || *cell == *pos_heros {
                continue;
            }
            let c = cle(cell);
            if c < meilleure_cle {
                meilleure_cle = c;
                meilleure_case = Some(*cell);
            }
        }
        if let Some(cible) = meilleure_case {
            // Chemin vers cette case (le héros reste bloqué).
            if let Some(chemin_cible) = pathfinding_a_star_avec_obstacles(
                grille,
                pos_monstre,
                &cible,
                &Contexte::Combat,
                &[*pos_heros],
            ) {
                // Consomme les PM le long de ce chemin.
                let mut pos_tmp = *pos_monstre;
                let mut pm_tmp = pm_monstre;
                let mut chemin_tmp: Vec<Position> = vec![*pos_monstre];
                for etape in chemin_cible.iter().skip(1) {
                    if *etape == *pos_heros {
                        break;
                    }
                    let Some(cout) = grille.cout_deplacement(&pos_tmp, etape, &Contexte::Combat)
                    else {
                        break;
                    };
                    if cout <= pm_tmp {
                        pm_tmp -= cout;
                        pos_tmp = *etape;
                        chemin_tmp.push(*etape);
                    } else {
                        break;
                    }
                }
                if chemin_tmp.len() >= 2 {
                    pos_courante = pos_tmp;
                    pm_restants = pm_tmp;
                    chemin_parcouru = chemin_tmp;
                }
            }
        }
    }

    // Si on est en diagonal adjacent (distance Manhattan 2), tenter de se
    // placer sur une case orthogonale adjacente au héros pour pouvoir
    // attaquer au corps à corps (qui exige une case orthogonale).
    if pos_courante.distance_manhattan(pos_heros) == 2 {
        let voisins = [
            Position::nouveau(pos_heros.x + 1, pos_heros.y),
            Position::nouveau(pos_heros.x - 1, pos_heros.y),
            Position::nouveau(pos_heros.x, pos_heros.y + 1),
            Position::nouveau(pos_heros.x, pos_heros.y - 1),
        ];
        for v in voisins.iter() {
            if !grille.est_dans(v) {
                continue;
            }
            if let Some(cout) = grille.cout_deplacement(&pos_courante, v, &Contexte::Combat)
                && cout <= pm_restants
            {
                pos_courante = *v;
                chemin_parcouru.push(*v);
                break;
            }
        }
    }

    // Phase 3 : si adjacent au héros, on attaque.
    let distance = pos_courante.distance_manhattan(pos_heros);
    let (degats, message) = if distance == 1 {
        (
            degats_coup_de_poing,
            format!(
                "Le monstre te frappe au corps à corps ! -{} PV",
                degats_coup_de_poing
            ),
        )
    } else {
        (
            0,
            format!("Le monstre se rapproche (distance: {} cases)", distance),
        )
    };

    TourIA {
        nouvelle_position: pos_courante,
        chemin: chemin_parcouru,
        degats_infliges: degats,
        message,
    }
}

// ============================================================
//  TESTS UNITAIRES
// ============================================================
#[cfg(test)]
mod tests {
    use super::*;
    use crate::TypeCase;

    #[test]
    fn monstre_adjacent_attaque() {
        let g = Grille::nouvelle(5, 5, TypeCase::Herbe);
        let tour = calculer_tour_ia(&g, &Position::nouveau(1, 2), &Position::nouveau(2, 2), 6, 8);
        assert_eq!(tour.degats_infliges, 8);
        // Déjà adjacent -> ne bouge pas (ne monte pas sur le héros).
        assert_eq!(tour.nouvelle_position, Position::nouveau(1, 2));
    }

    #[test]
    fn monstre_loin_se_rapproche() {
        let g = Grille::nouvelle(5, 5, TypeCase::Herbe);
        let tour = calculer_tour_ia(
            &g,
            &Position::nouveau(0, 0),
            &Position::nouveau(4, 4),
            4, // ← avec 4 PM, il fait 2 diagonales → arrive en (2,2), distance 2, pas adjacent
            8,
        );
        assert_eq!(tour.degats_infliges, 0);
        let dist_initiale = Position::nouveau(0, 0).distance_chebyshev(&Position::nouveau(4, 4));
        let dist_finale = tour
            .nouvelle_position
            .distance_chebyshev(&Position::nouveau(4, 4));
        assert!(dist_finale < dist_initiale);
        assert_ne!(tour.nouvelle_position, Position::nouveau(4, 4));
    }

    #[test]
    fn monstre_avec_plus_de_2_pm_avance_au_dela_de_2_cases() {
        let g = Grille::nouvelle(10, 10, TypeCase::Herbe);
        let tour = calculer_tour_ia(&g, &Position::nouveau(0, 0), &Position::nouveau(9, 0), 3, 8);
        // Avec 3 PM (>2), le monstre avance au-delà de 2 cases vers le héros.
        assert!(
            tour.chemin.len() >= 4,
            "chemin trop court : {:?}",
            tour.chemin
        );
        assert!(tour.nouvelle_position.x >= 3);
    }

    #[test]
    fn monstre_sans_pm_ne_bouge_pas() {
        let g = Grille::nouvelle(5, 5, TypeCase::Herbe);
        let tour = calculer_tour_ia(&g, &Position::nouveau(0, 0), &Position::nouveau(4, 4), 0, 8);
        assert_eq!(tour.nouvelle_position, Position::nouveau(0, 0));
        assert_eq!(tour.degats_infliges, 0);
    }

    #[test]
    fn monstre_ne_traverse_pas_les_murs() {
        let mut g = Grille::nouvelle(5, 5, TypeCase::Herbe);
        for y in 0..5 {
            g.set_case(&Position::nouveau(2, y), TypeCase::Mur);
        }
        let tour = calculer_tour_ia(
            &g,
            &Position::nouveau(1, 2),
            &Position::nouveau(3, 2),
            10,
            8,
        );
        // Le monstre ne passe JAMAIS par la colonne mur x=2.
        assert_ne!(tour.nouvelle_position.x, 2);
    }
}
