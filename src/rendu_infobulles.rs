use super::*;

impl App {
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

        // Préparation des blocs de texte.
        let nom_lines = decouper_lignes(moteur, &so.nom, 13.0, usable);
        let rang_txt = so.rang.clone();
        let cout_txt = so.cout.clone();
        let portee_txt = so.portee.clone();
        let lancable_txt = so.lancer.clone();
        let critique_txt = so.critique.clone();
        let desc_lines = if so.description.is_empty() {
            Vec::new()
        } else {
            decouper_lignes(moteur, &so.description, 10.0, usable)
        };
        let effet_lines = decouper_lignes(moteur, &so.effets, 10.0, usable);
        let crit_effect_lines = decouper_lignes(moteur, &so.effets_critiques, 10.0, usable);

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
        let (tx, ty) = position_infobulle(cx, cy, cell, tw, th, sw, sh);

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
        let nom_lines = decouper_lignes(moteur, &oi.nom, 13.0, usable);
        let empl_lines = decouper_lignes(moteur, &oi.emplacement, 11.0, usable);
        let bonus_lines = decouper_lignes(moteur, &oi.bonus, 11.0, usable);

        let th = margin
            + nom_lines.len() as f32 * 13.0 * 1.2
            + 4.0
            + empl_lines.len() as f32 * 11.0 * 1.2
            + bonus_lines.len() as f32 * 11.0 * 1.2
            + margin;

        let (tx, ty) = position_infobulle(cx, cy, cell, tw, th, sw, sh);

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
}

/// Découpe un texte en lignes selon la largeur disponible.
fn decouper_lignes(moteur: &mut Moteur3D, text: &str, size: f32, max_w: f32) -> Vec<String> {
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
}

/// Positionne une infobulle de largeur `tw` et hauteur `th` à droite de la
/// case (cx, cy) de taille `cell`, puis la contraint pour rester dans la
/// fenêtre de taille (sw, sh). Bascule à gauche de la case si elle déborde.
fn position_infobulle(
    cx: f32,
    cy: f32,
    cell: f32,
    tw: f32,
    th: f32,
    sw: f32,
    sh: f32,
) -> (f32, f32) {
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
    (tx, ty)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn position_infobulle_a_droite_de_la_case() {
        assert_eq!(
            position_infobulle(100.0, 100.0, 30.0, 260.0, 80.0, 800.0, 600.0),
            (138.0, 100.0)
        );
    }

    #[test]
    fn position_infobulle_bascule_a_gauche_et_reste_dans_la_fenetre() {
        // Trop à droite : bascule à gauche de la case.
        assert_eq!(
            position_infobulle(600.0, 50.0, 30.0, 260.0, 80.0, 800.0, 600.0),
            (332.0, 50.0)
        );
        // Fenêtre plus étroite que l'infobulle : collée au bord gauche.
        assert_eq!(
            position_infobulle(10.0, 50.0, 30.0, 260.0, 80.0, 200.0, 600.0),
            (0.0, 50.0)
        );
    }

    #[test]
    fn position_infobulle_contrainte_verticalement() {
        // Au-dessus du bord : collée en haut.
        assert_eq!(
            position_infobulle(100.0, -20.0, 30.0, 260.0, 80.0, 800.0, 600.0),
            (138.0, 0.0)
        );
        // En bas : remontée pour tenir dans la fenêtre.
        assert_eq!(
            position_infobulle(100.0, 560.0, 30.0, 260.0, 80.0, 800.0, 600.0),
            (138.0, 520.0)
        );
    }
}
