//! Lithoria — Étape 4 : Première fenêtre graphique.
//! On affiche la grille et le chemin A* calculé par notre moteur.

use macroquad::prelude::*;
use mon_jeu_dragon::pathfinding::pathfinding_a_star;
use mon_jeu_dragon::{Contexte, Grille, Position, TypeCase};

// Configuration de l'affichage
const TAILLE_CASE: f32 = 60.0; // Taille d'une case en pixels
const ORIGIN_X: f32 = 50.0;    // Marge gauche
const ORIGIN_Y: f32 = 100.0;   // Marge haut (pour laisser place au texte)

#[macroquad::main("Lithoria — Moteur A*")]
async fn main() {
    // 1. Création de la carte (6x6)
    let mut carte = Grille::nouvelle(6, 6, TypeCase::Herbe);

    // On place un mur vertical pour forcer le pathfinding à contourner
    for y in 0..5i32 {
        carte.set_case(&Position::nouveau(2, y), TypeCase::Mur);
    }
    // Un menhir en bas à droite
    carte.set_case(&Position::nouveau(5, 5), TypeCase::Menhir);

    let depart = Position::nouveau(0, 0);
    let mut cible = Position::nouveau(4, 4);

    // 2. Boucle principale du jeu
    loop {
        // --- GESTION DES ENTRÉES ---
        // Si on clique gauche, on change la cible
        if is_mouse_button_down(MouseButton::Left) {
            let (mx, my) = mouse_position();
            // Conversion écran -> case
            let case_x = ((mx - ORIGIN_X) / TAILLE_CASE).floor() as i32;
            let case_y = ((my - ORIGIN_Y) / TAILLE_CASE).floor() as i32;

            // Si le clic est dans la grille
            if case_x >= 0
                && case_x < carte.largeur as i32
                && case_y >= 0
                && case_y < carte.hauteur as i32
            {
                cible = Position::nouveau(case_x, case_y);
            }
        }

        // --- CALCUL DU CHEMIN (Notre moteur !) ---
        let chemin = pathfinding_a_star(&carte, &depart, &cible, &Contexte::Combat);

        // --- RENDU GRAPHIQUE ---
        clear_background(Color::new(0.1, 0.1, 0.15, 1.0)); // Fond sombre

        // Dessin de la grille
        for y in 0..(carte.hauteur as i32) {
            for x in 0..(carte.largeur as i32) {
                let pos = Position::nouveau(x, y);
                let couleur = match carte.case(&pos) {
                    Some(TypeCase::Herbe) => Color::new(0.2, 0.6, 0.2, 1.0),   // Vert
                    Some(TypeCase::Mur) => Color::new(0.4, 0.4, 0.4, 1.0),     // Gris
                    Some(TypeCase::Eau) => Color::new(0.1, 0.3, 0.8, 1.0),     // Bleu
                    Some(TypeCase::Menhir) => Color::new(0.9, 0.8, 0.2, 1.0),  // Jaune
                    None => BLACK,
                };

                let px = ORIGIN_X + (x as f32) * TAILLE_CASE;
                let py = ORIGIN_Y + (y as f32) * TAILLE_CASE;

                draw_rectangle(px, py, TAILLE_CASE, TAILLE_CASE, couleur);
                draw_rectangle_lines(px, py, TAILLE_CASE, TAILLE_CASE, 2.0, BLACK);
            }
        }

        // Dessin du chemin (si il existe)
        if let Some(ref c) = chemin {
            // Remplissage des cases du chemin
            for p in c {
                let px = ORIGIN_X + (p.x as f32) * TAILLE_CASE;
                let py = ORIGIN_Y + (p.y as f32) * TAILLE_CASE;
                draw_rectangle(px, py, TAILLE_CASE, TAILLE_CASE, Color::new(1.0, 1.0, 1.0, 0.3));
            }
            // Ligne reliant les centres
            for w in c.windows(2) {
                let a = w[0];
                let b = w[1];
                let ax = ORIGIN_X + (a.x as f32 + 0.5) * TAILLE_CASE;
                let ay = ORIGIN_Y + (a.y as f32 + 0.5) * TAILLE_CASE;
                let bx = ORIGIN_X + (b.x as f32 + 0.5) * TAILLE_CASE;
                let by = ORIGIN_Y + (b.y as f32 + 0.5) * TAILLE_CASE;
                draw_line(ax, ay, bx, by, 4.0, YELLOW);
            }
        }

        // Marqueurs Départ (Vert) et Cible (Rouge)
        let dx = ORIGIN_X + (depart.x as f32 + 0.5) * TAILLE_CASE;
        let dy = ORIGIN_Y + (depart.y as f32 + 0.5) * TAILLE_CASE;
        draw_circle(dx, dy, 15.0, GREEN);

        let tx = ORIGIN_X + (cible.x as f32 + 0.5) * TAILLE_CASE;
        let ty = ORIGIN_Y + (cible.y as f32 + 0.5) * TAILLE_CASE;
        draw_circle(tx, ty, 15.0, RED);

        // --- TEXTE D'INFORMATION (bloc corrigé) ---
        // On matche UNIQUEMENT sur `chemin`, et on calcule le coût DANS le bras.
        let texte = match &chemin {
            Some(c) => {
                let co = c
                    .windows(2)
                    .map(|w| {
                        carte
                            .cout_deplacement(&w[0], &w[1], &Contexte::Combat)
                            .unwrap_or(0)
                    })
                    .sum::<u32>();
                format!(
                    "Chemin optimal : {} PM  |  Clic gauche pour changer la cible",
                    co
                )
            }
            None => "Aucun chemin possible !".to_string(),
        };
        draw_text(&texte, 20.0, 50.0, 24.0, WHITE);

        next_frame().await;
    }
}