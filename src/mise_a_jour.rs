use super::*;

impl App {
    pub fn traiter_fermeture(&mut self, event_loop: &ActiveEventLoop) {
                self.sauvegarder_preferences();
                event_loop.exit();
            
    }

    pub fn traiter_redimensionnement(&mut self, size: winit::dpi::PhysicalSize<u32>) {
                let old = self
                    .moteur
                    .as_ref()
                    .map(|m| (m.size.width as f32, m.size.height as f32));
                if let Some(m) = self.moteur.as_mut() {
                    m.redimensionner(size);
                }
                let sw = size.width as f32;
                let sh = size.height as f32;
                let mut vie_pos = (0.0_f32, 0.0_f32);
                let mut vie_taille = (100.0_f32, 100.0_f32);
                for module in Module::TOUS
                    .iter()
                    .chain(Module::PANNEAUX.iter())
                    .chain(Module::COMBAT.iter())
                {
                    let module = *module;
                    let etat = self.modules.get_mut(module);
                    if !etat.visible {
                        if !etat.deplace {
                            etat.positionnee = false;
                        } else {
                            let (w, h) = etat.taille;
                            let (x, y) = etat.position;
                            let (ow, oh) = old.unwrap_or((sw, sh));
                            let fx = if ow - w > 0.0 {
                                (x / (ow - w)).clamp(0.0, 1.0)
                            } else {
                                0.0
                            };
                            let fy = if oh - h > 0.0 {
                                (y / (oh - h)).clamp(0.0, 1.0)
                            } else {
                                0.0
                            };
                            // Accrochage aux bords pour éviter les décalages.
                            let fx = if fx < 0.01 {
                                0.0
                            } else if fx > 0.99 {
                                1.0
                            } else {
                                fx
                            };
                            let fy = if fy < 0.01 {
                                0.0
                            } else if fy > 0.99 {
                                1.0
                            } else {
                                fy
                            };
                            let nx = (fx * (sw - w).max(0.0)).clamp(0.0, (sw - w).max(0.0));
                            let ny = (fy * (sh - h).max(0.0)).clamp(0.0, (sh - h).max(0.0));
                            etat.position = (nx, ny);
                        }
                        continue;
                    }
                    if etat.deplace {
                        let (w, h) = etat.taille;
                        let (x, y) = etat.position;
                        let (ow, oh) = old.unwrap_or((sw, sh));
                        let fx = if ow - w > 0.0 {
                            (x / (ow - w)).clamp(0.0, 1.0)
                        } else {
                            0.0
                        };
                        let fy = if oh - h > 0.0 {
                            (y / (oh - h)).clamp(0.0, 1.0)
                        } else {
                            0.0
                        };
                        let fx = if fx < 0.01 {
                            0.0
                        } else if fx > 0.99 {
                            1.0
                        } else {
                            fx
                        };
                        let fy = if fy < 0.01 {
                            0.0
                        } else if fy > 0.99 {
                            1.0
                        } else {
                            fy
                        };
                        let nx = (fx * (sw - w).max(0.0)).clamp(0.0, (sw - w).max(0.0));
                        let ny = (fy * (sh - h).max(0.0)).clamp(0.0, (sh - h).max(0.0));
                        etat.position = (nx, ny);
                    } else {
                        match module {
                            Module::MicroMenu => etat.placer_a_droite(sw, sh),
                            Module::VieCaracteristiques => {
                                etat.placer_en_bas_centre(sw, sh);
                                vie_pos = etat.position;
                                vie_taille = etat.taille;
                            }
                            Module::BarreSortsObjets => {
                                etat.placer_a_gauche_de(vie_pos, vie_taille, sw, sh)
                            }
                            Module::Emotes => {}
                            Module::MiniCarte => etat.placer_en_bas_droite(sw, sh),
                            Module::Chat => etat.placer_en_bas_gauche(sw, sh),
                            Module::SuiviQuetes => etat.placer_a_gauche_200(sw, sh),
                            Module::Alterations => etat.placer_en_haut_centre(sw, sh),
                            _ => {
                                if etat.positionnee {
                                    etat.centrer(sw, sh);
                                }
                            }
                        }
                    }
                    // Position réelle du module Vie, qu'il soit déplacé ou non,
                    // pour placer la barre de sort au bon endroit.
                    if module == Module::VieCaracteristiques {
                        vie_pos = etat.position;
                        vie_taille = etat.taille;
                    }
                }
                if self.modules.get(Module::Emotes).visible
                    && !self.modules.get(Module::Emotes).deplace
                {
                    let (sw, sh) = (sw, sh);
                    let (chat_pos, chat_taille) = {
                        let c = self.modules.get(Module::Chat);
                        (c.position, c.taille)
                    };
                    self.modules.get_mut(Module::Emotes).placer_a_droite_de(
                        chat_pos,
                        chat_taille,
                        sw,
                        sh,
                    );
                }
                let etat = self.modules.get_mut(Module::OrdreCombattants);
                if etat.visible && !etat.deplace {
                    etat.placer_en_haut_centre(sw, sh);
                }
                let etat = self.modules.get_mut(Module::FinDeTour);
                if etat.visible && !etat.deplace {
                    etat.placer_en_haut_centre(sw, sh);
                }
                // Les positions et tailles ajustées par le redimensionnement
                // de la fenêtre sont sauvegardées.
                self.sauvegarder_preferences();
            
    }

}
