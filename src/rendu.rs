use super::*;

type DonneesChat<'a> = (
    &'a [MessageChat],
    &'a [bool; 4],
    &'a [u32; 4],
    &'a str,
    bool,
    bool,
);
type DefilementChat<'a> = (
    &'a mut f32,
    &'a mut f32,
    &'a mut f32,
    &'a mut f32,
    &'a mut f32,
    &'a mut f32,
    &'a mut f32,
);
type BarresSorts<'a> = (
    &'a [Option<String>; 12],
    &'a [Option<String>; 12],
    &'a [Option<String>; 12],
);
type ContexteBarreSorts<'a> = (&'a Heros, &'a Partie, Option<&'a DragSort>, Option<usize>);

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

    /// Infobule discrète au survol d'un bouton : petit encadré sombre près du curseur.
    /// Le dessin est différé pour passer au-dessus de tous les modules.
    pub fn dessiner_infobulle_survol(moteur: &mut Moteur3D, mx: f32, my: f32, texte: &str) {
        if texte.is_empty() {
            return;
        }
        let texte = texte.to_string();
        moteur.ui_post_draws.push(Box::new(move |m| {
            let size = 11.0_f32;
            let pad_x = 6.0_f32;
            let pad_y = 4.0_f32;
            let tw = m.ui_text_largeur(&texte, size) + pad_x * 2.0;
            let th = size * 1.2 + pad_y * 2.0;
            let sw = m.size.width as f32;
            let sh = m.size.height as f32;
            let mut tx = mx + 14.0;
            if tx + tw > sw {
                tx = (mx - tw - 8.0).max(0.0);
            }
            if tx < 0.0 {
                tx = 0.0;
            }
            let mut ty = my + 18.0;
            if ty + th > sh {
                ty = (my - th - 8.0).max(0.0);
            }
            if ty < 0.0 {
                ty = 0.0;
            }
            m.ui_mesure_pause();
            m.ui_rect(tx, ty, tw, th, [0.06, 0.06, 0.1, 0.85]);
            m.ui_rect(tx, ty, tw, 1.0, [0.4, 0.6, 1.0, 0.8]);
            m.ui_text(
                tx + pad_x,
                ty + pad_y,
                &texte,
                size,
                [0.85, 0.88, 0.95, 1.0],
            );
            m.ui_mesure_reprendre();
        }));
    }

    /// Diffère l'affichage de l'infobulle d'un sort (au-dessus de tout).
    pub fn dessiner_infobulle_sort(
        moteur: &mut Moteur3D,
        cx: f32,
        cy: f32,
        cell: f32,
        so: &mon_jeu_dragon::sort::InfobulleSort,
    ) {
        let so = so.clone();
        moteur.ui_post_draws.push(Box::new(move |m| {
            Self::dessiner_infobulle_sort_imm(m, cx, cy, cell, &so);
        }));
    }

    /// Diffère l'affichage de l'infobulle d'un objet (au-dessus de tout).
    pub fn dessiner_infobulle_objet(
        moteur: &mut Moteur3D,
        cx: f32,
        cy: f32,
        cell: f32,
        oi: &mon_jeu_dragon::donnees::InfobulleObjet,
    ) {
        let oi = oi.clone();
        moteur.ui_post_draws.push(Box::new(move |m| {
            Self::dessiner_infobulle_objet_imm(m, cx, cy, cell, &oi);
        }));
    }

    pub fn dessiner_panneau_fiche(
        moteur: &mut Moteur3D,
        module: &ModuleHud,
        heros: &Heros,
        modif_carac: &[i32; 6],
        champ: (Option<usize>, &str),
        message_panneau: &str,
        souris: ((f32, f32), bool),
    ) {
        let (champ_carac, texte_champ) = champ;
        let (souris, curseur_visible) = souris;
        let (x0, y0) = module.position;
        let (largeur, hauteur) = module.taille;
        let etat = module;
        let x = x0 + 24.0;
        let mut y = y0 + etat.hauteur_barre() + 12.0;
        let stats = heros.stats();
        moteur.ui_text(
            x,
            y,
            &format!("Nom : {}", heros.nom),
            22.0,
            [1.0, 1.0, 1.0, 1.0],
        );
        y += 32.0;
        moteur.ui_text(
            x,
            y,
            &format!("Classe : {}   |   Niveau {}", heros.classe, heros.niveau),
            16.0,
            [1.0, 1.0, 1.0, 1.0],
        );
        y += 32.0;
        moteur.ui_text(
            x,
            y,
            &format!(
                "Expérience : {} / {}",
                heros.experience,
                Heros::experience_requise(heros.niveau)
            ),
            16.0,
            [1.0, 1.0, 1.0, 1.0],
        );
        y += 32.0;
        // Jauge d'experience.
        let req_xp = Heros::experience_requise(heros.niveau).max(1);
        let ratio_xp = (heros.experience as f32 / req_xp as f32).clamp(0.0, 1.0);
        let bar_w = largeur - 48.0;
        let bar_h = 12.0;
        let xp_bar_y = y;
        moteur.ui_rect(x, y, bar_w, bar_h, [0.15, 0.15, 0.2, 0.95]);
        moteur.ui_rect(
            x,
            y,
            bar_w * ratio_xp,
            bar_h,
            [0.7059, 0.3373, 0.9216, 0.95],
        );
        // Infobulle au survol de la barre d'expérience.
        if souris.0 >= x
            && souris.0 <= x + bar_w
            && souris.1 >= xp_bar_y
            && souris.1 <= xp_bar_y + bar_h
        {
            Self::dessiner_infobulle_survol(
                moteur,
                souris.0,
                souris.1,
                &format!("Expérience : {} / {}", heros.experience, req_xp),
            );
        }
        for i in 1..=20 {
            let pct = i as f32 * 0.05;
            let tx = x + bar_w * pct;
            let tick_h = if i % 2 == 0 { bar_h } else { bar_h * 0.5 };
            moteur.ui_rect(tx - 1.0, y, 2.0, tick_h, [0.9, 0.9, 0.9, 0.9]);
        }
        y += bar_h + 8.0;
        let spent = [
            heros.points_repartis.vitalite as i32,
            heros.points_repartis.force as i32,
            heros.points_repartis.intelligence as i32,
            heros.points_repartis.chance as i32,
            heros.points_repartis.agilite as i32,
            heros.points_repartis.sagesse as i32,
        ];
        moteur.ui_text(
            x,
            y,
            &format!(
                "PV {}   PA {}   PM {}   PO {}",
                stats.pv_max, stats.pa, stats.pm, stats.po
            ),
            16.0,
            [1.0, 1.0, 1.0, 1.0],
        );
        y += 32.0;
        // Une ligne par caracteristique : MIN  -1  quantite  +1  MAX.
        let c = &stats.caracteristiques;
        let noms = [
            "Vitalité",
            "Force",
            "Intelligence",
            "Chance",
            "Agilité",
            "Sagesse",
        ];
        let vals = [
            c.vitalite,
            c.force,
            c.intelligence,
            c.chance,
            c.agilite,
            c.sagesse,
        ];
        let mut info_bouton: Option<&'static str> = None;
        for i in 0..6 {
            let by = y + i as f32 * 40.0;
            let val_affiche = (vals[i] as i32 - spent[i] + modif_carac[i]).max(0) as u32;
            moteur.ui_text(
                x,
                by + 6.0,
                &format!("{} : {}", noms[i], val_affiche),
                16.0,
                [1.0, 1.0, 1.0, 1.0],
            );
            let dans_ligne = souris.1 >= by && souris.1 <= by + 28.0;
            let sur_bouton =
                |bx: f32, bw: f32| dans_ligne && souris.0 >= x + bx && souris.0 <= x + bx + bw;
            let survol_min = sur_bouton(150.0, 50.0);
            let survol_moins = sur_bouton(210.0, 40.0);
            let survol_champ = sur_bouton(260.0, 60.0);
            let survol_plus = sur_bouton(330.0, 40.0);
            let survol_max = sur_bouton(380.0, 50.0);
            // MIN
            let fond_min = if survol_min {
                [0.45, 0.25, 0.25, 0.98]
            } else {
                [0.3, 0.15, 0.15, 0.9]
            };
            moteur.ui_rect(x + 150.0, by, 50.0, 28.0, fond_min);
            moteur.ui_text(x + 160.0, by + 6.0, "MIN", 14.0, [1.0, 1.0, 1.0, 1.0]);
            // -1
            let fond_moins = if survol_moins {
                [0.45, 0.25, 0.25, 0.98]
            } else {
                [0.3, 0.15, 0.15, 0.9]
            };
            moteur.ui_rect(x + 210.0, by, 40.0, 28.0, fond_moins);
            moteur.ui_text(x + 222.0, by + 6.0, "-1", 14.0, [1.0, 1.0, 1.0, 1.0]);
            // Champ quantite.
            let field_color = if champ_carac == Some(i) {
                [0.05, 0.05, 0.12, 0.95]
            } else if survol_champ {
                [0.18, 0.18, 0.34, 0.98]
            } else {
                [0.1, 0.1, 0.2, 0.95]
            };
            if champ_carac == Some(i) {
                moteur.ui_rect(x + 258.0, by - 2.0, 64.0, 32.0, [0.18, 0.18, 0.34, 0.98]);
            }
            moteur.ui_rect(x + 260.0, by, 60.0, 28.0, field_color);
            let texte = if champ_carac == Some(i) {
                texte_champ
            } else {
                ""
            };
            let mut affiche = if texte.is_empty() {
                modif_carac[i].to_string()
            } else {
                texte.to_string()
            };
            if champ_carac == Some(i) && curseur_visible {
                affiche.push('|');
            }
            moteur.ui_text(x + 268.0, by + 6.0, &affiche, 14.0, [1.0, 1.0, 1.0, 1.0]);
            // +1
            let fond_plus = if survol_plus {
                [0.25, 0.45, 0.25, 0.98]
            } else {
                [0.15, 0.3, 0.15, 0.9]
            };
            moteur.ui_rect(x + 330.0, by, 40.0, 28.0, fond_plus);
            moteur.ui_text(x + 342.0, by + 6.0, "+1", 14.0, [1.0, 1.0, 1.0, 1.0]);
            // MAX
            let fond_max = if survol_max {
                [0.25, 0.45, 0.25, 0.98]
            } else {
                [0.15, 0.3, 0.15, 0.9]
            };
            moteur.ui_rect(x + 380.0, by, 50.0, 28.0, fond_max);
            moteur.ui_text(x + 390.0, by + 6.0, "MAX", 14.0, [1.0, 1.0, 1.0, 1.0]);
            if survol_min {
                info_bouton = Some("Mettre la caractéristique au minimum");
            } else if survol_moins {
                info_bouton = Some("Diminuer la caractéristique de 1");
            } else if survol_plus {
                info_bouton = Some("Augmenter la caractéristique de 1");
            } else if survol_max {
                info_bouton = Some("Mettre la caractéristique au maximum");
            }
        }
        if let Some(t) = info_bouton {
            Self::dessiner_infobulle_survol(moteur, souris.0, souris.1, t);
        }
        y += 6.0 * 40.0 + 10.0;
        let spent2 = [
            heros.points_repartis.force as i32,
            heros.points_repartis.agilite as i32,
            heros.points_repartis.intelligence as i32,
            heros.points_repartis.chance as i32,
            heros.points_repartis.vitalite as i32,
            heros.points_repartis.sagesse as i32,
        ];
        let total_dispo2 = heros.points_carac as i32 + spent2.iter().sum::<i32>();
        let restants2 = (total_dispo2 - modif_carac.iter().sum::<i32>()).max(0);
        // Compteur a gauche du bouton Valider.
        moteur.ui_text(
            x,
            y + 9.0,
            &format!("Points à répartir : {} / {}", restants2, total_dispo2),
            13.0,
            [0.83, 0.83, 0.83, 1.0],
        );
        let survol_reinit = souris.0 >= x + 272.0
            && souris.0 <= x + 272.0 + 32.0
            && souris.1 >= y
            && souris.1 <= y + 32.0;
        let survol_valider = souris.0 >= x + 310.0
            && souris.0 <= x + 310.0 + 120.0
            && souris.1 >= y
            && souris.1 <= y + 32.0;
        // Bouton réinitialiser : carré avec une flèche circulaire.
        let fond_reinit = if survol_reinit {
            [0.45, 0.25, 0.25, 0.98]
        } else {
            [0.3, 0.15, 0.15, 0.95]
        };
        moteur.ui_rect(x + 272.0, y, 32.0, 32.0, fond_reinit);
        Self::dessiner_fleche_circulaire(
            moteur,
            x + 288.0,
            y + 16.0,
            9.0,
            2.5,
            [1.0, 1.0, 1.0, 1.0],
        );
        // Bouton Valider.
        let fond_valider = if survol_valider {
            [0.25, 0.45, 0.75, 0.98]
        } else {
            [0.15, 0.3, 0.5, 0.95]
        };
        moteur.ui_rect(x + 310.0, y, 120.0, 32.0, fond_valider);
        let valider_w = moteur.ui_text_largeur("Valider", 16.0);
        moteur.ui_text(
            x + 310.0 + (120.0 - valider_w) / 2.0,
            y + 8.0,
            "Valider",
            16.0,
            [1.0, 1.0, 1.0, 1.0],
        );
        // Infobule discrète au survol des deux boutons.
        if survol_reinit {
            Self::dessiner_infobulle_survol(
                moteur,
                souris.0,
                souris.1,
                "Annuler les modifications en attente",
            );
        } else if survol_valider {
            Self::dessiner_infobulle_survol(
                moteur,
                souris.0,
                souris.1,
                "Appliquer les points répartis",
            );
        }
        if !message_panneau.is_empty() {
            // Le message ancré en bas ne fait pas partie du contenu mesuré.
            moteur.ui_mesure_pause();
            moteur.ui_text(
                x,
                y0 + hauteur - 56.0,
                message_panneau,
                18.0,
                [1.0, 0.65, 0.0, 1.0],
            );
            moteur.ui_mesure_reprendre();
        }
    }

    pub fn dessiner_panneau_sorts(
        moteur: &mut Moteur3D,
        module: &ModuleHud,
        heros: &Heros,
        onglet_actif: usize,
        message_panneau: &str,
        souris: (f32, f32),
    ) {
        let (x0, y0) = module.position;
        let etat = module;
        let hauteur = module.taille.1;
        // Marges uniformes de 24 px à gauche et à droite, comme les autres panneaux.
        let x = x0 + 24.0;
        let y = y0 + etat.hauteur_barre() + 12.0;
        // Onglets.
        let tab_y = y + 4.0;
        let tab_h = 28.0_f32;
        let tab_w = (etat.taille.0 - 48.0 - 4.0) / 2.0;
        let nom_classe = heros.classe.to_uppercase();
        let onglets = [nom_classe.as_str(), "COMMUNS"];
        for (k, label) in onglets.iter().enumerate() {
            let tx = x + k as f32 * (tab_w + 4.0);
            let actif = k == onglet_actif;
            let survole = souris.0 >= tx
                && souris.0 <= tx + tab_w
                && souris.1 >= tab_y
                && souris.1 <= tab_y + tab_h;
            let col = if actif {
                if survole {
                    [0.32, 0.44, 0.68, 0.98]
                } else {
                    [0.25, 0.35, 0.55, 0.95]
                }
            } else if survole {
                [0.24, 0.26, 0.36, 0.95]
            } else {
                [0.15, 0.15, 0.2, 0.9]
            };
            moteur.ui_rect(tx, tab_y, tab_w, tab_h, col);
            let tw = moteur.ui_text_largeur(label, 12.0);
            moteur.ui_text(
                tx + (tab_w - tw) / 2.0,
                tab_y + moteur.ui_decalage_vertical(12.0, tab_h),
                label,
                12.0,
                [1.0, 1.0, 1.0, 1.0],
            );
        }
        // Liste active selon l'onglet.
        let liste: Vec<String> = if onglet_actif == 0 {
            heros
                .sorts
                .iter()
                .filter(|n| !mon_jeu_dragon::donnees::est_sort_commun(n))
                .cloned()
                .collect()
        } else {
            heros
                .sorts
                .iter()
                .filter(|n| mon_jeu_dragon::donnees::est_sort_commun(n))
                .cloned()
                .collect()
        };
        if liste.is_empty() {
            moteur.ui_text(
                x + 16.0,
                y + 40.0,
                "(aucun sort)",
                18.0,
                [0.83, 0.83, 0.83, 1.0],
            );
        } else {
            let icon = 30.0;
            let entry_w = 120.0;
            let entry_h = 34.0;
            let gap = 4.0;
            let cols = 3usize;
            for (i, sort) in liste.iter().enumerate() {
                let col = i % cols;
                let row = i / cols;
                let cx = x + col as f32 * (entry_w + gap);
                let cy = y + 40.0 + row as f32 * (entry_h + gap);
                let survole = souris.0 >= cx
                    && souris.0 <= cx + entry_w
                    && souris.1 >= cy
                    && souris.1 <= cy + entry_h;
                let fond_entree = if survole {
                    [0.18, 0.22, 0.38, 0.75]
                } else {
                    [0.1, 0.1, 0.18, 0.35]
                };
                moteur.ui_rect(cx, cy, entry_w, entry_h, fond_entree);
                moteur.ui_rect(
                    cx,
                    cy,
                    icon,
                    icon,
                    if survole {
                        [0.22, 0.22, 0.38, 0.9]
                    } else {
                        [0.12, 0.12, 0.22, 0.8]
                    },
                );
                moteur.ui_text(
                    cx + icon + 6.0,
                    cy + moteur.ui_decalage_vertical(11.0, icon),
                    sort,
                    11.0,
                    [1.0, 1.0, 1.0, 1.0],
                );
            }
        }
        if !message_panneau.is_empty() {
            moteur.ui_text(
                x,
                y0 + hauteur - 56.0,
                message_panneau,
                18.0,
                [1.0, 0.65, 0.0, 1.0],
            );
        }
    }

    /// Retrouve un sort par son nom : sorts du héros, puis données du jeu.
    pub fn sort_par_nom(
        sorts: &[mon_jeu_dragon::sort::Sort],
        nom: &str,
    ) -> Option<mon_jeu_dragon::sort::Sort> {
        sorts.iter().find(|x| x.nom == nom).cloned().or_else(|| {
            mon_jeu_dragon::donnees::charger_sorts()
                .into_iter()
                .find(|x| x.nom == nom)
        })
    }

    /// Sorts de la classe (onglet classe) présents dans le panneau Sorts.
    pub fn sorts_panneau_classe(&self) -> Vec<String> {
        self.sim
            .heros
            .sorts
            .iter()
            .filter(|n| !mon_jeu_dragon::donnees::est_sort_commun(n))
            .cloned()
            .collect()
    }

    /// Sorts communs (onglet communs).
    pub fn sorts_panneau_communs(&self) -> Vec<String> {
        self.sim
            .heros
            .sorts
            .iter()
            .filter(|n| mon_jeu_dragon::donnees::est_sort_commun(n))
            .cloned()
            .collect()
    }

    /// Liste active selon l'onglet.
    pub fn sorts_panneau_actifs(&self) -> Vec<String> {
        if self.sorts_onglet == 0 {
            self.sorts_panneau_classe()
        } else {
            self.sorts_panneau_communs()
        }
    }

    /// Dessine une infobulle de sort à partir de son contenu abstrait,
    /// à droite de la case (cx,cy) de taille cell.
    /// Largeur fixe ; hauteur adaptée au contenu (retour à la ligne automatique).
    pub fn dessiner_infobulle_sort_imm(
        moteur: &mut Moteur3D,
        cx: f32,
        cy: f32,
        cell: f32,
        so: &mon_jeu_dragon::sort::InfobulleSort,
    ) {
        let tw = 260.0_f32;
        let margin = 6.0_f32;
        let usable = tw - 2.0 * margin;
        let sw = moteur.size.width as f32;
        let sh = moteur.size.height as f32;

        // Découpe un texte en lignes selon la largeur disponible.
        let wrap = |moteur: &mut Moteur3D, text: &str, size: f32, max_w: f32| -> Vec<String> {
            let mut out: Vec<String> = Vec::new();
            for para in text.split('\n') {
                let mut current = String::new();
                for word in para.split_whitespace() {
                    let test = if current.is_empty() {
                        word.to_string()
                    } else {
                        format!("{} {}", current, word)
                    };
                    if moteur.ui_text_largeur(&test, size) <= max_w {
                        current = test;
                    } else {
                        if !current.is_empty() {
                            out.push(current);
                        }
                        current = word.to_string();
                    }
                }
                if !current.is_empty() {
                    out.push(current);
                } else if para.trim().is_empty() {
                    out.push(String::new());
                }
            }
            if out.is_empty() {
                out.push(String::new());
            }
            out
        };

        // Préparation des blocs de texte.
        let nom_lines = wrap(moteur, &so.nom, 13.0, usable);
        let rang_txt = so.rang.clone();
        let cout_txt = so.cout.clone();
        let portee_txt = so.portee.clone();
        let lancable_txt = so.lancer.clone();
        let critique_txt = so.critique.clone();
        let desc_lines = if so.description.is_empty() {
            Vec::new()
        } else {
            wrap(moteur, &so.description, 10.0, usable)
        };
        let effet_lines = wrap(moteur, &so.effets, 10.0, usable);
        let crit_effect_lines = wrap(moteur, &so.effets_critiques, 10.0, usable);

        // Calcul de la hauteur totale.
        let nom_h = nom_lines.len() as f32 * 13.0 * 1.2;
        let rang_h = 10.0 * 1.2;
        let icon_block = 32.0_f32.max(nom_h) + rang_h + 4.0;
        let mut th = margin;
        th += icon_block + 4.0;
        for _ in 0..4 {
            th += 11.0 * 1.2;
        }
        if !desc_lines.is_empty() {
            th += 10.0 * 1.2 + 1.0;
            th += desc_lines.len() as f32 * 10.0 * 1.2;
            th += 2.0;
        }
        th += 10.0 * 1.2 + 1.0;
        th += effet_lines.len() as f32 * 10.0 * 1.2;
        th += 2.0;
        th += 10.0 * 1.2 + 1.0;
        th += crit_effect_lines.len() as f32 * 10.0 * 1.2;
        th += margin;

        // Position initiale à droite de la case, puis contrainte pour rester dans la fenêtre.
        let mut tx = cx + cell + 8.0;
        if tx + tw > sw {
            tx = cx - tw - 8.0;
        }
        if tx < 0.0 {
            tx = 0.0;
        }
        if tx + tw > sw {
            tx = (sw - tw).max(0.0);
        }
        let mut ty = cy;
        if ty < 0.0 {
            ty = 0.0;
        }
        if ty + th > sh {
            ty = (sh - th).max(0.0);
        }

        moteur.ui_rect(tx, ty, tw, th, [0.08, 0.08, 0.14, 0.95]);
        moteur.ui_rect(tx, ty, tw, 2.0, [0.4, 0.6, 1.0, 1.0]);
        let mut ly = ty + margin;
        // Icône + nom + rang.
        moteur.ui_rect(tx + margin, ly, 32.0, 32.0, [0.15, 0.15, 0.25, 1.0]);
        let mut name_y = ly + 2.0;
        for line in &nom_lines {
            moteur.ui_text(tx + 44.0, name_y, line, 13.0, [1.0, 0.84, 0.0, 1.0]);
            name_y += 13.0 * 1.2;
        }
        moteur.ui_text(
            tx + 44.0,
            name_y + 2.0,
            &rang_txt,
            10.0,
            [0.9, 0.9, 0.9, 1.0],
        );
        ly += icon_block + 4.0;
        // Lignes simples.
        moteur.ui_text(tx + margin, ly, &cout_txt, 11.0, [0.9, 0.9, 0.9, 1.0]);
        ly += 11.0 * 1.2;
        moteur.ui_text(tx + margin, ly, &portee_txt, 11.0, [0.9, 0.9, 0.9, 1.0]);
        ly += 11.0 * 1.2;
        moteur.ui_text(tx + margin, ly, &lancable_txt, 11.0, [0.9, 0.9, 0.9, 1.0]);
        ly += 11.0 * 1.2;
        moteur.ui_text(tx + margin, ly, &critique_txt, 11.0, [0.9, 0.9, 0.9, 1.0]);
        ly += 11.0 * 1.2;
        // Description.
        if !desc_lines.is_empty() {
            moteur.ui_text(tx + margin, ly, "DESCRIPTION :", 10.0, [1.0, 0.6, 0.3, 1.0]);
            ly += 10.0 * 1.2 + 1.0;
            for line in &desc_lines {
                moteur.ui_text(tx + margin, ly, line, 10.0, [0.7, 0.85, 1.0, 1.0]);
                ly += 10.0 * 1.2;
            }
            ly += 2.0;
        }
        // Effet.
        moteur.ui_text(tx + margin, ly, "EFFET :", 10.0, [1.0, 0.6, 0.3, 1.0]);
        ly += 10.0 * 1.2 + 1.0;
        for line in &effet_lines {
            moteur.ui_text(tx + margin, ly, line, 10.0, [0.9, 0.9, 0.9, 1.0]);
            ly += 10.0 * 1.2;
        }
        ly += 2.0;
        // Effets critiques.
        moteur.ui_text(
            tx + margin,
            ly,
            "EFFETS CRITIQUES :",
            10.0,
            [1.0, 0.6, 0.3, 1.0],
        );
        ly += 10.0 * 1.2 + 1.0;
        for line in &crit_effect_lines {
            moteur.ui_text(tx + margin, ly, line, 10.0, [0.9, 0.9, 0.9, 1.0]);
            ly += 10.0 * 1.2;
        }
    }

    /// Dessine une infobulle d'objet à partir de son contenu abstrait,
    /// à droite de la case (cx,cy) de taille cell.
    /// Largeur fixe ; hauteur adaptée au contenu (retour à la ligne automatique).
    pub fn dessiner_infobulle_objet_imm(
        moteur: &mut Moteur3D,
        cx: f32,
        cy: f32,
        cell: f32,
        oi: &mon_jeu_dragon::donnees::InfobulleObjet,
    ) {
        let tw = 260.0_f32;
        let margin = 6.0_f32;
        let usable = tw - 2.0 * margin;
        let sw = moteur.size.width as f32;
        let sh = moteur.size.height as f32;
        let wrap = |moteur: &mut Moteur3D, text: &str, size: f32, max_w: f32| -> Vec<String> {
            let mut out: Vec<String> = Vec::new();
            for para in text.split('\n') {
                let mut current = String::new();
                for word in para.split_whitespace() {
                    let test = if current.is_empty() {
                        word.to_string()
                    } else {
                        format!("{} {}", current, word)
                    };
                    if moteur.ui_text_largeur(&test, size) <= max_w {
                        current = test;
                    } else {
                        if !current.is_empty() {
                            out.push(current);
                        }
                        current = word.to_string();
                    }
                }
                if !current.is_empty() {
                    out.push(current);
                } else if para.trim().is_empty() {
                    out.push(String::new());
                }
            }
            if out.is_empty() {
                out.push(String::new());
            }
            out
        };

        let nom_lines = wrap(moteur, &oi.nom, 13.0, usable);
        let empl_lines = wrap(moteur, &oi.emplacement, 11.0, usable);
        let bonus_lines = wrap(moteur, &oi.bonus, 11.0, usable);

        let th = margin
            + nom_lines.len() as f32 * 13.0 * 1.2
            + 4.0
            + empl_lines.len() as f32 * 11.0 * 1.2
            + bonus_lines.len() as f32 * 11.0 * 1.2
            + margin;

        let mut tx = cx + cell + 8.0;
        if tx + tw > sw {
            tx = cx - tw - 8.0;
        }
        if tx < 0.0 {
            tx = 0.0;
        }
        if tx + tw > sw {
            tx = (sw - tw).max(0.0);
        }
        let mut ty = cy;
        if ty < 0.0 {
            ty = 0.0;
        }
        if ty + th > sh {
            ty = (sh - th).max(0.0);
        }

        moteur.ui_rect(tx, ty, tw, th, [0.08, 0.08, 0.14, 0.95]);
        moteur.ui_rect(tx, ty, tw, 2.0, [0.4, 0.6, 1.0, 1.0]);
        let mut ly = ty + margin;
        for line in &nom_lines {
            moteur.ui_text(tx + margin, ly, line, 13.0, [1.0, 0.84, 0.0, 1.0]);
            ly += 13.0 * 1.2;
        }
        ly += 4.0;
        for line in &empl_lines {
            moteur.ui_text(tx + margin, ly, line, 11.0, [0.9, 0.9, 0.9, 1.0]);
            ly += 11.0 * 1.2;
        }
        for line in &bonus_lines {
            moteur.ui_text(tx + margin, ly, line, 11.0, [0.7, 0.85, 1.0, 1.0]);
            ly += 11.0 * 1.2;
        }
    }

    pub fn dessiner_panneau_inventaire(
        moteur: &mut Moteur3D,
        module: &ModuleHud,
        heros: &Heros,
        message_panneau: &str,
        souris: (f32, f32),
    ) {
        let (x0, y0) = module.position;
        let etat = module;
        let hauteur = module.taille.1;

        // Partie gauche : equipement porte.
        let left_x = x0 + 24.0;
        moteur.ui_text(
            left_x,
            y0 + etat.hauteur_barre() + 12.0,
            "Équipement",
            20.0,
            [1.0, 0.84, 0.0, 1.0],
        );
        let slot_size = 45.0;
        for (empl, sx, sy) in App::positions_slots_equipement(x0, y0) {
            let survole = souris.0 >= sx
                && souris.0 <= sx + slot_size
                && souris.1 >= sy
                && souris.1 <= sy + slot_size;
            let fond = if survole {
                [0.2, 0.22, 0.38, 0.9]
            } else {
                [0.12, 0.12, 0.22, 0.8]
            };
            moteur.ui_rect(sx, sy, slot_size, slot_size, fond);
            moteur.ui_text(sx, sy - 14.0, empl.nom(), 10.0, [0.83, 0.83, 0.83, 1.0]);
            if let Some(obj) = heros.equipement.lire(empl) {
                moteur.ui_text(sx + 3.0, sy + 6.0, &obj.nom, 9.0, [1.0, 1.0, 1.0, 1.0]);
            } else {
                moteur.ui_text(sx + 12.0, sy + 16.0, "vide", 10.0, [0.5, 0.5, 0.5, 1.0]);
            }
        }

        // Partie droite : sac en grille.
        let grid_x = x0 + 360.0;
        moteur.ui_text(
            grid_x,
            y0 + etat.hauteur_barre() + 12.0,
            &format!("Sac ({} objet(s))", heros.inventaire.len()),
            20.0,
            [1.0, 0.84, 0.0, 1.0],
        );
        let cell = 45.0;
        let gap = 4.0;
        let cols = 5usize;
        if heros.inventaire.is_empty() {
            moteur.ui_text(
                grid_x + 16.0,
                y0 + 70.0,
                "(vide — gagne des combats pour du butin)",
                16.0,
                [0.83, 0.83, 0.83, 1.0],
            );
        }
        for (i, objet) in heros.inventaire.iter().enumerate() {
            let col = i % cols;
            let row = i / cols;
            let cx = grid_x + col as f32 * (cell + gap);
            let cy = y0 + 70.0 + row as f32 * (cell + gap);
            let survole =
                souris.0 >= cx && souris.0 <= cx + cell && souris.1 >= cy && souris.1 <= cy + cell;
            let fond = if survole {
                [0.2, 0.22, 0.38, 0.9]
            } else {
                [0.12, 0.12, 0.22, 0.8]
            };
            moteur.ui_rect(cx, cy, cell, cell, fond);
            moteur.ui_text(cx + 2.0, cy + 2.0, &objet.nom, 10.0, [1.0, 1.0, 1.0, 1.0]);
            moteur.ui_text(
                cx + 2.0,
                cy + 22.0,
                objet.emplacement.nom(),
                9.0,
                [0.83, 0.83, 0.83, 1.0],
            );
        }

        if !message_panneau.is_empty() {
            moteur.ui_text(
                left_x,
                y0 + hauteur - 30.0,
                message_panneau,
                16.0,
                [1.0, 0.65, 0.0, 1.0],
            );
        }
    }

    pub fn positions_slots_equipement(x0: f32, y0: f32) -> Vec<(Emplacement, f32, f32)> {
        let mut v = Vec::new();
        let gauche = [
            Emplacement::Tete,
            Emplacement::EpauleG,
            Emplacement::Torse,
            Emplacement::PoignetG,
            Emplacement::MainsG,
            Emplacement::ArmeG,
            Emplacement::Jambe,
            Emplacement::PiedG,
            Emplacement::DoigtG,
        ];
        let droite = [
            Emplacement::Cou,
            Emplacement::EpauleD,
            Emplacement::Cape,
            Emplacement::PoignetD,
            Emplacement::MainsD,
            Emplacement::ArmeD,
            Emplacement::Ceinture,
            Emplacement::PiedD,
            Emplacement::DoigtD,
        ];
        // Espacement vertical de 60 px : 45 px pour l'emplacement et 15 px
        // pour son libelle, sans chevaucher l'emplacement precedent.
        for (i, e) in gauche.iter().enumerate() {
            v.push((*e, x0 + 22.5, y0 + 82.0 + i as f32 * 60.0));
        }
        for (i, e) in droite.iter().enumerate() {
            v.push((*e, x0 + 282.5, y0 + 82.0 + i as f32 * 60.0));
        }
        let pierres = [
            Emplacement::Pierre1,
            Emplacement::Pierre2,
            Emplacement::Pierre3,
            Emplacement::Pierre4,
            Emplacement::Pierre5,
            Emplacement::Pierre6,
        ];
        for (i, e) in pierres.iter().enumerate() {
            v.push((*e, x0 + 22.5 + i as f32 * 52.0, y0 + 632.0));
        }
        v
    }

    /// Module Chat : rendu dedie (canaux, messages, saisie).
    pub fn dessiner_module_chat(
        m: &mut Moteur3D,
        etat: &mut ModuleHud,
        donnees: DonneesChat<'_>,
        defilement: DefilementChat<'_>,
        souris: (f32, f32),
        curseur_visible: bool,
    ) {
        let (
            chat_messages,
            chat_canaux_actifs,
            chat_notif,
            chat_texte_saisi,
            chat_saisie_active,
            chat_auto_scroll,
        ) = donnees;
        let (
            chat_scroll,
            chat_msg_top,
            chat_msg_h,
            chat_max_scroll,
            chat_track_x,
            chat_track_y,
            chat_track_h,
        ) = defilement;
        let (x0, y0) = etat.position;
        let w = etat.taille.0;
        let h = etat.taille.1;
        // Boutons cochables des canaux (en haut du module).
        let nb_canaux = CANAUX_CHAT.len();
        let btn_gap = 4.0f32;
        let btn_h = 20.0f32;
        let btn_w = (w - 12.0 - btn_gap * (nb_canaux as f32 - 1.0)) / nb_canaux as f32;
        let by = y0 + etat.hauteur_barre() + 6.0;
        // Zone des messages.
        let msg_top = by + btn_h + 6.0;
        let msg_h = h - (msg_top - y0) - 36.0;
        m.ui_rect(
            x0 + 6.0,
            msg_top,
            w - 12.0,
            msg_h.max(20.0),
            [0.08, 0.08, 0.14, 0.9],
        );
        // Filtre les messages des canaux actifs, dans l'ordre chronologique.
        let mut visibles: Vec<&MessageChat> = chat_messages
            .iter()
            .filter(|msg| {
                CANAUX_CHAT
                    .iter()
                    .enumerate()
                    .any(|(i, c)| *c == msg.canal && chat_canaux_actifs[i])
            })
            .collect();
        visibles.sort_by_key(|m| m.seq);
        // Tri par seq (ordre chronologique) déjà garanti par l'insertion.
        let line_h = 14.0f32;
        let text_size = 11.0f32;
        // Largeur utile : marge gauche + place pour la barre de défilement.
        let max_w = (w - 24.0).max(10.0);
        // Calcule les lignes visuelles de chaque message, en
        // tenant compte des sauts de ligne explicites et en
        // adaptant le texte à la largeur de la fenêtre.
        let mut msgs_lines: Vec<([f32; 4], Vec<String>)> = Vec::new();
        for msg in &visibles {
            let col = msg.canal.couleur();
            let aff = if msg.expediteur.is_empty() {
                msg.texte.clone()
            } else {
                format!("{} : {}", msg.expediteur, msg.texte)
            };
            let mut lines: Vec<String> = Vec::new();
            for para in aff.split('\n') {
                if para.is_empty() {
                    lines.push(String::new());
                    continue;
                }
                let mut current = String::new();
                for word in para.split_whitespace() {
                    let candidate = if current.is_empty() {
                        word.to_string()
                    } else {
                        format!("{} {}", current, word)
                    };
                    if m.ui_text_largeur(&candidate, text_size) <= max_w {
                        current = candidate;
                    } else {
                        if !current.is_empty() {
                            lines.push(current.clone());
                        }
                        if m.ui_text_largeur(word, text_size) > max_w {
                            let mut chunk = String::new();
                            for ch in word.chars() {
                                let cand = format!("{}{}", chunk, ch);
                                if !chunk.is_empty() && m.ui_text_largeur(&cand, text_size) > max_w
                                {
                                    lines.push(chunk.clone());
                                    chunk.clear();
                                    chunk.push(ch);
                                } else {
                                    chunk = cand;
                                }
                            }
                            current = chunk;
                        } else {
                            current = word.to_string();
                        }
                    }
                }
                if !current.is_empty() {
                    lines.push(current);
                }
            }
            if lines.is_empty() {
                lines.push(String::new());
            }
            msgs_lines.push((col, lines));
        }
        // Aplatit toutes les lignes visuelles (couleur par message).
        let mut all_lines: Vec<([f32; 4], String)> = Vec::new();
        for (col, lines) in &msgs_lines {
            for line in lines {
                all_lines.push((*col, line.clone()));
            }
        }
        let total_h = all_lines.len() as f32 * line_h;
        let visible_h = msg_h.max(20.0);
        // Auto-défilement vers le bas si activé.
        if chat_auto_scroll {
            *chat_scroll = (total_h - visible_h).max(0.0);
        }
        let max_scroll = (total_h - visible_h).max(0.0);
        // Ancrage en bas : si le contenu est plus court que la zone,
        // les lignes commencent par le bas et montent.
        let bottom_anchor = (visible_h - total_h).max(0.0);
        if *chat_scroll < 0.0 {
            *chat_scroll = 0.0;
        }
        if *chat_scroll > max_scroll {
            *chat_scroll = max_scroll;
        }
        // Métriques pour la molette et la barre.
        *chat_msg_top = msg_top;
        *chat_msg_h = visible_h;
        *chat_max_scroll = max_scroll;
        let track_x = x0 + w - 14.0;
        let track_y = msg_top;
        let track_h = visible_h;
        *chat_track_x = track_x;
        *chat_track_y = track_y;
        *chat_track_h = track_h;
        // Dessin des lignes visibles selon le défilement.
        // Le texte est découpé (scissor) à la zone grise des messages :
        // il ne déborde jamais et disparaît progressivement en défilant.
        let top = *chat_scroll;
        let bottom = top + visible_h;
        let mut i = (top / line_h).floor() as usize;
        let mut ly = msg_top + bottom_anchor + (i as f32 * line_h - top);
        m.ui_clip(x0 + 6.0, msg_top, w - 12.0, visible_h);
        while i < all_lines.len() && (i as f32 * line_h) < bottom {
            let (col, line) = &all_lines[i];
            if ly + line_h > msg_top && ly < msg_top + visible_h {
                m.ui_text(x0 + 8.0, ly, line, text_size, *col);
            }
            ly += line_h;
            i += 1;
        }
        m.ui_clip_retirer();
        // Barre de défilement si le contenu dépasse.
        if total_h > visible_h {
            m.ui_rect(track_x, track_y, 6.0, track_h, [0.15, 0.15, 0.22, 0.9]);
            let ratio = visible_h / total_h;
            let bar_h = (visible_h * ratio).max(20.0);
            let bar_y = track_y
                + if max_scroll > 0.0 {
                    (*chat_scroll / max_scroll) * (track_h - bar_h)
                } else {
                    0.0
                };
            m.ui_rect(track_x, bar_y, 6.0, bar_h, [0.45, 0.45, 0.6, 0.95]);
        }
        // Boutons cochables des canaux (dessinés après le texte
        // pour que l'interface recouvre progressivement le texte).
        {
            let mut bx = x0 + 6.0;
            for (i, canal) in CANAUX_CHAT.iter().enumerate() {
                let actif = chat_canaux_actifs[i];
                let (mx, my) = souris;
                let survole = mx >= bx && mx <= bx + btn_w && my >= by && my <= by + btn_h;
                let bg = match (actif, survole) {
                    (true, true) => [0.28, 0.5, 0.8, 0.98],
                    (true, false) => [0.2, 0.4, 0.7, 0.95],
                    (false, true) => [0.26, 0.26, 0.34, 0.95],
                    (false, false) => [0.18, 0.18, 0.24, 0.9],
                };
                m.ui_rect(bx, by, btn_w, btn_h, bg);
                let tc = if actif {
                    [1.0, 1.0, 1.0, 1.0]
                } else {
                    [0.55, 0.55, 0.6, 1.0]
                };
                m.ui_text(bx + 4.0, by + 4.0, canal.nom(), 10.0, tc);
                let notif = chat_notif[i];
                if !actif && notif > 0 {
                    let badge = format!("{}", notif);
                    m.ui_rect(
                        bx + btn_w - 16.0,
                        by + 2.0,
                        14.0,
                        14.0,
                        [0.9, 0.2, 0.2, 0.95],
                    );
                    m.ui_text(
                        bx + btn_w - 14.0,
                        by + 4.0,
                        &badge,
                        9.0,
                        [1.0, 1.0, 1.0, 1.0],
                    );
                }
                bx += btn_w + btn_gap;
            }
            // Infobulle au survol d'un bouton de canal.
            let (mx, my) = souris;
            let mut bx2 = x0 + 6.0;
            for canal in CANAUX_CHAT.iter() {
                if mx >= bx2 && mx <= bx2 + btn_w && my >= by && my <= by + btn_h {
                    Self::dessiner_infobulle_survol(m, mx, my, &format!("Canal {}", canal.nom()));
                }
                bx2 += btn_w + btn_gap;
            }
        }
        if visibles.is_empty() {
            m.ui_text(
                x0 + 6.0,
                msg_top + 6.0,
                "(aucun message)",
                12.0,
                [0.6, 0.6, 0.6, 1.0],
            );
        }
        let (mx, my) = souris;
        let survol_saisie =
            mx >= x0 + 6.0 && mx <= x0 + w - 6.0 && my >= y0 + h - 30.0 && my <= y0 + h - 6.0;
        let fond_saisie = if chat_saisie_active {
            [0.05, 0.05, 0.12, 0.95]
        } else if survol_saisie {
            [0.18, 0.18, 0.34, 0.98]
        } else {
            [0.12, 0.12, 0.22, 0.9]
        };
        if chat_saisie_active {
            m.ui_rect(
                x0 + 4.0,
                y0 + h - 32.0,
                w - 8.0,
                28.0,
                [0.18, 0.18, 0.34, 0.98],
            );
        }
        m.ui_rect(x0 + 6.0, y0 + h - 30.0, w - 12.0, 24.0, fond_saisie);
        if chat_saisie_active {
            let aff = if curseur_visible {
                if chat_texte_saisi.is_empty() {
                    "|".to_string()
                } else {
                    format!("{}|", chat_texte_saisi)
                }
            } else {
                chat_texte_saisi.to_string()
            };
            m.ui_text(x0 + 10.0, y0 + h - 26.0, &aff, 11.0, [1.0, 1.0, 1.0, 1.0]);
        } else if chat_texte_saisi.is_empty() {
            m.ui_text(
                x0 + 10.0,
                y0 + h - 26.0,
                "Cliquez pour saisir...",
                11.0,
                [0.5, 0.5, 0.5, 1.0],
            );
        } else {
            m.ui_text(
                x0 + 10.0,
                y0 + h - 26.0,
                chat_texte_saisi,
                11.0,
                [0.9, 0.9, 0.9, 1.0],
            );
        }
        etat.enregistrer_min_contenu(220.0, 110.0);
    }

    /// Module Barre de sorts/objets : rendu dedie.
    pub fn dessiner_module_barre_sorts(
        m: &mut Moteur3D,
        etat: &ModuleHud,
        barres: BarresSorts<'_>,
        contexte: ContexteBarreSorts<'_>,
        souris: (f32, f32),
        base_ligne: usize,
    ) {
        let (barre_sorts, barre_sorts2, barre_sorts3) = barres;
        let (heros, partie, drag_sort, sort_survole) = contexte;
        let (x0, y0) = etat.position;
        let cell = 30.0;
        let gap = 4.0;
        let (mx, my) = souris;
        for row in 0..3usize {
            for i in 0..12usize {
                let arr = match row {
                    0 => &barre_sorts,
                    1 => &barre_sorts2,
                    _ => &barre_sorts3,
                };
                let cx = x0 + 8.0 + i as f32 * (cell + gap);
                let cy = y0 + etat.hauteur_barre() + 6.0 + row as f32 * (cell + gap);
                let nom = arr[i].clone();
                let _idx_cell = row * 12 + i;
                let survole = mx >= cx
                    && mx <= cx + cell
                    && my >= cy
                    && my <= cy + cell
                    && drag_sort.is_none();
                let bg = if let Some(s) = &nom {
                    let lancable = partie
                        .sorts
                        .iter()
                        .find(|x| x.nom == *s)
                        .map(|so| partie.sort_lancable(so))
                        .unwrap_or(false);
                    if survole {
                        if lancable {
                            [0.30, 0.30, 0.55, 0.95]
                        } else {
                            [0.18, 0.18, 0.30, 0.95]
                        }
                    } else if lancable {
                        [0.12, 0.12, 0.22, 0.9]
                    } else {
                        [0.06, 0.06, 0.10, 0.9]
                    }
                } else if survole {
                    [0.12, 0.12, 0.22, 0.95]
                } else {
                    [0.04, 0.04, 0.08, 0.9]
                };
                m.ui_rect(cx, cy, cell, cell, bg);
                let label = format!("{}.{}", base_ligne + row + 1, i + 1);
                m.ui_text(cx + 2.0, cy + 2.0, &label, 9.0, [1.0, 0.84, 0.0, 1.0]);
            }
        }
        if heros.sorts.is_empty() {
            m.ui_text(
                x0 + 6.0,
                y0 + etat.hauteur_barre() + 42.0,
                "(aucun sort)",
                12.0,
                [0.6, 0.6, 0.6, 1.0],
            );
        }
        // L'infobulle ne fait pas partie du contenu du module.
        m.ui_mesure_pause();
        if let Some(idx) = sort_survole.filter(|_| drag_sort.is_none()) {
            let global_row = idx / 12;
            if global_row >= base_ligne && global_row < base_ligne + 3 {
                let row = global_row - base_ligne;
                let i = idx % 12;
                let arr = match row {
                    0 => &barre_sorts,
                    1 => &barre_sorts2,
                    _ => &barre_sorts3,
                };
                if let Some(nom) = &arr[i]
                    && let Some(so) = Self::sort_par_nom(&partie.sorts, nom)
                {
                    let cx = x0 + 8.0 + i as f32 * (cell + gap);
                    let cy = y0 + etat.hauteur_barre() + 6.0 + row as f32 * (cell + gap);
                    Self::dessiner_infobulle_sort(m, cx, cy, cell, &heros.infobulle_sort(&so));
                }
            }
        }
        m.ui_mesure_reprendre();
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
