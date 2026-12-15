//! Lithoria — Étape 5 : déplacement animé du héros + highlight des cases
//! atteignables. Le héros glisse case par case le long du chemin A* et
//! consomme ses PM (diagonale = 2 PM en combat, règle du GDD).

use macroquad::prelude::*;
use mon_jeu_dragon::pathfinding::{cases_parcourables, pathfinding_a_star};
use mon_jeu_dragon::{Contexte, Grille, Position, TypeCase};

const TAILLE_CASE: f32 = 60.0;
const ORIGIN_X: f32 = 50.0;
const ORIGIN_Y: f32 = 100.0;

const BUDGET_PM: u32 = 10;   // PM disponibles par déplacement
const VITESSE: f32 = 4.0;    // cases parcourues par seconde

/// Interpolation affine : p(t) = a + (b - a) * t, pour t dans [0;1].
fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

#[macroquad::main("Lithoria — déplacement animé")]
async fn main() {
    // Carte 6x6 avec un mur vertical et un menhir.
    let mut carte = Grille::nouvelle(6, 6, TypeCase::Herbe);
    for y in 0..5i32 {
        carte.set_case(&Position::nouveau(2, y), TypeCase::Mur);
    }
    carte.set_case(&Position::nouveau(5, 5), TypeCase::Menhir);

    // --- État du héros (variables MUTABLES hors de la boucle) ---
    let mut pos_heros = Position::nouveau(0, 0);
    let mut cible = Position::nouveau(4, 4);
    let mut chemin: Vec<Position> =
        pathfinding_a_star(&carte, &pos_heros, &cible, &Contexte::Combat)
            .unwrap_or_default();
    let mut pm_restants: u32 = BUDGET_PM;
    let mut etape: usize = 0;        // on va de chemin[etape] vers chemin[etape+1]
    let mut progression: f32 = 0.0;  // 0.0 -> 1.0 dans le pas courant
    let mut anim_en_cours: bool = chemin.len() >= 2;

    loop {
        // --- 1. ENTRÉES : un clic (press) relance un déplacement ---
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

        // --- 2. ANIMATION : avancer le long du chemin en consommant les PM ---
        if anim_en_cours {
            let dt = get_frame_time(); // temps écoulé depuis la dernière image
            progression += VITESSE * dt;
            if progression >= 1.0 {
                let courant = chemin[etape];
                let suivant = chemin[etape + 1];
                let cout = carte
                    .cout_deplacement(&courant, &suivant, &Contexte::Combat)
                    .unwrap_or(0);
                if cout <= pm_restants {
                    pm_restants -= cout;   // règle GDD : diag = 2 PM, ortho = 1 PM
                    pos_heros = suivant;
                    etape += 1;
                    progression = 0.0;
                    if etape + 1 >= chemin.len() {
                        anim_en_cours = false; // arrivé à destination
                    }
                } else {
                    // PM insuffisants pour le prochain pas -> on s'arrête ici.
                    progression = 0.0;
                    anim_en_cours = false;
                }
            }
        }

        // --- 3. RENDU ---
        clear_background(Color::new(0.1, 0.1, 0.15, 1.0));

        // Cases de la carte.
        for y in 0..(carte.hauteur as i32) {
            for x in 0..(carte.largeur as i32) {
                let pos = Position::nouveau(x, y);
                let couleur = match carte.case(&pos) {
                    Some(TypeCase::Herbe) => Color::new(0.2, 0.6, 0.2, 1.0),
                    Some(TypeCase::Mur) => Color::new(0.4, 0.4, 0.4, 1.0),
                    Some(TypeCase::Eau) => Color::new(0.1, 0.3, 0.8, 1.0),
                    Some(TypeCase::Menhir) => Color::new(0.9, 0.8, 0.2, 1.0),
                    None => BLACK,
                };
                let px = ORIGIN_X + (x as f32) * TAILLE_CASE;
                let py = ORIGIN_Y + (y as f32) * TAILLE_CASE;
                draw_rectangle(px, py, TAILLE_CASE, TAILLE_CASE, couleur);
                draw_rectangle_lines(px, py, TAILLE_CASE, TAILLE_CASE, 2.0, BLACK);
            }
        }

        // Highlight BLEU des cases atteignables avec le budget PM (règle GDD).
        let nb_atteignables =
            cases_parcourables(&chemin, &carte, &Contexte::Combat, BUDGET_PM);
        for i in 0..nb_atteignables {
            let p = chemin[i];
            let px = ORIGIN_X + (p.x as f32) * TAILLE_CASE;
            let py = ORIGIN_Y + (p.y as f32) * TAILLE_CASE;
            draw_rectangle(px, py, TAILLE_CASE, TAILLE_CASE, Color::new(0.3, 0.6, 1.0, 0.35));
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

        // Position VISUELLE du héros (interpolation entre deux cases).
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
        draw_circle(hpx, hpy, 16.0, GREEN); // le héros

        // Marqueur cible (rouge).
        let tx = ORIGIN_X + (cible.x as f32 + 0.5) * TAILLE_CASE;
        let ty = ORIGIN_Y + (cible.y as f32 + 0.5) * TAILLE_CASE;
        draw_circle(tx, ty, 12.0, RED);

        // HUD : PM restants + info.
        draw_text(
            &format!("PM restants : {} / {}", pm_restants, BUDGET_PM),
            20.0,
            40.0,
            26.0,
            WHITE,
        );
        draw_text(
            "Clic gauche pour envoyer le héros (le bleu = cases atteignables)",
            20.0,
            70.0,
            20.0,
            LIGHTGRAY,
        );

        next_frame().await;
    }
}