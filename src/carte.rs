use super::*;

impl App {
    pub fn nouvelle_carte(cartes: &[String], index: usize) -> Grille {
        if cartes.is_empty() {
            let mut c = Grille::nouvelle(6, 6, TypeCase::Herbe);
            for y in 0..5i32 {
                c.set_case(&Position::nouveau(2, y), TypeCase::Mur);
            }
            c.set_case(&Position::nouveau(5, 5), TypeCase::Menhir);
            c
        } else {
            charger_map(&cartes[index]).unwrap_or_else(|_| Grille::nouvelle(6, 6, TypeCase::Herbe))
        }
    }

    pub fn case_sous_souris(moteur: &Moteur3D, mx: f32, my: f32) -> Option<Position> {
        let cam = &moteur.camera;
        let vp = cam.view_proj();
        let inv = vp.inverse();
        let w = moteur.size.width as f32;
        let h = moteur.size.height as f32;
        let ndcx = 2.0 * mx / w - 1.0;
        let ndcy = 1.0 - 2.0 * my / h;
        let near = inv * glam::Vec4::new(ndcx, ndcy, -1.0, 1.0);
        let far = inv * glam::Vec4::new(ndcx, ndcy, 1.0, 1.0);
        let near = near.truncate() / near.w;
        let far = far.truncate() / far.w;
        let dir = (far - near).normalize();
        if dir.y.abs() < 1e-6 {
            return None;
        }
        let t = -near.y / dir.y;
        if t < 0.0 {
            return None;
        }
        let pt = near + dir * t;
        // Les cubes sont centrés sur des coordonnées entières, donc on arrondit
        // au plus proche (et non pas floor) pour sélectionner la bonne case.
        Some(Position::nouveau(pt.x.round() as i32, pt.z.round() as i32))
    }

    pub fn mettre_a_jour_titre(&self) {
        if let Some(w) = self.window.as_ref() {
            let titre = if self.mode_editeur {
                "Lithoria 3D | ÉDITEUR".to_string()
            } else if self.panneau_ouvert() {
                format!("Lithoria 3D | {}", self.message_panneau)
            } else if self.sim.mode == Mode::Combat {
                if !self.sim.partie.placement_termine && self.sim.placement_timer_actif {
                    format!(
                        "Lithoria 3D | Placement: {:.0}s | {}",
                        self.sim.placement_timer,
                        self.sim.partie.message.replace('\n', " | ")
                    )
                } else {
                    format!(
                        "Lithoria 3D | {}",
                        self.sim.partie.message.replace('\n', " | ")
                    )
                }
            } else {
                format!("Lithoria 3D | {}", self.sim.message_jeu)
            };
            w.set_title(&titre);
        }
    }

    /// Sauvegarde les préférences du HUD.
    pub fn sauvegarder_preferences(&self) {
        let prefs = self.modules.vers_preferences();
        if let Ok(contenu) = serde_json::to_string_pretty(&prefs) {
            let _ = std::fs::write("preferences.json", contenu);
        }
    }
}
