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

    pub fn changer_carte(&mut self, chemin: &str, spawn: Position) {
        match charger_map(chemin) {
            Ok(nc) => {
                self.sim.carte = nc;
                self.sim.pos_joueur = spawn;
                self.sim.pos_spawn = spawn;
                self.sim.hero_visuel = (spawn.x as f32, spawn.y as f32);
                self.sim.chemin_anim.clear();
                self.sim.anim_en_cours = false;
                self.sim.progression_anim = 0.0;
                self.sim.cible_en_attente = None;
                self.carte_chemin = chemin.to_string();
                if let Some(i) = self.cartes_dispo.iter().position(|c| c == chemin) {
                    self.index_carte = i;
                }
                self.sim.monstre_pos = None;
                self.sim.message_jeu = format!("Nouvelle zone : {}.", chemin);
            }
            Err(e) => self.sim.message_jeu = format!("Erreur chargement carte : {}", e),
        }
    }

    pub fn verifier_sortie(&mut self) -> bool {
        if let Some((dest, spawn)) = self.sim.carte.transition_sortie(&self.sim.pos_joueur) {
            self.changer_carte(&dest, spawn);
            true
        } else {
            false
        }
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
