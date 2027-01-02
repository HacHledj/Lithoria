use super::*;

impl App {
    /// Hauteur de la fenêtre Options, réduite sur les petits écrans.
    pub(crate) fn hauteur_options(sh: f32) -> f32 {
        (sh - 20.0).clamp(300.0, 760.0)
    }

    /// Indique si la touche pressée correspond au raccourci « Fin de tour ».
    pub fn est_raccourci_fin_de_tour(&self, code: KeyCode, text: Option<&str>) -> bool {
        let t = text
            .and_then(|t| t.chars().next().map(|c| c.to_string().to_uppercase()))
            .or_else(|| match code {
                KeyCode::F1 => Some("F1".to_string()),
                KeyCode::F2 => Some("F2".to_string()),
                KeyCode::F3 => Some("F3".to_string()),
                KeyCode::F4 => Some("F4".to_string()),
                KeyCode::F5 => Some("F5".to_string()),
                KeyCode::F6 => Some("F6".to_string()),
                KeyCode::F7 => Some("F7".to_string()),
                KeyCode::F8 => Some("F8".to_string()),
                KeyCode::F9 => Some("F9".to_string()),
                KeyCode::F10 => Some("F10".to_string()),
                KeyCode::F11 => Some("F11".to_string()),
                KeyCode::F12 => Some("F12".to_string()),
                KeyCode::Space => Some("SPACE".to_string()),
                _ => None,
            });
        let canon_touche = match t.as_deref() {
            Some("ESPACE") | Some("SPACE") | Some("SPACEBAR") | Some(" ") => "SPACE".to_string(),
            Some(s) => s.to_string(),
            None => String::new(),
        };
        let cfg = self.options_raccourci_fin_de_tour.trim();
        if cfg.is_empty() {
            return code == KeyCode::Space;
        }
        let canon_cfg = match cfg.to_uppercase().as_str() {
            "ESPACE" | "SPACE" | "SPACEBAR" | " " => "SPACE".to_string(),
            s => s.to_string(),
        };
        !canon_cfg.is_empty() && canon_touche == canon_cfg
    }

    /// Indique si la touche pressée correspond à un raccourci configurable donné.
    pub fn est_raccourci_cfg(&self, code: KeyCode, text: Option<&str>, cfg: &str) -> bool {
        let t = text
            .and_then(|t| t.chars().next().map(|c| c.to_string().to_uppercase()))
            .or_else(|| match code {
                KeyCode::F1 => Some("F1".to_string()),
                KeyCode::F2 => Some("F2".to_string()),
                KeyCode::F3 => Some("F3".to_string()),
                KeyCode::F4 => Some("F4".to_string()),
                KeyCode::F5 => Some("F5".to_string()),
                KeyCode::F6 => Some("F6".to_string()),
                KeyCode::F7 => Some("F7".to_string()),
                KeyCode::F8 => Some("F8".to_string()),
                KeyCode::F9 => Some("F9".to_string()),
                KeyCode::F10 => Some("F10".to_string()),
                KeyCode::F11 => Some("F11".to_string()),
                KeyCode::F12 => Some("F12".to_string()),
                KeyCode::Space => Some("SPACE".to_string()),
                _ => None,
            });
        let canon_touche = match t.as_deref() {
            Some("ESPACE") | Some("SPACE") | Some("SPACEBAR") | Some(" ") => "SPACE".to_string(),
            Some(s) => s.to_string(),
            None => return false,
        };
        let cfg = cfg.trim();
        if cfg.is_empty() {
            return false;
        }
        let canon_cfg = match cfg.to_uppercase().as_str() {
            "ESPACE" | "SPACE" | "SPACEBAR" | " " => "SPACE".to_string(),
            s => s.to_string(),
        };
        !canon_cfg.is_empty() && canon_touche == canon_cfg
    }

    /// Sauvegarde les raccourcis de la barre rapide.
    pub fn sauvegarder_raccourcis(&self) {
        let vals = collecter_raccourcis(
            &self.options_raccourcis,
            &self.options_raccourcis2,
            &self.options_raccourcis3,
            &self.options_raccourcis4,
            &self.options_raccourcis5,
            &self.options_raccourcis6,
            &self.options_raccourci_corps_a_corps,
            &self.options_raccourci_fin_de_tour,
            &self.options_raccourci_fiche_carac,
            &self.options_raccourci_ouvrir_inventaire,
            &self.options_raccourci_zoom_avant,
            &self.options_raccourci_zoom_arriere,
        );
        if let Ok(contenu) = serde_json::to_string_pretty(&vals) {
            let _ = mon_jeu_dragon::chemins::ecrire_texte("raccourcis.json", &contenu);
        }
    }

