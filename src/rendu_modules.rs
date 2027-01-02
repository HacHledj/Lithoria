use super::*;

impl App {
    pub fn dessiner_module_suivi_quetes(m: &mut Moteur3D, etat: &ModuleHud) {
        let (x0, y0) = etat.position;
        m.ui_text(
            x0 + 12.0,
            y0 + etat.hauteur_barre() + 12.0,
            "Aucune quête suivie.",
            14.0,
            [0.83, 0.83, 0.83, 1.0],
        );
        m.ui_text(
            x0 + 12.0,
            y0 + 62.0,
            "Ouvre le panneau Quêtes pour en choisir une.",
            11.0,
            [0.6, 0.6, 0.6, 1.0],
        );
    }

    pub fn dessiner_module_mini_carte(
        m: &mut Moteur3D,
        etat: &mut ModuleHud,
        pos_joueur: &Position,
    ) {
        let (x0, y0) = etat.position;
        m.ui_text(
            x0 + 8.0,
            y0 + etat.taille.1 - 18.0,
            &format!("Joueur : ({}, {})", pos_joueur.x, pos_joueur.y),
            10.0,
            [1.0, 1.0, 1.0, 1.0],
        );
        etat.enregistrer_min_contenu(10.0, 10.0);
    }

    pub fn dessiner_module_groupe(m: &mut Moteur3D, etat: &ModuleHud) {
        let (x0, y0) = etat.position;
        m.ui_text(
            x0 + 12.0,
            y0 + etat.hauteur_barre() + 12.0,
            "Groupe : vous seul",
            14.0,
            [1.0, 1.0, 1.0, 1.0],
        );
        m.ui_text(
            x0 + 12.0,
            y0 + 62.0,
            "Invitez des joueurs pour former un groupe.",
            11.0,
            [0.6, 0.6, 0.6, 1.0],
        );
    }

    pub fn dessiner_module_alterations(m: &mut Moteur3D, etat: &ModuleHud) {
        let (x0, y0) = etat.position;
        m.ui_text(
            x0 + 12.0,
            y0 + etat.hauteur_barre() + 12.0,
            "Aucune altération active.",
            14.0,
            [0.83, 0.83, 0.83, 1.0],
        );
    }

    pub fn dessiner_module_emotes(m: &mut Moteur3D, etat: &ModuleHud, mouse_pos: (f32, f32)) {
        let (x0, y0) = etat.position;
        let (mx, my) = mouse_pos;
        let emotes = ["Salut", "Bravo", "Rire", "Triste", "Colère", "Merci"];
        let cell = 20.0;
        let col_pitch = 26.0;
        let row_pitch = 26.0;
        let mut emote_survole: Option<&str> = None;
        for (i, e) in emotes.iter().enumerate() {
            let col = i % 3;
            let row = i / 3;
            let cx = x0 + 6.0 + col as f32 * col_pitch;
            let cy = y0 + etat.hauteur_barre() + 6.0 + row as f32 * row_pitch;
            let survole = mx >= cx && mx <= cx + cell && my >= cy && my <= cy + cell;
            let fond = if survole {
                [0.26, 0.3, 0.52, 0.98]
            } else {
                [0.15, 0.15, 0.3, 0.9]
            };
            m.ui_rect(cx, cy, cell, cell, fond);
            if survole {
                emote_survole = Some(e);
            }
        }
        if let Some(e) = emote_survole {
            Self::dessiner_infobulle_survol(m, mx, my, e);
        }
    }

    pub fn dessiner_module_jauges_experience(
        m: &mut Moteur3D,
        etat: &mut ModuleHud,
        heros: &Heros,
        mouse_pos: (f32, f32),
    ) {
        let (x0, y0) = etat.position;
        let req = Heros::experience_requise(heros.niveau).max(1);
        let ratio = (heros.experience as f32 / req as f32).clamp(0.0, 1.0);
        let texte_niv = format!("NIV. {}", heros.niveau);
        let niv_w = m.ui_text_largeur(&texte_niv, 12.0);
        let x = x0 + 6.0;
        let y = y0 + etat.hauteur_barre() + 6.0;
        let bar_w = (etat.taille.0 - 6.0 - 6.0 - niv_w - 6.0).max(40.0);
        let bar_h = 12.0;
        m.ui_rect(x, y, bar_w, bar_h, [0.15, 0.15, 0.2, 0.95]);
        m.ui_rect(x, y, bar_w * ratio, bar_h, [0.7059, 0.3373, 0.9216, 0.95]);
        let texte_exp = format!("{} / {}", heros.experience, req);
        let decalage = m.ui_decalage_vertical(11.0, bar_h);
        m.ui_text_centre(
            x + bar_w / 2.0,
            y + decalage,
            &texte_exp,
            11.0,
            [1.0, 1.0, 1.0, 0.95],
        );
        m.ui_text(
            x + bar_w + 6.0,
            y + m.ui_decalage_vertical(12.0, bar_h),
            &texte_niv,
            12.0,
            [1.0, 1.0, 1.0, 1.0],
        );
        let (mx, my) = mouse_pos;
        if mx >= x && mx <= x + bar_w && my >= y && my <= y + bar_h {
            Self::dessiner_infobulle_survol(
                m,
                mx,
                my,
                &format!("Expérience : {} / {}", heros.experience, req),
            );
        }
        etat.enregistrer_min_contenu(6.0 + 40.0 + 6.0 + niv_w + 6.0, 24.0);
    }

