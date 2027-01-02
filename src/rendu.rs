use super::*;

/// Contour et fond d'un badge.
type FormesBadge<'a> = (&'a [(f32, f32)], &'a [(f32, f32)]);

impl App {
    /// Dessine le badge d'une caractéristique (PA, PM, PO, PI).
    /// Couleur d'un champ de saisie de texte selon qu'il est actif ou survolé.
    /// Trois états : couleur de base, couleur au survol, couleur de focus
    /// (champ actif, on peut y écrire). La couleur de focus est stable : elle
    /// n'alterne pas avec le clignotement du curseur, qui est géré à part.
    pub fn couleur_champ(actif: bool, survole: bool) -> [f32; 4] {
        if actif {
            [0.05, 0.05, 0.12, 0.95]
        } else if survole {
            [0.18, 0.18, 0.34, 0.98]
        } else {
            [0.1, 0.1, 0.2, 0.95]
        }
    }

    pub fn dessiner_badge(
        moteur: &mut Moteur3D,
        formes_badge: FormesBadge<'_>,
        couleur: [f32; 4],
        cx: f32,
        cy: f32,
        valeur: u32,
        taille: f32,
    ) {
        let (contour, fond) = formes_badge;
        moteur.ui_polygone(
            contour,
            [couleur[0] * 0.45, couleur[1] * 0.45, couleur[2] * 0.45, 1.0],
        );
        moteur.ui_polygone(fond, couleur);
        let texte = valeur.to_string();
        let ty = cy + moteur.ui_decalage_vertical(taille, 0.0);
        let w = moteur.ui_text_largeur(&texte, taille);
        moteur.ui_text(
            cx - w / 2.0 + 1.0,
            ty + 1.0,
            &texte,
            taille,
            [0.0, 0.0, 0.0, 0.75],
        );
        moteur.ui_text(cx - w / 2.0, ty, &texte, taille, [1.0, 1.0, 1.0, 1.0]);
    }