    /// Valeur par défaut d'un raccourci selon son index.
    pub fn raccourci_par_defaut(&self, i: usize) -> String {
        match i {
            12 => "²".to_string(),
            13 => "Espace".to_string(),
            14 => "C".to_string(),
            15 => "I".to_string(),
            40 => "+".to_string(),
            41 => "-".to_string(),
            x if x < 12 => {
                let n = x + 1;
                if n <= 9 {
                    n.to_string()
                } else if n == 10 {
                    "0".to_string()
                } else if n == 11 {
                    ")".to_string()
                } else {
                    "=".to_string()
                }
            }
            x if (16..28).contains(&x) => {
                let defaut_ligne2 = ["A", "Z", "E", "R", "T", "Y", "U", "I", "O", "P", "^", "$"];
                defaut_ligne2[x - 16].to_string()
            }
            x if (28..40).contains(&x) => {
                let defaut_ligne3 = ["Q", "S", "D", "F", "G", "H", "J", "K", "L", "M", "Ù", "*"];
                defaut_ligne3[x - 28].to_string()
            }
            _ => String::new(),
        }
    }

    /// Valide le champ de raccourci actif (sauvegarde puis désactive).
    pub fn valider_raccourci_actif(&mut self) {
        if let Some(i) = self.options_raccourci_actif {
            let val = self.options_texte_raccourci.trim().to_string();
            if i < 12 {
                self.options_raccourcis[i] = val;
            } else if (16..28).contains(&i) {
                self.options_raccourcis2[i - 16] = val;
            } else if (28..40).contains(&i) {
                self.options_raccourcis3[i - 28] = val;
            } else if (48..60).contains(&i) {
                self.options_raccourcis4[i - 48] = val;
            } else if (60..72).contains(&i) {
                self.options_raccourcis5[i - 60] = val;
            } else if (72..84).contains(&i) {
                self.options_raccourcis6[i - 72] = val;
            } else if i == 12 {
                self.options_raccourci_corps_a_corps = val;
            } else if i == 13 {
                self.options_raccourci_fin_de_tour = val;
            } else if i == 14 {
                self.options_raccourci_fiche_carac = val;
            } else if i == 15 {
                self.options_raccourci_ouvrir_inventaire = val;
            } else if i == 40 {
                self.options_raccourci_zoom_avant = val;
            } else if i == 41 {
                self.options_raccourci_zoom_arriere = val;
            }
            self.sauvegarder_raccourcis();
        }
        self.options_raccourci_actif = None;
        self.options_texte_raccourci.clear();
        self.options_raccourci_nouveau = false;
    }

    /// Lit l'emplacement `i` de la ligne `row` (0 à 5) de la barre de sorts.
    /// Retourne `None` si la ligne ou l'index est hors bornes.
    pub fn barre_slot(&self, row: usize, i: usize) -> Option<String> {
        lire_slot_barres(
            &self.barre_sorts,
            &self.barre_sorts2,
            &self.barre_sorts3,
            &self.barre_sorts4,
            &self.barre_sorts5,
            &self.barre_sorts6,
            row,
            i,
        )
    }

    /// Accès mutable à l'emplacement `i` de la ligne `row`.
    /// Retourne `None` si la ligne ou l'index est hors bornes.
    pub fn barre_slot_mut(&mut self, row: usize, i: usize) -> Option<&mut Option<String>> {
        ecrire_slot_barres(
            &mut self.barre_sorts,
            &mut self.barre_sorts2,
            &mut self.barre_sorts3,
            &mut self.barre_sorts4,
            &mut self.barre_sorts5,
            &mut self.barre_sorts6,
            row,
            i,
        )
    }