    pub fn dessiner_module_vie_caracteristiques(
        m: &mut Moteur3D,
        etat: &mut ModuleHud,
        mode: Mode,
        heros: &Heros,
        partie: &Partie,
        mouse_pos: (f32, f32),
    ) {
        let stats = heros.stats();
        let e = if partie.etat.est_tour_joueur() {
            &partie.etat
        } else {
            &partie.etat_joueur
        };
        let (pv, pv_max, pa, pm, po) = if mode == Mode::Combat {
            (
                partie.pv_heros,
                partie.pv_heros_max,
                e.pa_restants,
                e.pm_restants,
                stats.po + partie.po_bonus,
            )
        } else {
            (stats.pv_max, stats.pv_max, stats.pa, stats.pm, stats.po)
        };
        App::dessiner_module_vie(m, etat, (pv, pv_max), (pa, pm, po, stats.pi), mouse_pos);
        let e = etat.taille_badges / 100.0;
        etat.enregistrer_min_contenu((99.0 * e + 4.0).max(10.0), (84.0 * e + 4.0).max(10.0));
    }

    pub fn dessiner_module_ordre_combattants(m: &mut Moteur3D, etat: &ModuleHud, partie: &Partie) {
        let (x0, y0) = etat.position;
        let tour = partie.etat.num_tour;
        // La barre de titre est verticale à gauche : le contenu
        // commence à droite de cette barre.
        let barre_gauche = etat.largeur_barre_gauche();
        let box_size = 55.0f32;
        let gap = 8.0f32;
        // Même marge de 6 px en haut que sur les autres côtés.
        // Le décalage de 7 px du combattant actif est un effet de
        // style : il ne compte pas dans la taille minimale et peut
        // déborder du cadre.
        let base_y = y0 + 6.0;
        m.ui_mesure_plancher_haut(base_y);
        // Zone rectangle 20 x 55 entre la barre de titre et les
        // combattants : petits pictogrammes avec numéros.
        let rx = x0 + barre_gauche + 6.0;
        m.ui_rect(rx, base_y, 20.0, box_size, [0.12, 0.12, 0.2, 0.95]);
        // Pictogramme sablier (numéro de tour).
        let or = [1.0, 0.8, 0.3, 1.0];
        m.ui_polygone(
            &[
                (rx + 4.0, base_y + 5.0),
                (rx + 16.0, base_y + 5.0),
                (rx + 10.0, base_y + 14.0),
            ],
            or,
        );
        m.ui_polygone(
            &[
                (rx + 4.0, base_y + 23.0),
                (rx + 16.0, base_y + 23.0),
                (rx + 10.0, base_y + 14.0),
            ],
            or,
        );
        let num = tour.to_string();
        let num_w = m.ui_text_largeur(&num, 14.0);
        m.ui_text(
            rx + (20.0 - num_w) / 2.0,
            base_y + 31.0,
            &num,
            14.0,
            [1.0, 1.0, 1.0, 1.0],
        );
        let x = rx + 20.0 + 6.0;
        let joueur_actif = partie.etat.est_tour_joueur();
        let monstre_actif = partie.placement_termine && !joueur_actif;
        // Encadré du héros (allié : bleu).
        let hero_y = if joueur_actif && partie.placement_termine {
            base_y - 7.0
        } else {
            base_y
        };
        m.ui_rect(x, hero_y, box_size, box_size, [0.2, 0.4, 0.7, 0.95]);
        // Barre de vie du héros (6 px, pleine hauteur, se vide par le haut).
        let ratio_h = if partie.pv_heros_max > 0 {
            (partie.pv_heros as f32 / partie.pv_heros_max as f32).clamp(0.0, 1.0)
        } else {
            1.0
        };
        m.ui_rect(x, hero_y, 6.0, box_size, [0.15, 0.15, 0.2, 0.9]);
        let fill_h = box_size * ratio_h;
        m.ui_rect(
            x,
            hero_y + (box_size - fill_h),
            6.0,
            fill_h,
            [0.2, 0.8, 0.3, 0.95],
        );
        // Encadré du monstre (ennemi : rouge).
        let monstre_x = x + box_size + gap;
        let monstre_y = if monstre_actif { base_y - 7.0 } else { base_y };
        m.ui_rect(
            monstre_x,
            monstre_y,
            box_size,
            box_size,
            [0.7, 0.2, 0.2, 0.95],
        );
        let ratio_m = if partie.pv_monstre_max > 0 {
            (partie.pv_monstre as f32 / partie.pv_monstre_max as f32).clamp(0.0, 1.0)
        } else {
            1.0
        };
        m.ui_rect(monstre_x, monstre_y, 6.0, box_size, [0.15, 0.15, 0.2, 0.9]);
        let fill_m = box_size * ratio_m;
        m.ui_rect(
            monstre_x,
            monstre_y + (box_size - fill_m),
            6.0,
            fill_m,
            [0.2, 0.8, 0.3, 0.95],
        );
    }

