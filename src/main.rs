//! Lithoria — Étape 7 : sorts, zones d'effet et dégâts sur un monstre.
//! Clic GAUCHE = déplacer le héros. Clic DROIT = lancer la Boule de Feu.

use macroquad::prelude::*;
use mon_jeu_dragon::pathfinding::{cases_atteignables, pathfinding_a_star};
use mon_jeu_dragon::sort::{calculer_degats, cases_dans_zone, Caracteristique, FormeZone, Sort};
use mon_jeu_dragon::{Contexte, Grille, Position, TypeCase};
use std::collections::HashSet;

const TAILLE_CASE: f32 = 60.0;
const ORIGIN_X: f32 = 50.0;
const ORIGIN_Y: f32 = 100.0;

const BUDGET_PM: u32 = 10;
const VITESSE: f32 = 4.0;

const CARAC_LANCEUR: u32 = 30; // Intelligence du héros
const NIVEAU_LANCEUR: u32 = 20;
const RESIST_MONSTRE: u32 = 25; // % de résistance aux dégâts

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

#[macroquad::main("Lithoria — sorts et zones d'effet")]
async fn main() {
    let mut carte = Grille::nouvelle(6, 6, TypeCase::Herbe);
    for y in 0..5i32 {
        carte.set_case(&Position::nouveau(2, y), TypeCase::Mur);
    }
    carte.set_case(&Position::nouveau(5, 5), TypeCase::Menhir);

    // Le sort de test (Boule de Feu, croix de taille 1, portée 1..4).
    let boule_de_feu = Sort {
        nom: "Boule de Feu",
        cout_pa: 3,
        portee_min: 1,
        portee_max: 4,
        forme: FormeZone::Croix,
        taille_zone: 1,
        degats_base: 5,
        caracteristique: Caracteristique::Intelligence,
    };

    // --- État du héros ---
    let mut pos_heros = Position::nouveau(0, 0);
    let mut cible = Position::nouveau(4, 4);
    let mut chemin: Vec<Position> =
        pathfinding_a_star(&carte, &pos_heros, &cible, &Contexte::Combat).unwrap_or_default();
    let mut pm_restants: u32 = BUDGET_PM;
    let mut etape: usize = 0;
    let mut progression: f32 = 0.0;
    let mut anim_en_cours: bool = chemin.len() >= 2;

    // --- État du monstre (cercle violet) ---
    let monstre = Position::nouveau(3, 3);
    let mut pv_monstre: i32 = 100;

    // --- État de la dernière zone de sort (pour l'affichage) ---
    let mut zone_sort: Vec<Position> = Vec::new();
    let mut message = String::from("Clic G = bouger  |  Clic D = lancer la Boule de Feu");

    loop {
        // --- 1. CLIC GAUCHE : déplacer le héros ---
        if is_mouse_button_pressed(MouseButton::Left) {
            let (mx, my) = mouse_position();
            let cx = ((mx - ORIGIN_X) / TAILLE_CASE).floor() as i32;
            let cy = ((my - ORIGIN_Y) / TAILLE_CASE).floor() as i32;
            if cx >= 0 && cx < carte.largeur as i32 && cy >= 0 && cy < carte.hauteur as i32 {
                cible = Position::nouveau(cx, cy);
                chemin = pathfinding_a_star(&carte, &pos_heros, &cible, &Contexte::Combat)
                    .unwrap_or_default();
                pm_restants = BUDGET_PM;
                etape = 0;
                progression = 0.0;
                anim_en_cours = chemin.len() >= 2;
            }
        }

        // --- 2. CLIC DROIT : lancer le sort sur la case visée ---
        if is_mouse_button_pressed(MouseButton::Right) {
            let (mx, my) = mouse_position();
            let cx = ((mx - ORIGIN_X) / TAILLE_CASE).floor() as i32;
            let cy = ((my - ORIGIN_Y) / TAILLE_CASE).floor() as i32;
            let vise = Position::nouveau(cx, cy);

            if cx < 0 || cx >= carte.largeur as i32 || cy < 0 || cy >= carte.hauteur as i32 {
                message = "Clic hors de la carte !".to_string();
            } else {
                // Vérification de la portée (distance de Chebyshev).
                let dist = pos_heros.distance_chebyshev(&vise) as u32;
                if dist < boule_de_feu.portee_min || dist > boule_de_feu.portee_max {
                    message = format!("Hors portée ({} cases, max {})", dist, boule_de_feu.portee_max);
                    zone_sort.clear();
                } else {
                    zone_sort = cases_dans_zone(&vise, &boule_de_feu.forme, boule_de_feu.taille_zone, &carte);
                    if pv_monstre > 0 && zone_sort.contains(&monstre) {
                        let degats = calculer_degats(
                            &boule_de_feu,
                            CARAC_LANCEUR,
                            NIVEAU_LANCEUR,
                            RESIST_MONSTRE,
                            false,
                        );
                        pv_monstre -= degats as i32;
                        message = format!("Boule de Feu ! {} dégâts ({} PM restants)", degats, pm_restants);
                        if pv_monstre <= 0 {
                            pv_monstre = 0;
                            message = "MONSTRE VAINCU !".to_string();
                        }
                    } else if pv_monstre > 0 {
                        message = "Sort lancé, mais le monstre n'est pas dans la zone.".to_string();
                    } else {
                        message = "Le monstre est déjà vaincu.".to_string();
                    }
                }
            }
        }

        // --- 3. ANIMATION du héros ---
        if anim_en_cours {
            let dt = get_frame_time();
            progression += VITESSE * dt;
            if progression >= 1.0 {
                let courant = chemin[etape];
                let suivant = chemin[etape + 1];
                let cout = carte.cout_deplacement(&courant, &suivant, &Contexte::Combat).unwrap_or(0);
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

        // --- 4. RENDU (ordre : fond -> bleu -> rouge -> bordure -> marqueurs) ---
        clear_background(Color::new(0.1, 0.1, 0.15, 1.0));

        let zone = cases_atteignables(&carte, &pos_heros, pm_restants, &Contexte::Combat);
        let set_zone: HashSet<(i32, i32)> = zone.iter().map(|p| (p.x, p.y)).collect();
        let set_zone_sort: HashSet<(i32, i32)> = zone_sort.iter().map(|p| (p.x, p.y)).collect();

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

                draw_rectangle(px, py, TAILLE_CASE, TAILLE_CASE, couleur_fond);
                if set_zone.contains(&(x, y)) {
                    draw_rectangle(px, py, TAILLE_CASE, TAILLE_CASE, Color::new(0.3, 0.6, 1.0, 0.45));
                }
                if set_zone_sort.contains(&(x, y)) {
                    draw_rectangle(px, py, TAILLE_CASE, TAILLE_CASE, Color::new(1.0, 0.2, 0.2, 0.5));
                }
                draw_rectangle_lines(px, py, TAILLE_CASE, TAILLE_CASE, 2.0, BLACK);
            }
        }

        for w in chemin.windows(2) {
            let a = w[0];
            let b = w[1];
            let ax = ORIGIN_X + (a.x as f32 + 0.5) * TAILLE_CASE;
            let ay = ORIGIN_Y + (a.y as f32 + 0.5) * TAILLE_CASE;
            let bx = ORIGIN_X + (b.x as f32 + 0.5) * TAILLE_CASE;
            let by = ORIGIN_Y + (b.y as f32 + 0.5) * TAILLE_CASE;
            draw_line(ax, ay, bx, by, 3.0, YELLOW);
        }

        let (hx, hy) = if anim_en_cours && etape + 1 < chemin.len() {
            let a = chemin[etape];
            let b = chemin[etape + 1];
            let t = progression.clamp(0.0, 1.0);
            (lerp(a.x as f32, b.x as f32, t), lerp(a.y as f32, b.y as f32, t))
        } else {
            (pos_heros.x as f32, pos_heros.y as f32)
        };
        draw_circle(ORIGIN_X + (hx + 0.5) * TAILLE_CASE, ORIGIN_Y + (hy + 0.5) * TAILLE_CASE, 16.0, GREEN);

        draw_circle(ORIGIN_X + (cible.x as f32 + 0.5) * TAILLE_CASE, ORIGIN_Y + (cible.y as f32 + 0.5) * TAILLE_CASE, 12.0, RED);

        // Le monstre (violet) + sa barre de PV.
        let mpx = ORIGIN_X + (monstre.x as f32 + 0.5) * TAILLE_CASE;
        let mpy = ORIGIN_Y + (monstre.y as f32 + 0.5) * TAILLE_CASE;
        draw_circle(mpx, mpy, 18.0, PURPLE);
        let bar_w = TAILLE_CASE * (pv_monstre.max(0) as f32 / 100.0);
        draw_rectangle(mpx - TAILLE_CASE / 2.0, mpy - 30.0, TAILLE_CASE, 6.0, DARKGRAY);
        draw_rectangle(mpx - TAILLE_CASE / 2.0, mpy - 30.0, bar_w, 6.0, RED);
        draw_text(&format!("{} PV", pv_monstre), mpx - 14.0, mpy - 38.0, 16.0, WHITE);

        // HUD.
        draw_text(&format!("PM restants : {} / {}", pm_restants, BUDGET_PM), 20.0, 40.0, 26.0, WHITE);
        draw_text(&message, 20.0, 70.0, 20.0, LIGHTGRAY);

        next_frame().await;
    }
}