    /// Déplace ou échange un sort entre deux emplacements de la barre de sorts.
    /// Si l'emplacement cible est vide, le sort quitte son emplacement source
    /// (il est déplacé, jamais dupliqué). Les emplacements hors bornes sont
    /// ignorés sans panic.
    pub fn echanger_slots_barre(
        &mut self,
        src_row: usize,
        src_idx: usize,
        dst_row: usize,
        dst_idx: usize,
    ) {
        if src_row == dst_row && src_idx == dst_idx {
            return;
        }
        if !barre_index_valide(src_row, src_idx) || !barre_index_valide(dst_row, dst_idx) {
            return;
        }
        let src = self.barre_slot(src_row, src_idx);
        let dst = self.barre_slot(dst_row, dst_idx);
        if let Some(slot) = self.barre_slot_mut(dst_row, dst_idx) {
            *slot = src;
        }
        if let Some(slot) = self.barre_slot_mut(src_row, src_idx) {
            *slot = dst;
        }
    }

    /// Sauvegarde les emplacements de la barre de sorts.
    pub fn sauvegarder_barre_sorts(&self) {
        let vals = collecter_barre_sorts(
            &self.barre_sorts,
            &self.barre_sorts2,
            &self.barre_sorts3,
            &self.barre_sorts4,
            &self.barre_sorts5,
            &self.barre_sorts6,
        );
        if let Ok(contenu) = serde_json::to_string_pretty(&vals) {
            let _ = mon_jeu_dragon::chemins::ecrire_texte("barre_sorts.json", &contenu);
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub fn collecter_raccourcis(
    options_raccourcis: &[String; 12],
    options_raccourcis2: &[String; 12],
    options_raccourcis3: &[String; 12],
    options_raccourcis4: &[String; 12],
    options_raccourcis5: &[String; 12],
    options_raccourcis6: &[String; 12],
    corps_a_corps: &str,
    fin_de_tour: &str,
    fiche_carac: &str,
    ouvrir_inventaire: &str,
    zoom_avant: &str,
    zoom_arriere: &str,
) -> Vec<String> {
    let mut vals: Vec<String> = Vec::with_capacity(78);
    vals.extend_from_slice(options_raccourcis);
    vals.extend_from_slice(options_raccourcis2);
    vals.extend_from_slice(options_raccourcis3);
    vals.extend_from_slice(options_raccourcis4);
    vals.extend_from_slice(options_raccourcis5);
    vals.extend_from_slice(options_raccourcis6);
    vals.push(corps_a_corps.to_string());
    vals.push(fin_de_tour.to_string());
    vals.push(fiche_carac.to_string());
    vals.push(ouvrir_inventaire.to_string());
    vals.push(zoom_avant.to_string());
    vals.push(zoom_arriere.to_string());
    vals
}

#[allow(clippy::too_many_arguments)]
pub fn appliquer_raccourcis(
    vals: &[String],
    options_raccourcis: &mut [String; 12],
    options_raccourcis2: &mut [String; 12],
    options_raccourcis3: &mut [String; 12],
    options_raccourcis4: &mut [String; 12],
    options_raccourcis5: &mut [String; 12],
    options_raccourcis6: &mut [String; 12],
    corps_a_corps: &mut String,
    fin_de_tour: &mut String,
    fiche_carac: &mut String,
    ouvrir_inventaire: &mut String,
    zoom_avant: &mut String,
    zoom_arriere: &mut String,
) {
    if vals.len() >= 72 + 6 {
        options_raccourcis.clone_from_slice(&vals[0..12]);
        options_raccourcis2.clone_from_slice(&vals[12..24]);
        options_raccourcis3.clone_from_slice(&vals[24..36]);
        options_raccourcis4.clone_from_slice(&vals[36..48]);
        options_raccourcis5.clone_from_slice(&vals[48..60]);
        options_raccourcis6.clone_from_slice(&vals[60..72]);
        if !vals[72].trim().is_empty() {
            *corps_a_corps = vals[72].clone();
        }
        if !vals[73].trim().is_empty() {
            *fin_de_tour = vals[73].clone();
        }
        if !vals[74].trim().is_empty() {
            *fiche_carac = vals[74].clone();
        }
        if !vals[75].trim().is_empty() {
            *ouvrir_inventaire = vals[75].clone();
        }
        if !vals[76].trim().is_empty() {
            *zoom_avant = vals[76].clone();
        }
        if !vals[77].trim().is_empty() {
            *zoom_arriere = vals[77].clone();
        }
    } else if vals.len() >= 36 + 6 {
        options_raccourcis.clone_from_slice(&vals[0..12]);
        options_raccourcis2.clone_from_slice(&vals[12..24]);
        options_raccourcis3.clone_from_slice(&vals[24..36]);
        if !vals[36].trim().is_empty() {
            *corps_a_corps = vals[36].clone();
        }
        if !vals[37].trim().is_empty() {
            *fin_de_tour = vals[37].clone();
        }
        if !vals[38].trim().is_empty() {
            *fiche_carac = vals[38].clone();
        }
        if !vals[39].trim().is_empty() {
            *ouvrir_inventaire = vals[39].clone();
        }
        if vals.len() >= 41 && !vals[40].trim().is_empty() {
            *zoom_avant = vals[40].clone();
        }
        if vals.len() >= 42 && !vals[41].trim().is_empty() {
            *zoom_arriere = vals[41].clone();
        }
    } else if vals.len() >= 24 + 4 {
        options_raccourcis.clone_from_slice(&vals[0..12]);
        options_raccourcis2.clone_from_slice(&vals[12..24]);
        if !vals[24].trim().is_empty() {
            *corps_a_corps = vals[24].clone();
        }
        if !vals[25].trim().is_empty() {
            *fin_de_tour = vals[25].clone();
        }
        if !vals[26].trim().is_empty() {
            *fiche_carac = vals[26].clone();
        }
        if !vals[27].trim().is_empty() {
            *ouvrir_inventaire = vals[27].clone();
        }
    } else {
        for (i, v) in vals.iter().enumerate().take(12) {
            options_raccourcis[i] = v.clone();
        }
        if let Some(v) = vals.get(12)
            && !v.trim().is_empty()
        {
            *corps_a_corps = v.clone();
        }
        if let Some(v) = vals.get(13)
            && !v.trim().is_empty()
        {
            *fin_de_tour = v.clone();
        }
        if let Some(v) = vals.get(14)
            && !v.trim().is_empty()
        {
            *fiche_carac = v.clone();
        }
        if let Some(v) = vals.get(15)
            && !v.trim().is_empty()
        {
            *ouvrir_inventaire = v.clone();
        }
    }
}

/// Nombre de lignes (une par barre) et d'emplacements par ligne.
pub const NB_BARRES_SORTS: usize = 6;
pub const NB_SLOTS_PAR_BARRE: usize = 12;

/// Vrai si la ligne et l'index désignent un emplacement valide.
pub fn barre_index_valide(row: usize, i: usize) -> bool {
    row < NB_BARRES_SORTS && i < NB_SLOTS_PAR_BARRE
}

/// Lit un emplacement de barre de sorts sans jamais paniquer.
#[allow(clippy::too_many_arguments)]
pub fn lire_slot_barres(
    b0: &[Option<String>; NB_SLOTS_PAR_BARRE],
    b1: &[Option<String>; NB_SLOTS_PAR_BARRE],
    b2: &[Option<String>; NB_SLOTS_PAR_BARRE],
    b3: &[Option<String>; NB_SLOTS_PAR_BARRE],
    b4: &[Option<String>; NB_SLOTS_PAR_BARRE],
    b5: &[Option<String>; NB_SLOTS_PAR_BARRE],
    row: usize,
    i: usize,
) -> Option<String> {
    if i >= NB_SLOTS_PAR_BARRE {
        return None;
    }
    let barre = match row {
        0 => b0,
        1 => b1,
        2 => b2,
        3 => b3,
        4 => b4,
        5 => b5,
        _ => return None,
    };
    barre.get(i).and_then(|slot| slot.clone())
}

/// Accès mutable à un emplacement de barre de sorts sans jamais paniquer.
#[allow(clippy::too_many_arguments)]
pub fn ecrire_slot_barres<'a>(
    b0: &'a mut [Option<String>; NB_SLOTS_PAR_BARRE],
    b1: &'a mut [Option<String>; NB_SLOTS_PAR_BARRE],
    b2: &'a mut [Option<String>; NB_SLOTS_PAR_BARRE],
    b3: &'a mut [Option<String>; NB_SLOTS_PAR_BARRE],
    b4: &'a mut [Option<String>; NB_SLOTS_PAR_BARRE],
    b5: &'a mut [Option<String>; NB_SLOTS_PAR_BARRE],
    row: usize,
    i: usize,
) -> Option<&'a mut Option<String>> {
    if i >= NB_SLOTS_PAR_BARRE {
        return None;
    }
    let barre = match row {
        0 => b0,
        1 => b1,
        2 => b2,
        3 => b3,
        4 => b4,
        5 => b5,
        _ => return None,
    };
    barre.get_mut(i)
}

pub fn collecter_barre_sorts(
    barre_sorts: &[Option<String>; 12],
    barre_sorts2: &[Option<String>; 12],
    barre_sorts3: &[Option<String>; 12],
    barre_sorts4: &[Option<String>; 12],
    barre_sorts5: &[Option<String>; 12],
    barre_sorts6: &[Option<String>; 12],
) -> Vec<Option<String>> {
    let mut vals: Vec<Option<String>> = Vec::with_capacity(72);
    vals.extend_from_slice(barre_sorts);
    vals.extend_from_slice(barre_sorts2);
    vals.extend_from_slice(barre_sorts3);
    vals.extend_from_slice(barre_sorts4);
    vals.extend_from_slice(barre_sorts5);
    vals.extend_from_slice(barre_sorts6);
    vals
}

pub fn appliquer_barre_sorts(
    vals: &[Option<String>],
    barre_sorts: &mut [Option<String>; 12],
    barre_sorts2: &mut [Option<String>; 12],
    barre_sorts3: &mut [Option<String>; 12],
    barre_sorts4: &mut [Option<String>; 12],
    barre_sorts5: &mut [Option<String>; 12],
    barre_sorts6: &mut [Option<String>; 12],
) {
    if vals.len() >= 72 {
        barre_sorts.clone_from_slice(&vals[0..12]);
        barre_sorts2.clone_from_slice(&vals[12..24]);
        barre_sorts3.clone_from_slice(&vals[24..36]);
        barre_sorts4.clone_from_slice(&vals[36..48]);
        barre_sorts5.clone_from_slice(&vals[48..60]);
        barre_sorts6.clone_from_slice(&vals[60..72]);
    } else if vals.len() >= 36 {
        barre_sorts.clone_from_slice(&vals[0..12]);
        barre_sorts2.clone_from_slice(&vals[12..24]);
        barre_sorts3.clone_from_slice(&vals[24..36]);
    } else if vals.len() >= 24 {
        barre_sorts.clone_from_slice(&vals[0..12]);
        barre_sorts2.clone_from_slice(&vals[12..24]);
    } else {
        for (i, v) in vals.iter().enumerate().take(12) {
            barre_sorts[i] = v.clone();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_raccourcis() {
        let mut barres: [[String; 12]; 6] = Default::default();
        for (b, row) in barres.iter_mut().enumerate() {
            for (i, slot) in row.iter_mut().enumerate() {
                *slot = format!("b{}-{}", b, i);
            }
        }
        let corps = "CORPS".to_string();
        let fin = "FIN".to_string();
        let fiche = "FICHE".to_string();
        let inv = "INV".to_string();
        let za = "ZA".to_string();
        let zb = "ZB".to_string();

        let vals = collecter_raccourcis(
            &barres[0], &barres[1], &barres[2], &barres[3], &barres[4], &barres[5], &corps, &fin,
            &fiche, &inv, &za, &zb,
        );
        assert_eq!(vals.len(), 78);

        let mut o0: [String; 12] = Default::default();
        let mut o1: [String; 12] = Default::default();
        let mut o2: [String; 12] = Default::default();
        let mut o3: [String; 12] = Default::default();
        let mut o4: [String; 12] = Default::default();
        let mut o5: [String; 12] = Default::default();
        let mut c = String::new();
        let mut f = String::new();
        let mut fc = String::new();
        let mut oi = String::new();
        let mut zav = String::new();
        let mut zar = String::new();

        appliquer_raccourcis(
            &vals, &mut o0, &mut o1, &mut o2, &mut o3, &mut o4, &mut o5, &mut c, &mut f, &mut fc,
            &mut oi, &mut zav, &mut zar,
        );

        assert_eq!(o0, barres[0]);
        assert_eq!(o1, barres[1]);
        assert_eq!(o2, barres[2]);
        assert_eq!(o3, barres[3]);
        assert_eq!(o4, barres[4]);
        assert_eq!(o5, barres[5]);
        assert_eq!(c, corps);
        assert_eq!(f, fin);
        assert_eq!(fc, fiche);
        assert_eq!(oi, inv);
        assert_eq!(zav, za);
        assert_eq!(zar, zb);
    }

    #[test]
    fn acces_barre_sorts_hors_bornes_sans_panic() {
        let barres: [[Option<String>; 12]; 6] = Default::default();
        let [r0, r1, r2, r3, r4, r5] = &barres;
        // Index hors bornes : retourne None sans panic.
        assert!(lire_slot_barres(r0, r1, r2, r3, r4, r5, 0, 12).is_none());
        assert!(lire_slot_barres(r0, r1, r2, r3, r4, r5, 0, usize::MAX).is_none());
        assert!(lire_slot_barres(r0, r1, r2, r3, r4, r5, 6, 0).is_none());
        assert!(lire_slot_barres(r0, r1, r2, r3, r4, r5, usize::MAX, 0).is_none());
        // Accès valide mais case vide : None.
        assert!(lire_slot_barres(r0, r1, r2, r3, r4, r5, 0, 0).is_none());

        let mut barres_mut: [[Option<String>; 12]; 6] = Default::default();
        {
            let [r0, r1, r2, r3, r4, r5] = &mut barres_mut;
            assert!(
                ecrire_slot_barres(
                    &mut *r0, &mut *r1, &mut *r2, &mut *r3, &mut *r4, &mut *r5, 0, 12
                )
                .is_none()
            );
            assert!(
                ecrire_slot_barres(
                    &mut *r0,
                    &mut *r1,
                    &mut *r2,
                    &mut *r3,
                    &mut *r4,
                    &mut *r5,
                    0,
                    usize::MAX
                )
                .is_none()
            );
            assert!(
                ecrire_slot_barres(
                    &mut *r0, &mut *r1, &mut *r2, &mut *r3, &mut *r4, &mut *r5, 6, 0
                )
                .is_none()
            );
            assert!(
                ecrire_slot_barres(
                    &mut *r0,
                    &mut *r1,
                    &mut *r2,
                    &mut *r3,
                    &mut *r4,
                    &mut *r5,
                    usize::MAX,
                    0
                )
                .is_none()
            );
            // Accès valide : écrit puis relit la valeur.
            *ecrire_slot_barres(
                &mut *r0, &mut *r1, &mut *r2, &mut *r3, &mut *r4, &mut *r5, 5, 11,
            )
            .expect("emplacement valide") = Some("Boule de feu".to_string());
        }
        assert_eq!(barres_mut[5][11].as_deref(), Some("Boule de feu"));
        assert!(barre_index_valide(5, 11));
        assert!(!barre_index_valide(6, 0));
        assert!(!barre_index_valide(0, 12));
    }

    #[test]
    fn round_trip_barre_sorts() {
        let mut barres: [[Option<String>; 12]; 6] = Default::default();
        for (b, row) in barres.iter_mut().enumerate() {
            for (i, slot) in row.iter_mut().enumerate() {
                *slot = Some(format!("s{}-{}", b, i));
            }
        }

        let vals = collecter_barre_sorts(
            &barres[0], &barres[1], &barres[2], &barres[3], &barres[4], &barres[5],
        );
        assert_eq!(vals.len(), 72);

        let mut o0: [Option<String>; 12] = Default::default();
        let mut o1: [Option<String>; 12] = Default::default();
        let mut o2: [Option<String>; 12] = Default::default();
        let mut o3: [Option<String>; 12] = Default::default();
        let mut o4: [Option<String>; 12] = Default::default();
        let mut o5: [Option<String>; 12] = Default::default();

        appliquer_barre_sorts(&vals, &mut o0, &mut o1, &mut o2, &mut o3, &mut o4, &mut o5);

        assert_eq!(o0, barres[0]);
        assert_eq!(o1, barres[1]);
        assert_eq!(o2, barres[2]);
        assert_eq!(o3, barres[3]);
        assert_eq!(o4, barres[4]);
        assert_eq!(o5, barres[5]);
    }
}
