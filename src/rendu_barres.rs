use super::*;

type BarresSorts<'a> = (
    &'a [Option<String>; 12],
    &'a [Option<String>; 12],
    &'a [Option<String>; 12],
);

type ContexteBarreSorts<'a> = (&'a Heros, &'a Partie, Option<&'a DragSort>, Option<usize>);

impl App {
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
}