    pub fn dessiner_module_fin_de_tour(
        m: &mut Moteur3D,
        etat: &mut ModuleHud,
        partie: &Partie,
        mouse_pos: (f32, f32),
    ) {
        let (x0, y0) = etat.position;
        let w = etat.taille.0;
        let label = if partie.placement_termine {
            "Fin de tour"
        } else {
            "Prêt"
        };
        let bx = x0 + 12.0;
        let by = y0 + etat.hauteur_barre() + 12.0;
        let bw = (w - 24.0).max(40.0);
        let bh = 32.0;
        let (mx, my) = mouse_pos;
        let survol = mx >= bx && mx <= bx + bw && my >= by && my <= by + bh;
        if survol {
            let texte = if partie.placement_termine {
                "Terminer le tour"
            } else {
                "Se déclarer prêt"
            };
            Self::dessiner_infobulle_survol(m, mx, my, texte);
        }
        let est_son_tour = !partie.combat_termine
            && (if partie.placement_termine {
                partie.etat.est_tour_joueur()
            } else {
                true
            });
        let couleur_fond = if !est_son_tour {
            [0.35, 0.35, 0.35, 0.95]
        } else if survol {
            [0.32, 0.62, 0.38, 0.95]
        } else {
            [0.2, 0.45, 0.25, 0.95]
        };
        m.ui_rect(bx, by, bw, bh, couleur_fond);
        let tw = m.ui_text_largeur(label, 14.0);
        let tx = bx + (bw - tw) / 2.0;
        let ty = by + m.ui_decalage_vertical(14.0, bh);
        m.ui_text(tx, ty, label, 14.0, [1.0, 1.0, 1.0, 1.0]);
        // Petits boutons carrés sous le bouton principal.
        let cell = 20.0f32;
        let gap = 4.0f32;
        let nbtn = 6usize;
        let row_w = nbtn as f32 * cell + (nbtn - 1) as f32 * gap;
        let start_x = bx + (bw - row_w) / 2.0;
        let row_y = by + bh + 8.0;
        let symboles = ["X", "P", "P+", "S", "B", "G"];
        let infobulles = [
            "Abandon",
            "Ping",
            "Ping permanent",
            "Spectateur",
            "Blocage",
            "Accès groupe",
        ];
        let mut bouton_survole: Option<usize> = None;
        for (i, sym) in symboles.iter().enumerate() {
            let cx = start_x + i as f32 * (cell + gap);
            let cy = row_y;
            let survol = mx >= cx && mx <= cx + cell && my >= cy && my <= cy + cell;
            let fond = if survol {
                [0.32, 0.38, 0.58, 0.95]
            } else {
                [0.18, 0.2, 0.3, 0.95]
            };
            m.ui_rect(cx, cy, cell, cell, fond);
            let tws = m.ui_text_largeur(sym, 11.0);
            m.ui_text(
                cx + (cell - tws) / 2.0,
                cy + m.ui_decalage_vertical(11.0, cell),
                sym,
                11.0,
                [1.0, 1.0, 1.0, 1.0],
            );
            if survol {
                bouton_survole = Some(i);
            }
        }
        if let Some(i) = bouton_survole {
            Self::dessiner_infobulle_survol(m, mx, my, infobulles[i]);
        }
        etat.enregistrer_min_contenu(164.0, 84.0);
    }

    pub fn dessiner_module_panneau_generique(m: &mut Moteur3D, etat: &ModuleHud) {
        let (x0, y0) = etat.position;
        let (titre, ligne) = match etat.module {
            Module::Quetes => ("Quêtes en cours", "(aucune quête pour le moment)"),
            Module::Metiers => ("Métiers", "(aucun métier appris)"),
            Module::Succes => ("Succès", "(aucun succès débloqué)"),
            Module::Encyclopedie => ("Encyclopédie", "(contenu à venir)"),
            Module::Contacts => ("Contacts", "(aucun contact)"),
            Module::Guilde => ("Guilde", "(aucune guilde)"),
            Module::Boutique => ("Boutique", "(bientôt disponible)"),
            _ => ("Cosmétiques", "(bientôt disponible)"),
        };
        m.ui_text(
            x0 + 24.0,
            y0 + etat.hauteur_barre() + 12.0,
            titre,
            18.0,
            [1.0, 0.84, 0.0, 1.0],
        );
        m.ui_text(x0 + 24.0, y0 + 70.0, ligne, 14.0, [0.6, 0.6, 0.6, 1.0]);
    }
}
