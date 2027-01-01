//! Lithoria — IA minimale du monstre (approche + coup de poing).
//!
//! L'IA suit 3 phases par tour :
//! 1. Calcul du chemin A* vers le héros.
//! 2. Avance le long du chemin tant qu'il a des PM (SANS marcher sur le héros).
//! 3. Si adjacent au héros après déplacement, attaque au corps à corps.
//!
//! Note : si un pas en diagonale coûte plus que les PM restants, le monstre
//! dépense le PM restant sur une case orthogonale qui le rapproche.

use crate::pathfinding::pathfinding_a_star_avec_obstacles;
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
    // Phase 1 : calcul du chemin A* vers le héros (héros considéré comme bloqué).
    let chemin = pathfinding_a_star_avec_obstacles(
        grille,
        pos_monstre,
        pos_heros,
        &Contexte::Combat,
        &[*pos_heros],
    );

    // Phase 2 : avancer le long du chemin avec le budget PM.
    let mut pos_courante = *pos_monstre;
    let mut pm_restants = pm_monstre;
    // Chemin réellement parcouru par le monstre (sans la case du héros).
    let mut chemin_parcouru: Vec<Position> = vec![*pos_monstre];

    if let Some(ref c) = chemin {
        // On parcourt le chemin SANS le premier élément (= position actuelle).
        for etape in c.iter().skip(1) {
            // Règle : le monstre ne monte JAMAIS sur le héros.
            if etape == pos_heros {
                break;
            }
            let Some(cout) = grille.cout_deplacement(&pos_courante, etape, &Contexte::Combat)
            else {
                break; // pas invalide : on s'arrête
            };
            if cout <= pm_restants {
                pm_restants -= cout;
                pos_courante = *etape;
                chemin_parcouru.push(*etape);
            } else {
                // Diagonale trop chère : on dépense le PM restant sur l'une
                // de ses deux moitiés orthogonales.
                if pos_courante.est_diagonale(etape) {
                    let moities = [
                        Position::nouveau(etape.x, pos_courante.y),
                        Position::nouveau(pos_courante.x, etape.y),
                    ];
                    let moitie = moities.iter().find(|m| {
                        *m != pos_heros
                            && grille
                                .cout_deplacement(&pos_courante, m, &Contexte::Combat)
                                .is_some_and(|c| c <= pm_restants)
                    });
                    if let Some(m) = moitie {
                        pm_restants -= 1;
                        pos_courante = *m;
                        chemin_parcouru.push(*m);
                    }
                }
                break;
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
    fn monstre_decale_d_une_ligne_utilise_tous_ses_pm() {
        let g = Grille::nouvelle(15, 15, TypeCase::Herbe);
        let monstre = Position::nouveau(7, 7);
        for loin in [-6, -5, -4, -3, 3, 4, 5, 6] {
            for decalage in [-1, 1] {
                for heros in [
                    Position::nouveau(7 + loin, 7 + decalage),
                    Position::nouveau(7 + decalage, 7 + loin),
                ] {
                    let tour = calculer_tour_ia(&g, &monstre, &heros, 3, 8);
                    assert_eq!(
                        tour.nouvelle_position.distance_manhattan(&heros),
                        monstre.distance_manhattan(&heros) - 3,
                        "héros {heros:?}, chemin {:?}",
                        tour.chemin
                    );
                }
            }
        }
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
