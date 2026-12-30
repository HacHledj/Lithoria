use super::*;

impl App {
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
        let mut vals: Vec<String> = self.options_raccourcis.to_vec();
        vals.extend(self.options_raccourcis2.to_vec());
        vals.extend(self.options_raccourcis3.to_vec());
        vals.extend(self.options_raccourcis4.to_vec());
        vals.extend(self.options_raccourcis5.to_vec());
        vals.extend(self.options_raccourcis6.to_vec());
        vals.push(self.options_raccourci_corps_a_corps.clone());
        vals.push(self.options_raccourci_fin_de_tour.clone());
        vals.push(self.options_raccourci_fiche_carac.clone());
        vals.push(self.options_raccourci_ouvrir_inventaire.clone());
        vals.push(self.options_raccourci_zoom_avant.clone());
        vals.push(self.options_raccourci_zoom_arriere.clone());
        if let Ok(contenu) = serde_json::to_string_pretty(&vals) {
            let _ = std::fs::write("raccourcis.json", contenu);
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

    /// Lit l'emplacement `i` de la ligne `row` (0, 1 ou 2) de la barre de sorts.
    pub fn barre_slot(&self, row: usize, i: usize) -> Option<String> {
        match row {
            0 => self.barre_sorts[i].clone(),
            1 => self.barre_sorts2[i].clone(),
            2 => self.barre_sorts3[i].clone(),
            3 => self.barre_sorts4[i].clone(),
            4 => self.barre_sorts5[i].clone(),
            _ => self.barre_sorts6[i].clone(),
        }
    }

    /// Accès mutable à l'emplacement `i` de la ligne `row`.
    pub fn barre_slot_mut(&mut self, row: usize, i: usize) -> &mut Option<String> {
        match row {
            0 => &mut self.barre_sorts[i],
            1 => &mut self.barre_sorts2[i],
            2 => &mut self.barre_sorts3[i],
            3 => &mut self.barre_sorts4[i],
            4 => &mut self.barre_sorts5[i],
            _ => &mut self.barre_sorts6[i],
        }
    }

    /// Déplace ou échange un sort entre deux emplacements de la barre de sorts.
    /// Si l'emplacement cible est vide, le sort quitte son emplacement source
    /// (il est déplacé, jamais dupliqué).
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
        let src = self.barre_slot(src_row, src_idx);
        let dst = self.barre_slot(dst_row, dst_idx);
        *self.barre_slot_mut(dst_row, dst_idx) = src;
        *self.barre_slot_mut(src_row, src_idx) = dst;
    }

    /// Sauvegarde les emplacements de la barre de sorts.
    pub fn sauvegarder_barre_sorts(&self) {
        let mut vals: Vec<Option<String>> = self.barre_sorts.to_vec();
        vals.extend(self.barre_sorts2.to_vec());
        vals.extend(self.barre_sorts3.to_vec());
        vals.extend(self.barre_sorts4.to_vec());
        vals.extend(self.barre_sorts5.to_vec());
        vals.extend(self.barre_sorts6.to_vec());
        if let Ok(contenu) = serde_json::to_string_pretty(&vals) {
            let _ = std::fs::write("barre_sorts.json", contenu);
        }
    }
}
