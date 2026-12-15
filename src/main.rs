//! Lithoria — Étape 9 : IA du monstre (approche A* + coup de poing).
//! Clic G = bouger | Clic D = sort | ESPACE = fin de tour | R = recommencer.

use macroquad::prelude::*;
use mon_jeu_dragon::combat::EtatCombat;
use mon_jeu_dragon::ia::calculer_tour_ia;
use mon_jeu_dragon::pathfinding::{cases_atteignables, pathfinding_a_star};
use mon_jeu_dragon::sort::{calculer_degats, cases_dans_zone, Caracteristique, FormeZone, Sort};
use mon_jeu_dragon::{Contexte, Grille, Position, TypeCase};
use std::collections::HashSet;

const TAILLE_CASE: f32 = 60.0;
const ORIGIN_X: f32 = 50.0;
const ORIGIN_Y: f32 = 100.0;
const VITESSE: f32 = 4.0;

const CARAC_LANCEUR: u32 = 30;
const NIVEAU_LANCEUR: u32 = 20;
const RESIST_MONSTRE: u32 = 25;
const DELAI_MONSTRE: f32 = 1.5;

const PV_HEROS_MAX: i32 = 100;
const PV_MONSTRE_MAX: i32 = 100;

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

#[macroquad::main("Lithoria — IA du monstre")]
async fn main() {
    let mut carte = Grille::nouvelle(6, 6, TypeCase::Herbe);
    for y in 0..5i32 {
        carte.set_case(&Position::nouveau(2, y), TypeCase::Mur);
    }
    carte.set_case(&Position::nouveau(5, 5), TypeCase::Menhir);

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

    let mut etat = EtatCombat::nouveau();
    let mut pos_heros = Position::nouveau(0, 0);
    let mut cible = Position::nouveau(4, 4);
    let mut chemin: Vec<Position> =
        pathfinding_a_star(&carte, &pos_heros, &cible, &Contexte::Combat).unwrap_or_default();
    let mut etape: usize = 0;
    let mut progression: f32 = 0.0;
    let mut anim_en_cours: bool = chemin.len() >= 2;

    let mut pos_monstre = Position::nouveau(3, 3);
    let mut pv_monstre: i32 = PV_MONSTRE_MAX;
    let mut pv_heros: i32 = PV_HEROS_MAX;

    let mut zone_sort: Vec<Position> = Vec::new();
    let mut message =
        String::from("Clic G = bouger | Clic D = sort | ESPACE = fin de tour");
    let mut monstre_attente: f32 = 0.0;
    let mut monstre_a_joue: bool = false;
    let mut combat_termine: bool = false;

    loop {
        let dt = get_frame_time();

        if combat_termine {
            // Rien d'actif : on attend le restart (R).
        } else if etat.est_tour_joueur() {
            // --- CLIC GAUCHE : déplacer ---
            if is_mouse_button_pressed(MouseButton::Left) && !anim_en_cours {
                let (mx, my) = mouse_position();
                let cx = ((mx - ORIGIN_X) / TAILLE_CASE).floor() as i32;
                let cy = ((my - ORIGIN_Y) / TAILLE_CASE).floor() as i32;
                if cx >= 0 && cx < carte.largeur as i32 && cy >= 0 && cy < carte.hauteur as i32 {
                    cible = Position::nouveau(cx, cy);
                    chemin = pathfinding_a_star(&carte, &pos_heros, &cible, &Contexte::Combat)
                        .unwrap_or_default();
                    etape = 0;
                    progression = 0.0;
                    anim_en_cours = chemin.len() >= 2;
                }
            }

            // --- CLIC DROIT : lancer le sort ---
            if is_mouse_button_pressed(MouseButton::Right) {
                let (mx, my) = mouse_position();
                let cx = ((mx - ORIGIN_X) / TAILLE_CASE).floor() as i32;
                let cy = ((my - ORIGIN_Y) / TAILLE_CASE).floor() as i32;
                let vise = Position::nouveau(cx, cy);

                if cx < 0 || cx >= carte.largeur as i32 || cy < 0 || cy >= carte.hauteur as i32 {
                    message = "Clic hors de la carte !".to_string();
                } else if !etat.peut_lancer(&boule_de_feu) {
                    message = "Pas assez de PA pour ce sort !".to_string();
                    zone_sort.clear();
                } else {
                    let dist = pos_heros.distance_chebyshev(&vise) as u32;
                    if dist < boule_de_feu.portee_min || dist > boule_de_feu.portee_max {
                        message = format!(
                            "Hors portée ({} cases, max {})",
                            dist, boule_de_feu.portee_max
                        );
                        zone_sort.clear();
                    } else {
                        etat.consommer_pa(boule_de_feu.cout_pa);
                        zone_sort = cases_dans_zone(
                            &vise,
                            &boule_de_feu.forme,
                            boule_de_feu.taille_zone,
                            &carte,
                        );
                        if pv_monstre > 0 && zone_sort.contains(&pos_monstre) {
                            let degats = calculer_degats(
                                &boule_de_feu,
                                CARAC_LANCEUR,
                                NIVEAU_LANCEUR,
                                RESIST_MONSTRE,
                                false,
                            );
                            pv_monstre -= degats as i32;
                            message = format!(
                                "Boule de Feu ! {} dégâts ({} PA / {} PM restants)",
                                degats, etat.pa_restants, etat.pm_restants
                            );
                            if pv_monstre <= 0 {
                                pv_monstre = 0;
                                message = "MONSTRE VAINCU !".to_string();
                                combat_termine = true;
                            }
                        } else if pv_monstre > 0 {
                            message = "Sort lancé, mais le monstre n'est pas dans la zone.".to_string();
                        } else {
                            message = "Le monstre est déjà vaincu.".to_string();
                        }
                    }
                }
            }

            // --- ESPACE : fin de tour ---
            if is_key_pressed(KeyCode::Space) && !anim_en_cours {
                etat.fin_de_tour();
                message = "Tour du monstre...".to_string();
                monstre_attente = 0.0;
                monstre_a_joue = false;
            }
        } else {
            // --- TOUR DU MONSTRE : IA ---
            if !monstre_a_joue {
                let tour_ia =
                    calculer_tour_ia(&carte, &pos_monstre, &pos_heros, etat.pm_restants);
                pos_monstre = tour_ia.nouvelle_position;
                pv_heros -= tour_ia.degats_infliges as i32;
                message = tour_ia.message.clone();
                if pv_heros <= 0 {
                    pv_heros = 0;
                    message = "TU AS ÉTÉ VAINCU...".to_string();
                    combat_termine = true;
                }
                monstre_a_joue = true;
                monstre_attente = 0.0;
            } else {
                monstre_attente += dt;
                if monstre_attente >= DELAI_MONSTRE {
                    etat.fin_de_tour(); // retour au joueur, budget régénéré
                    message = format!("Tour {} — à toi de jouer !", etat.num_tour);
                    monstre_a_joue = false;
                }
            }
        }

        // --- ANIMATION du héros ---
        if anim_en_cours {
            progression += VITESSE * dt;
            if progression >= 1.0 {
                let courant = chemin[etape];
                let suivant = chemin[etape + 1];
                let cout = carte
                    .cout_deplacement(&courant, &suivant, &Contexte::Combat)
                    .unwrap_or(0);
                if etat.consommer_pm(cout) {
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

        // --- RENDU ---
        clear_background(Color::new(0.1, 0.1, 0.15, 1.0));

        let zone = cases_atteignables(&carte, &pos_heros, etat.pm_restants, &Contexte::Combat);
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
                if etat.est_tour_joueur() && set_zone.contains(&(x, y)) {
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

        // Héros (vert) + barre PV verte.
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
        let bar_w_heros = TAILLE_CASE * (pv_heros.max(0) as f32 / PV_HEROS_MAX as f32);
        draw_rectangle(hpx - TAILLE_CASE / 2.0, hpy - 32.0, TAILLE_CASE, 6.0, DARKGRAY);
        draw_rectangle(hpx - TAILLE_CASE / 2.0, hpy - 32.0, bar_w_heros, 6.0, GREEN);
        draw_text(&format!("{} PV", pv_heros), hpx - 14.0, hpy - 40.0, 16.0, WHITE);

        // Cible (rouge).
        draw_circle(
            ORIGIN_X + (cible.x as f32 + 0.5) * TAILLE_CASE,
            ORIGIN_Y + (cible.y as f32 + 0.5) * TAILLE_CASE,
            12.0,
            RED,
        );

        // Monstre (violet) + barre PV rouge.
        let mpx = ORIGIN_X + (pos_monstre.x as f32 + 0.5) * TAILLE_CASE;
        let mpy = ORIGIN_Y + (pos_monstre.y as f32 + 0.5) * TAILLE_CASE;
        draw_circle(mpx, mpy, 18.0, PURPLE);
        let bar_w_monstre = TAILLE_CASE * (pv_monstre.max(0) as f32 / PV_MONSTRE_MAX as f32);
        draw_rectangle(mpx - TAILLE_CASE / 2.0, mpy - 32.0, TAILLE_CASE, 6.0, DARKGRAY);
        draw_rectangle(mpx - TAILLE_CASE / 2.0, mpy - 32.0, bar_w_monstre, 6.0, RED);
        draw_text(&format!("{} PV", pv_monstre), mpx - 14.0, mpy - 40.0, 16.0, WHITE);

        // HUD.
        let couleur_camp = if etat.est_tour_joueur() { GREEN } else { ORANGE };
        draw_text(
            &format!(
                "PA : {} / {}  |  PM : {} / {}  |  Tour {}  |  {}",
                etat.pa_restants,
                etat.pa_max,
                etat.pm_restants,
                etat.pm_max,
                etat.num_tour,
                if etat.est_tour_joueur() { "TON TOUR" } else { "TOUR DU MONSTRE" }
            ),
            20.0,
            40.0,
            24.0,
            couleur_camp,
        );
        draw_text(&message, 20.0, 70.0, 20.0, LIGHTGRAY);

        if combat_termine {
            draw_text("Appuie sur R pour recommencer", 20.0, 110.0, 24.0, YELLOW);
            if is_key_pressed(KeyCode::R) {
                etat = EtatCombat::nouveau();
                pos_heros = Position::nouveau(0, 0);
                pos_monstre = Position::nouveau(3, 3);
                cible = Position::nouveau(4, 4);
                pv_heros = PV_HEROS_MAX;
                pv_monstre = PV_MONSTRE_MAX;
                chemin = pathfinding_a_star(&carte, &pos_heros, &cible, &Contexte::Combat)
                    .unwrap_or_default();
                etape = 0;
                progression = 0.0;
                anim_en_cours = chemin.len() >= 2;
                zone_sort.clear();
                monstre_a_joue = false;
                monstre_attente = 0.0;
                combat_termine = false;
                message = "Nouveau combat !".to_string();
            }
        }

        next_frame().await;
    }
}