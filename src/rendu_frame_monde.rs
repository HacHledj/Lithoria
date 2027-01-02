use super::*;

impl App {
    pub fn dessiner_monde(&mut self) {
        // Rendu
        if let Some(m) = self.moteur.as_mut() {
            let mut cases = Vec::new();
            let h = self.sim.carte.hauteur as i32;
            for y in 0..(self.sim.carte.hauteur as i32) {
                for x in 0..(self.sim.carte.largeur as i32) {
                    let t = self
                        .sim
                        .carte
                        .case(&Position::nouveau(x, y))
                        .unwrap_or(TypeCase::Herbe);
                    cases.push((x, (h - 1) - y, t));
                }
            }
            let joueur_render = (
                self.sim.hero_visuel.0,
                (h - 1) as f32 - self.sim.hero_visuel.1,
            );
            let monstre_render = match self.sim.mode {
                Mode::Exploration => self
                    .sim
                    .monstre_pos
                    .map(|p| (p.x as f32, (h - 1) as f32 - p.y as f32)),
                Mode::Combat => Some((
                    self.sim.monstre_visuel.0,
                    (h - 1) as f32 - self.sim.monstre_visuel.1,
                )),
            };
            // Surbrillance des cases atteignables en combat.
            let mut surbrillance: Vec<(i32, i32)> = Vec::new();
            let mut couleur_surbrillance = [0.30, 0.62, 0.16];
            let mut surbrillance2: Vec<(i32, i32)> = Vec::new();
            let mut couleur_surbrillance2 = [0.90, 0.20, 0.20];
            // Case survolée par la souris (destination PM / cible de sort).
            let mut survol: Vec<(i32, i32)> = Vec::new();
            let mut couleur_survol = [1.0, 1.0, 1.0];
            if (self.sim.mode == Mode::Combat)
                && !self.sim.partie.combat_termine
                && !self.sim.partie.placement_termine
            {
                for p in self.sim.partie.cases_de_placement_heros(&self.sim.carte) {
                    surbrillance.push((p.x, (h - 1) - p.y));
                }
                couleur_surbrillance = [0.20, 0.40, 0.90];
                for p in self.sim.partie.cases_de_placement_monstre(&self.sim.carte) {
                    surbrillance2.push((p.x, (h - 1) - p.y));
                }
                couleur_surbrillance2 = [0.90, 0.20, 0.20];
            } else if (self.sim.mode == Mode::Combat)
                && !self.sim.partie.combat_termine
                && self.sim.partie.placement_termine
                && self.sim.partie.etat.est_tour_joueur()
            {
                if self.sort_selectionne {
                    // Pendant un déplacement en cours, la portée (PO) est
                    // affichée sur la case d'arrivée finale (voir bloc
                    // plus bas) : on évite un double halo autour de la
                    // position intermédiaire du héros.
                    if !self.sim.anim_en_cours {
                        for p in self.sim.partie.cases_de_sort(&self.sim.carte) {
                            surbrillance.push((p.x, (h - 1) - p.y));
                        }
                        // Portée (PO) : violet, couleur du badge PO.
                        couleur_surbrillance = [0.54, 0.24, 0.82];
                    }
                } else {
                    for p in self.sim.partie.cases_de_deplacement(&self.sim.carte) {
                        surbrillance.push((p.x, (h - 1) - p.y));
                    }
                    couleur_surbrillance = [0.30, 0.62, 0.16];
                }
            }
            // Case survolée par la souris : mise en surbrillance si elle
            // fait partie de la zone active (PM / sort / placement).
            if let Some(pos_brut) = App::case_sous_souris(m, self.mouse_pos.0, self.mouse_pos.1) {
                let pos =
                    Position::nouveau(pos_brut.x, self.sim.carte.hauteur as i32 - 1 - pos_brut.y);
                if self.sim.carte.est_dans(&pos) {
                    let dans_zone = if (self.sim.mode == Mode::Combat)
                        && !self.sim.partie.combat_termine
                        && !self.sim.partie.placement_termine
                    {
                        self.sim
                            .partie
                            .cases_de_placement_heros(&self.sim.carte)
                            .contains(&pos)
                    } else if (self.sim.mode == Mode::Combat)
                        && !self.sim.partie.combat_termine
                        && self.sim.partie.placement_termine
                        && self.sim.partie.etat.est_tour_joueur()
                    {
                        if self.sort_selectionne {
                            self.sim
                                .partie
                                .cases_de_sort(&self.sim.carte)
                                .contains(&pos)
                        } else {
                            self.sim
                                .partie
                                .cases_de_deplacement(&self.sim.carte)
                                .contains(&pos)
                        }
                    } else {
                        false
                    };
                    if dans_zone {
                        if (self.sim.mode == Mode::Combat)
                            && !self.sim.partie.combat_termine
                            && !self.sim.partie.placement_termine
                        {
                            survol.push((pos.x, (h - 1) - pos.y));
                            couleur_survol = [0.40, 0.70, 1.00];
                        } else if self.sort_selectionne {
                            // Prévisualisation en rouge de la zone d'effet du sort
                            // centrée sur la case survolée (sans tuile orange).
                            for p in cases_dans_zone(
                                &pos,
                                &self.sim.partie.sort.forme,
                                self.sim.partie.sort.taille_zone,
                                &self.sim.carte,
                            ) {
                                surbrillance2.push((p.x, (h - 1) - p.y));
                            }
                            couleur_surbrillance2 = [0.90, 0.20, 0.20];
                        } else {
                            survol.push((pos.x, (h - 1) - pos.y));
                            couleur_survol = [0.35, 0.95, 0.45];
                        }
                    }
                }
            }
            // Pendant un déplacement en cours, prévisualiser la zone du sort
            // sur la case d'arrivée, en plus du survol de la souris.
            if self.sort_selectionne && self.sim.anim_en_cours {
                // Case d'arrivée finale : celle cliquée pour le
                // déplacement (ou la nouvelle cible en attente), pas la
                // position intermédiaire du héros.
                let dest = self.sim.cible_en_attente.unwrap_or_else(|| {
                    self.sim
                        .chemin_anim
                        .last()
                        .copied()
                        .unwrap_or(self.sim.partie.pos_heros)
                });
                for p in cases_dans_zone(
                    &dest,
                    &self.sim.partie.sort.forme,
                    self.sim.partie.sort.taille_zone,
                    &self.sim.carte,
                ) {
                    surbrillance2.push((p.x, (h - 1) - p.y));
                }
                couleur_surbrillance2 = [0.90, 0.20, 0.20];
                // Prévisualisation de la PO (portée de lancement) sur la
                // case d'arrivée finale : mêmes cases que si le héros
                // était déjà à destination.
                for p in self.sim.partie.cases_de_sort_depuis(&self.sim.carte, &dest) {
                    surbrillance.push((p.x, (h - 1) - p.y));
                }
                couleur_surbrillance = [0.54, 0.24, 0.82];
            }
            // Sorties de la carte courante.
            let sorties: Vec<(i32, i32)> = self
                .sim
                .carte
                .sorties
                .iter()
                .map(|s| (s.x, (h - 1) - s.y))
                .collect();
            let regard = (self.sim.mode == Mode::Combat)
                .then_some(self.sim.partie.dernier_sort)
                .flatten()
                .map(|(numero, cible)| (numero, cible.x as f32, ((h - 1) - cible.y) as f32));
            m.regarder(regard);
            let autres: Vec<(u32, f32, f32)> = self
                .client
                .iter()
                .flat_map(|c| &c.autres)
                .map(|j| (j.id, j.visuel.0, (h - 1) as f32 - j.visuel.1))
                .collect();
            m.rendre_frame(
                &cases,
                joueur_render,
                monstre_render,
                &autres,
                [
                    (&surbrillance[..], couleur_surbrillance),
                    (&surbrillance2[..], couleur_surbrillance2),
                    (&survol[..], couleur_survol),
                ],
                &sorties,
            );
        }
    }
}