    /// Module « Vie / PA / PM / PO / PI » : cœur de vie et badges, justifiés en bas.
    pub fn dessiner_module_vie(
        moteur: &mut Moteur3D,
        module: &ModuleHud,
        pv: (i32, i32),
        pa: (u32, u32, u32, u32),
        souris: (f32, f32),
    ) {
        let (pv, pv_max) = pv;
        let (pa, pm, po, pi) = pa;
        let (x0, y0) = module.position;
        let (w, h) = module.taille;
        let cx = x0 + w / 2.0;
        // Échelle selon la taille des badges réglée par le curseur des options.
        let e = module.taille_badges / 100.0;
        let hw = 56.0 * e;
        let hh = 50.0 * e;
        let r = 11.0 * e;
        let ecart = 24.0 * e;
        let bord = 2.5 * e;
        let r_ext = r + bord;
        // Contenu justifié en bas : les badges restent près du bord inférieur.
        let marge_bas = 1.0;
        let cy_b = y0 + h - marge_bas - r_ext;
        let bas_coeur = cy_b - r_ext - 2.0 * e;
        let hy = bas_coeur - (hh + 5.0 * e) / 2.0;
        let liseré = formes::coeur(cx, hy, hw + 5.0 * e, hh + 5.0 * e);
        moteur.ui_polygone(&liseré, [0.42, 0.34, 0.52, 1.0]);
        let c = formes::coeur(cx, hy, hw, hh);
        moteur.ui_polygone(&c, [0.26, 0.07, 0.10, 1.0]);
        let ratio = if pv_max > 0 {
            (pv as f32 / pv_max as f32).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let haut = hy - hh / 2.0;
        let bas = hy + hh / 2.0;
        let niveau = bas - (bas - haut) * ratio;
        let plein = formes::couper_bas(&c, niveau);
        if plein.len() >= 3 {
            moteur.ui_polygone(&plein, [0.80, 0.10, 0.16, 1.0]);
            let reflet = formes::coeur(cx - 8.0 * e, hy - 8.0 * e, hw * 0.42, hh * 0.42);
            let reflet = formes::couper_bas(&reflet, niveau);
            if reflet.len() >= 3 {
                moteur.ui_polygone(&reflet, [0.98, 0.48, 0.50, 0.32]);
            }
        }
        // PV actuel au-dessus, PV max en dessous, séparés par un double trait.
        let actuel = pv.to_string();
        let maximum = pv_max.to_string();
        let taille_pv = 16.0 * e;
        let ty1 = hy - 18.0 * e;
        let w1 = moteur.ui_text_largeur(&actuel, taille_pv);
        moteur.ui_text(
            cx - w1 / 2.0 + 1.0,
            ty1 + 1.0,
            &actuel,
            taille_pv,
            [0.15, 0.02, 0.04, 0.9],
        );
        moteur.ui_text(cx - w1 / 2.0, ty1, &actuel, taille_pv, [1.0, 1.0, 1.0, 1.0]);
        moteur.ui_rect(
            cx - 18.0 * e,
            hy - 3.0 * e,
            36.0 * e,
            2.0 * e,
            [1.0, 1.0, 1.0, 0.85],
        );
        moteur.ui_rect(
            cx - 18.0 * e,
            hy + 1.0 * e,
            36.0 * e,
            2.0 * e,
            [1.0, 1.0, 1.0, 0.85],
        );
        let taille_pv_max = 12.0 * e;
        let ty2 = hy + 4.0 * e;
        let w2 = moteur.ui_text_largeur(&maximum, taille_pv_max);
        moteur.ui_text(
            cx - w2 / 2.0 + 1.0,
            ty2 + 1.0,
            &maximum,
            taille_pv_max,
            [0.15, 0.02, 0.04, 0.9],
        );
        moteur.ui_text(
            cx - w2 / 2.0,
            ty2,
            &maximum,
            taille_pv_max,
            [0.96, 0.92, 0.94, 1.0],
        );
        // Badges en bas : PA, PM, PI (pentagone orange), PO (hexagone violet).
        let premier = x0 + (w - 3.0 * ecart) / 2.0;
        let xs = [
            premier,
            premier + ecart,
            premier + 2.0 * ecart,
            premier + 3.0 * ecart,
        ];
        App::dessiner_badge(
            moteur,
            (
                &formes::triangle(xs[0], cy_b, r + bord),
                &formes::triangle(xs[0], cy_b, r),
            ),
            [0.16, 0.38, 0.86, 1.0],
            xs[0],
            cy_b,
            pa,
            11.0 * e,
        );
        App::dessiner_badge(
            moteur,
            (
                &formes::losange(xs[1], cy_b, r + 2.0 * e, r + 2.5 * e),
                &formes::losange(xs[1], cy_b, r - 1.0 * e, r + 0.5 * e),
            ),
            [0.30, 0.62, 0.16, 1.0],
            xs[1],
            cy_b,
            pm,
            11.0 * e,
        );
        App::dessiner_badge(
            moteur,
            (
                &formes::polygone_regulier(xs[2], cy_b, r + 2.0 * e, 5, 0.0),
                &formes::polygone_regulier(xs[2], cy_b, r - 1.0 * e, 5, 0.0),
            ),
            [0.90, 0.48, 0.08, 1.0],
            xs[2],
            cy_b,
            pi,
            11.0 * e,
        );
        App::dessiner_badge(
            moteur,
            (
                &formes::polygone_regulier(xs[3], cy_b, r + 2.0 * e, 6, 0.0),
                &formes::polygone_regulier(xs[3], cy_b, r - 1.0 * e, 6, 0.0),
            ),
            [0.54, 0.24, 0.82, 1.0],
            xs[3],
            cy_b,
            po,
            11.0 * e,
        );
        // Infobulle au survol de la vie (cœur et PV).
        let vie_x0 = cx - hw / 2.0 - 8.0 * e;
        let vie_x1 = cx + hw / 2.0 + 8.0 * e;
        let vie_y0 = ty1 - 4.0 * e;
        let vie_y1 = ty2 + 16.0 * e;
        if souris.0 >= vie_x0 && souris.0 <= vie_x1 && souris.1 >= vie_y0 && souris.1 <= vie_y1 {
            Self::dessiner_infobulle_survol(
                moteur,
                souris.0,
                souris.1,
                &format!("Points de vie : {} / {}", pv, pv_max),
            );
        }
        // Infobulles au survol des badges.
        let labels = [
            "Points d'action",
            "Points de mouvement",
            "Points d'initiative",
            "Points de portée",
        ];
        let r_badge = r + bord;
        for k in 0..4usize {
            let dx = souris.0 - xs[k];
            let dy = souris.1 - cy_b;
            if dx * dx + dy * dy <= r_badge * r_badge {
                Self::dessiner_infobulle_survol(moteur, souris.0, souris.1, labels[k]);
            }
        }
    }

    /// Dessine une flèche circulaire (arc de PI/2 à -PI, axe Y écran inversé) centrée en (cx, cy).
    pub fn dessiner_fleche_circulaire(
        moteur: &mut Moteur3D,
        cx: f32,
        cy: f32,
        rayon: f32,
        epaisseur: f32,
        couleur: [f32; 4],
    ) {
        let debut = std::f32::consts::FRAC_PI_2;
        let fin = -std::f32::consts::PI;
        let segments = 24usize;
        let r_in = rayon - epaisseur / 2.0;
        let r_out = rayon + epaisseur / 2.0;
        let mut prec: Option<((f32, f32), (f32, f32))> = None;
        for i in 0..=segments {
            let a = debut + (fin - debut) * (i as f32 / segments as f32);
            let (s, c) = a.sin_cos();
            let p_in = (cx + r_in * c, cy + r_in * s);
            let p_out = (cx + r_out * c, cy + r_out * s);
            if let Some((a_in, a_out)) = prec {
                moteur.ui_polygone(&[a_in, a_out, p_out, p_in], couleur);
            }
            prec = Some((p_in, p_out));
        }
        // Pointe de flèche à l'extrémité de l'arc (angle = -PI).
        let (s, c) = fin.sin_cos();
        let pointe = (cx + rayon * c, cy + rayon * s);
        // Sens de parcours de l'arc (angle décroissant) : (sin, -cos).
        let dir = (s, -c);
        let perp = (-dir.1, dir.0);
        let longueur = epaisseur * 2.2;
        let demi_largeur = epaisseur * 1.6;
        let apex = (pointe.0 + dir.0 * longueur, pointe.1 + dir.1 * longueur);
        let base = (pointe.0 - dir.0 * 0.0, pointe.1 - dir.1 * 0.0);
        let b1 = (
            base.0 + perp.0 * demi_largeur,
            base.1 + perp.1 * demi_largeur,
        );
        let b2 = (
            base.0 - perp.0 * demi_largeur,
            base.1 - perp.1 * demi_largeur,
        );
        moteur.ui_polygone(&[apex, b1, b2], couleur);
    }

    pub fn dessiner_module_micro_menu(m: &mut Moteur3D, etat: &ModuleHud, mouse_pos: (f32, f32)) {
        let (mx, my) = mouse_pos;
        let mut survole: Option<usize> = None;

        for (i, bouton) in etat.boutons().iter().enumerate() {
            let (bx, by, bw, bh) = bouton.rect;
            let sur = bouton.contient(mx, my);

            // Fond biseauté (deux bandes + filet lumière haut / ombre bas).
            let haut = if sur {
                [0.29, 0.32, 0.39, 0.99]
            } else {
                [0.19, 0.21, 0.26, 0.97]
            };
            let bas = if sur {
                [0.18, 0.20, 0.25, 0.99]
            } else {
                [0.12, 0.14, 0.18, 0.97]
            };
            let bordure = if sur {
                [0.92, 0.80, 0.46, 0.98]
            } else {
                [0.36, 0.39, 0.46, 0.92]
            };
            let couleur_or = if sur {
                [1.0, 0.93, 0.66, 1.0]
            } else {
                [0.92, 0.80, 0.48, 1.0]
            };
            let couleur_bronze = if sur {
                [0.78, 0.65, 0.38, 1.0]
            } else {
                [0.62, 0.52, 0.34, 1.0]
            };

            m.ui_rect(bx, by, bw, bh * 0.5, haut);
            m.ui_rect(bx, by + bh * 0.5, bw, bh * 0.5, bas);

            // Reflet interne en haut et ombre portée interne en bas.
            m.ui_rect(
                bx + 1.0,
                by + 1.0,
                (bw - 2.0).max(0.0),
                1.0,
                [1.0, 1.0, 1.0, if sur { 0.18 } else { 0.08 }],
            );
            m.ui_rect(
                bx + 1.0,
                by + bh - 2.0,
                (bw - 2.0).max(0.0),
                1.0,
                [0.0, 0.0, 0.0, 0.35],
            );

            // Bordure extérieure + coins dorés discrets au survol.
            m.ui_rect(bx, by, bw, 1.0, bordure);
            m.ui_rect(bx, by + bh - 1.0, bw, 1.0, bordure);
            m.ui_rect(bx, by, 1.0, bh, bordure);
            m.ui_rect(bx + bw - 1.0, by, 1.0, bh, bordure);
            if sur {
                m.ui_rect(bx + 2.0, by + 2.0, 4.0, 1.0, couleur_or);
                m.ui_rect(bx + 2.0, by + 2.0, 1.0, 4.0, couleur_or);
                m.ui_rect(bx + bw - 6.0, by + bh - 3.0, 4.0, 1.0, couleur_or);
                m.ui_rect(bx + bw - 3.0, by + bh - 6.0, 1.0, 4.0, couleur_or);
            }

            // Passe 1 : ombre portée de l'icône.
            Self::dessiner_icone_micro_menu(
                m,
                i,
                bx + 1.0,
                by + 1.2,
                bw,
                bh,
                [0.0, 0.0, 0.0, 0.48],
                [0.0, 0.0, 0.0, 0.48],
                bas,
            );
            // Passe 2 : icône double-ton.
            Self::dessiner_icone_micro_menu(m, i, bx, by, bw, bh, couleur_or, couleur_bronze, bas);

            if bouton.badge > 0 {
                let badge = if bouton.badge > 99 {
                    "99+".to_string()
                } else {
                    bouton.badge.to_string()
                };
                let badge_w = if badge.len() >= 3 { 18.0 } else { 13.0 };
                let x_badge = bx + bw - badge_w + 2.0;
                let y_badge = by - 3.0;
                m.ui_rect(
                    x_badge + 1.0,
                    y_badge + 1.0,
                    badge_w,
                    12.0,
                    [0.0, 0.0, 0.0, 0.45],
                );
                m.ui_rect(x_badge, y_badge, badge_w, 12.0, [0.88, 0.20, 0.20, 0.98]);
                m.ui_rect(x_badge, y_badge, badge_w, 1.0, [1.0, 0.78, 0.78, 0.85]);
                m.ui_text(
                    x_badge + 2.5,
                    y_badge + 2.0,
                    &badge,
                    8.0,
                    [1.0, 1.0, 1.0, 1.0],
                );
            }

            if sur {
                survole = Some(i);
            }
        }

        if let Some(i) = survole
            && let Some((_, module)) = Module::MICRO_BOUTONS.get(i)
        {
            Self::dessiner_infobulle_survol(m, mx, my, module.description_bouton());
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn dessiner_icone_micro_menu(
        m: &mut Moteur3D,
        index: usize,
        bx: f32,
        by: f32,
        bw: f32,
        bh: f32,
        or: [f32; 4],
        bronze: [f32; 4],
        masque: [f32; 4],
    ) {
        let cx = bx + bw * 0.5;
        let cy = by + bh * 0.5;
        let u = (bw.min(bh) * 0.04).max(1.0);
        let cut = [masque[0], masque[1], masque[2], 1.0];

        match index {
            0 => {
                // Fiche : buste + col/épaules + médaillon.
                m.ui_rect(cx - 2.6 * u, cy - 8.0 * u, 5.2 * u, 5.2 * u, or);
                m.ui_polygone(
                    &[
                        (cx - 7.2 * u, cy + 7.2 * u),
                        (cx - 4.8 * u, cy - 0.8 * u),
                        (cx + 4.8 * u, cy - 0.8 * u),
                        (cx + 7.2 * u, cy + 7.2 * u),
                    ],
                    bronze,
                );
                m.ui_polygone(
                    &[
                        (cx - 2.0 * u, cy - 0.8 * u),
                        (cx + 2.0 * u, cy - 0.8 * u),
                        (cx, cy + 3.2 * u),
                    ],
                    or,
                );
            }
            1 => {
                // Sorts : étoile à 4 branches + 2 étincelles latérales.
                let r_ext = 7.6 * u;
                let r_in = 2.2 * u;
                let pts = [
                    (cx, cy - r_ext),
                    (cx + r_in, cy - r_in),
                    (cx + r_ext, cy),
                    (cx + r_in, cy + r_in),
                    (cx, cy + r_ext),
                    (cx - r_in, cy + r_in),
                    (cx - r_ext, cy),
                    (cx - r_in, cy - r_in),
                ];
                for k in 0..8 {
                    let p1 = pts[k];
                    let p2 = pts[(k + 1) % 8];
                    let col = if k < 4 { or } else { bronze };
                    m.ui_polygone(&[(cx, cy), p1, p2], col);
                }
                m.ui_rect(cx + 6.2 * u, cy - 7.2 * u, 1.8 * u, 1.8 * u, or);
                m.ui_rect(cx - 7.8 * u, cy + 5.6 * u, 1.5 * u, 1.5 * u, bronze);
            }
            2 => {
                // Inventaire : sac à dos + rabat + sangles + boucle.
                m.ui_rect(cx - 3.2 * u, cy - 8.4 * u, 6.4 * u, 2.2 * u, bronze);
                m.ui_rect(cx - 6.4 * u, cy - 5.6 * u, 12.8 * u, 12.6 * u, bronze);
                m.ui_rect(cx - 6.4 * u, cy - 5.6 * u, 12.8 * u, 4.4 * u, or);
                m.ui_rect(cx - 6.4 * u, cy - 1.2 * u, 12.8 * u, 1.3 * u, cut);
                m.ui_rect(cx - 4.4 * u, cy - 1.2 * u, 1.5 * u, 8.2 * u, or);
                m.ui_rect(cx + 2.9 * u, cy - 1.2 * u, 1.5 * u, 8.2 * u, or);
                m.ui_rect(cx - 1.6 * u, cy - 2.3 * u, 3.2 * u, 3.4 * u, or);
            }
            3 => {
                // Quêtes : parchemin + rouleaux + point d'exclamation.
                m.ui_rect(cx - 5.2 * u, cy - 5.8 * u, 10.4 * u, 11.6 * u, bronze);
                m.ui_rect(cx - 6.8 * u, cy - 7.6 * u, 13.6 * u, 2.3 * u, or);
                m.ui_rect(cx - 6.8 * u, cy + 5.3 * u, 13.6 * u, 2.3 * u, or);
                m.ui_rect(cx - 1.1 * u, cy - 4.0 * u, 2.2 * u, 5.4 * u, cut);
                m.ui_rect(cx - 1.1 * u, cy + 2.8 * u, 2.2 * u, 2.0 * u, cut);
            }
            4 => {
                // Métiers : deux outils croisés (bandes convexes).
                let mut diag = |x0: f32, y0: f32, x1: f32, y1: f32, w: f32, col: [f32; 4]| {
                    m.ui_polygone(
                        &[(x0 - w, y0), (x0 + w, y0), (x1 + w, y1), (x1 - w, y1)],
                        col,
                    );
                };
                diag(
                    cx - 6.5 * u,
                    cy + 6.8 * u,
                    cx + 5.5 * u,
                    cy - 5.2 * u,
                    1.3 * u,
                    bronze,
                );
                diag(
                    cx + 6.5 * u,
                    cy + 6.8 * u,
                    cx - 5.5 * u,
                    cy - 5.2 * u,
                    1.3 * u,
                    bronze,
                );
                m.ui_polygone(
                    &[
                        (cx + 2.5 * u, cy - 7.6 * u),
                        (cx + 8.0 * u, cy - 4.5 * u),
                        (cx + 5.5 * u, cy - 1.8 * u),
                        (cx + 1.2 * u, cy - 5.2 * u),
                    ],
                    or,
                );
                m.ui_polygone(
                    &[
                        (cx - 7.8 * u, cy - 4.2 * u),
                        (cx - 2.6 * u, cy - 7.2 * u),
                        (cx - 1.6 * u, cy - 4.6 * u),
                        (cx - 6.2 * u, cy - 1.8 * u),
                    ],
                    or,
                );
            }
            5 => {
                // Succès : coupe de trophée + anses + pied + socle.
                m.ui_polygone(
                    &[
                        (cx - 6.8 * u, cy - 7.2 * u),
                        (cx + 6.8 * u, cy - 7.2 * u),
                        (cx + 4.1 * u, cy + 0.8 * u),
                        (cx - 4.1 * u, cy + 0.8 * u),
                    ],
                    or,
                );
                m.ui_rect(cx - 8.2 * u, cy - 5.6 * u, 1.6 * u, 4.2 * u, bronze);
                m.ui_rect(cx + 6.6 * u, cy - 5.6 * u, 1.6 * u, 4.2 * u, bronze);
                m.ui_rect(cx - 1.5 * u, cy + 0.8 * u, 3.0 * u, 4.0 * u, bronze);
                m.ui_rect(cx - 5.6 * u, cy + 4.8 * u, 11.2 * u, 2.4 * u, or);
            }
            6 => {
                // Encyclopédie : livre ouvert + pages + gouttière.
                m.ui_rect(cx - 7.8 * u, cy - 6.0 * u, 7.2 * u, 12.2 * u, or);
                m.ui_rect(cx + 0.6 * u, cy - 6.0 * u, 7.2 * u, 12.2 * u, bronze);
                m.ui_rect(cx - 0.8 * u, cy - 6.6 * u, 1.6 * u, 13.4 * u, cut);
                m.ui_rect(cx - 6.0 * u, cy - 3.2 * u, 4.0 * u, 1.1 * u, cut);
                m.ui_rect(cx - 6.0 * u, cy - 0.4 * u, 3.2 * u, 1.1 * u, cut);
                m.ui_rect(cx + 2.0 * u, cy - 3.2 * u, 4.0 * u, 1.1 * u, cut);
                m.ui_rect(cx + 2.0 * u, cy - 0.4 * u, 3.2 * u, 1.1 * u, cut);
            }
            7 => {
                // Contacts : deux bustes superposés.
                m.ui_rect(cx + 1.8 * u, cy - 6.6 * u, 4.2 * u, 4.2 * u, bronze);
                m.ui_polygone(
                    &[
                        (cx + 0.4 * u, cy + 5.8 * u),
                        (cx + 2.0 * u, cy - 1.0 * u),
                        (cx + 7.4 * u, cy - 1.0 * u),
                        (cx + 8.4 * u, cy + 5.8 * u),
                    ],
                    bronze,
                );
                m.ui_rect(cx - 5.8 * u, cy - 5.6 * u, 4.8 * u, 4.8 * u, or);
                m.ui_polygone(
                    &[
                        (cx - 8.2 * u, cy + 7.2 * u),
                        (cx - 6.2 * u, cy + 0.2 * u),
                        (cx - 0.2 * u, cy + 0.2 * u),
                        (cx + 1.8 * u, cy + 7.2 * u),
                    ],
                    or,
                );
            }
            8 => {
                // Guilde : écu + bordure + croix/chevron.
                m.ui_polygone(
                    &[
                        (cx - 6.6 * u, cy - 7.2 * u),
                        (cx + 6.6 * u, cy - 7.2 * u),
                        (cx + 6.6 * u, cy + 0.6 * u),
                        (cx, cy + 7.8 * u),
                        (cx - 6.6 * u, cy + 0.6 * u),
                    ],
                    bronze,
                );
                m.ui_polygone(
                    &[
                        (cx - 4.6 * u, cy - 5.4 * u),
                        (cx + 4.6 * u, cy - 5.4 * u),
                        (cx + 4.6 * u, cy + 0.2 * u),
                        (cx, cy + 5.5 * u),
                        (cx - 4.6 * u, cy + 0.2 * u),
                    ],
                    or,
                );
                m.ui_rect(cx - 1.1 * u, cy - 4.0 * u, 2.2 * u, 7.6 * u, cut);
                m.ui_rect(cx - 3.4 * u, cy - 1.8 * u, 6.8 * u, 1.9 * u, cut);
            }
            9 => {
                // Boutique : auvent rayé + étal + roues.
                m.ui_polygone(
                    &[
                        (cx - 7.8 * u, cy - 2.4 * u),
                        (cx - 6.0 * u, cy - 7.2 * u),
                        (cx + 6.0 * u, cy - 7.2 * u),
                        (cx + 7.8 * u, cy - 2.4 * u),
                    ],
                    or,
                );
                m.ui_rect(cx - 4.2 * u, cy - 7.2 * u, 2.2 * u, 4.8 * u, cut);
                m.ui_rect(cx + 2.0 * u, cy - 7.2 * u, 2.2 * u, 4.8 * u, cut);
                m.ui_rect(cx - 6.2 * u, cy - 1.2 * u, 12.4 * u, 5.4 * u, bronze);
                m.ui_rect(cx - 5.4 * u, cy + 5.0 * u, 2.8 * u, 2.4 * u, or);
                m.ui_rect(cx + 2.6 * u, cy + 5.0 * u, 2.8 * u, 2.4 * u, or);
            }
            10 => {
                // Cosmétiques : couronne à 3 pointes + socle.
                m.ui_polygone(
                    &[
                        (cx - 7.4 * u, cy + 2.8 * u),
                        (cx - 7.4 * u, cy - 5.6 * u),
                        (cx - 3.6 * u, cy - 1.2 * u),
                        (cx, cy - 7.4 * u),
                        (cx + 3.6 * u, cy - 1.2 * u),
                        (cx + 7.4 * u, cy - 5.6 * u),
                        (cx + 7.4 * u, cy + 2.8 * u),
                    ],
                    or,
                );
                m.ui_rect(cx - 7.4 * u, cy + 2.8 * u, 14.8 * u, 3.6 * u, bronze);
            }
            _ => {}
        }
    }
}
