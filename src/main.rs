//! Lithoria — Étape 6 : Vrai highlight Dofus (Dijkstra) + déplacement animé.

use macroquad::prelude::*;
use mon_jeu_dragon::pathfinding::{cases_atteignables, pathfinding_a_star};
use mon_jeu_dragon::{Contexte, Grille, Position, TypeCase};
use std::collections::HashSet;

const TAILLE_CASE: f32 = 60.0;
const ORIGIN_X: f32 = 50.0;
const ORIGIN_Y: f32 = 100.0;

const BUDGET_PM: u32 = 10;
const VITESSE: f32 = 4.0;

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

#[macroquad::main("Lithoria — vrai highlight Dofus")]
async fn main() {
    let mut carte = Grille::nouvelle(6, 6, TypeCase::Herbe);
    for y in 0..5i32 {
        carte.set_case(&Position::nouveau(2, y), TypeCase::Mur);
    }
    carte.set_case(&Position::nouveau(5, 5), TypeCase::Menhir);

    let mut pos_heros = Position::nouveau(0, 0);
    let mut cible = Position::nouveau(4, 4);
    let mut chemin: Vec<Position> =
        pathfinding_a_star(&carte, &pos_heros, &cible, &Contexte::Combat)
            .unwrap_or_default();
    let mut pm_restants: u32 = BUDGET_PM;
    let mut etape: usize = 0;
    let mut progression: f32 = 0.0;
    let mut anim_en_cours: bool = chemin.len() >= 2;

    loop {
        // --- 1. ENTRÉES ---
        if is_mouse_button_pressed(MouseButton::Left) {
            let (mx, my) = mouse_position();
            let case_x = ((mx - ORIGIN_X) / TAILLE_CASE).floor() as i32;
            let case_y = ((my - ORIGIN_Y) / TAILLE_CASE).floor() as i32;
            if case_x >= 0
                && case_x < carte.largeur as i32
                && case_y >= 0
                && case_y < carte.hauteur as i32
            {
                cible = Position::nouveau(case_x, case_y);
                chemin = pathfinding_a_star(&carte, &pos_heros, &cible, &Contexte::Combat)
                    .unwrap_or_default();
                pm_restants = BUDGET_PM;
                etape = 0;
                progression = 0.0;
                anim_en_cours = chemin.len() >= 2;
            }
        }

        // --- 2. ANIMATION ---
        if anim_en_cours {
            let dt = get_frame_time();
            progression += VITESSE * dt;
            if progression >= 1.0 {
                let courant = chemin[etape];
                let suivant = chemin[etape + 1];
                let cout = carte
                    .cout_deplacement(&courant, &suivant, &Contexte::Combat)
                    .unwrap_or(0);
                if cout <= pm_restants {
                    pm_restants -= cout;
                    pos_heros = suivant;
                    etape += 1;
                    progression = 0.0;
                    if etape + 1 >= chemin.len() {
                        anim_en_cours = false;
                    }
                } else {
                    progression = 0.0;
                    anim_en_cours = false;
                }
            }
        }

        // --- 3. RENDU ---
        clear_background(Color::new(0.1, 0.1, 0.15, 1.0));

        // Calcul de la zone atteignable (Dijkstra) depuis la position ACTUELLE du héros.
        let zone = cases_atteignables(&carte, &pos_heros, pm_restants, &Contexte::Combat);
        let set_zone: HashSet<(i32, i32)> = zone.iter().map(|p| (p.x, p.y)).collect();

        // Dessin de la carte + highlight bleu.
        for y in 0..(carte.hauteur as i32) {
            for x in 0..(carte.largeur as i32) {
                let pos = Position::nouveau(x, y);
                let couleur_fond = match carte.case(&pos) {
                    Some(TypeCase::Herbe) => Color::new(0.2, 0.6, 0.2, 1.0),
                    Some(TypeCase::Mur) => Color::new(0.4, 0.4, 0.4, 1.0),
                    Some(TypeCase::Eau) => Color::new(0.1, 0.3, 0.8, 1.0),
                    Some(TypeCase::Menhir) => Color::new(0.9, 0.8, 0.2, 1.0),
                    None => BLACK,
                };
                
                let px = ORIGIN_X + (x as f32) * TAILLE_CASE;
                let py = ORIGIN_Y + (y as f32) * TAILLE_CASE;

                // 1. D'abord le fond de la case (herbe, mur, eau, menhir).
                draw_rectangle(px, py, TAILLE_CASE, TAILLE_CASE, couleur_fond);

                // 2. PUIS le bleu de la zone atteignable, par-dessus le fond.
                if set_zone.contains(&(x, y)) {
                    draw_rectangle(px, py, TAILLE_CASE, TAILLE_CASE, Color::new(0.3, 0.6, 1.0, 0.45));
                }

                // 3. Enfin la bordure noire.
                draw_rectangle_lines(px, py, TAILLE_CASE, TAILLE_CASE, 2.0, BLACK);
            }
        }

        // Ligne du chemin (jaune).
        for w in chemin.windows(2) {
            let a = w[0];
            let b = w[1];
            let ax = ORIGIN_X + (a.x as f32 + 0.5) * TAILLE_CASE;
            let ay = ORIGIN_Y + (a.y as f32 + 0.5) * TAILLE_CASE;
            let bx = ORIGIN_X + (b.x as f32 + 0.5) * TAILLE_CASE;
            let by = ORIGIN_Y + (b.y as f32 + 0.5) * TAILLE_CASE;
            draw_line(ax, ay, bx, by, 3.0, YELLOW);
        }

        // Position visuelle du héros (interpolation).
        let (hx, hy) = if anim_en_cours && etape + 1 < chemin.len() {
            let a = chemin[etape];
            let b = chemin[etape + 1];
            let t = progression.clamp(0.0, 1.0);
            (lerp(a.x as f32, b.x as f32, t), lerp(a.y as f32, b.y as f32, t))
        } else {
            (pos_heros.x as f32, pos_heros.y as f32)
        };
        let hpx = ORIGIN_X + (hx + 0.5) * TAILLE_CASE;
        let hpy = ORIGIN_Y + (hy + 0.5) * TAILLE_CASE;
        draw_circle(hpx, hpy, 16.0, GREEN);

        // Marqueur cible (rouge).
        let tx = ORIGIN_X + (cible.x as f32 + 0.5) * TAILLE_CASE;
        let ty = ORIGIN_Y + (cible.y as f32 + 0.5) * TAILLE_CASE;
        draw_circle(tx, ty, 12.0, RED);

        // HUD.
        draw_text(
            &format!("PM restants : {} / {}", pm_restants, BUDGET_PM),
            20.0,
            40.0,
            26.0,
            WHITE,
        );
        draw_text(
            "Clic gauche : le héros avance et le rayon bleu se met à jour (Dijkstra)",
            20.0,
            70.0,
            20.0,
            LIGHTGRAY,
        );

        next_frame().await;
    }
}