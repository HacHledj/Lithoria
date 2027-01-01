use super::*;

impl App {
    pub fn traiter_fermeture(&mut self, event_loop: &ActiveEventLoop) {
        self.sauvegarder_preferences();
        event_loop.exit();
    }

    pub fn traiter_redimensionnement(&mut self, size: winit::dpi::PhysicalSize<u32>) {
        // Windows signale des tailles déjà dépassées au démarrage (petite
        // fenêtre avant agrandissement), et 0×0 quand la fenêtre est réduite.
        if size.width == 0
            || size.height == 0
            || self.window.as_ref().is_some_and(|w| w.inner_size() != size)
        {
            return;
        }
        if let Some(w) = self.window.as_ref() {
            self.etat_fenetre
                .noter((size.width, size.height), w.is_maximized());
        }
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
        // La deuxième barre de sorts est un module optionnel (ajouté
        // dynamiquement) : on l'inclut au redimensionnement pour qu'elle soit
        // repositionnée comme les autres modules.
        let mut modules_a_traiter: Vec<Module> = Module::TOUS
            .iter()
            .chain(Module::PANNEAUX.iter())
            .chain(Module::COMBAT.iter())
            .copied()
            .collect();
        if self.modules.contient_module(Module::BarreSortsObjets2) {
            modules_a_traiter.push(Module::BarreSortsObjets2);
        }
        for module in modules_a_traiter {
            let etat = self.modules.get_mut(module);
            if !etat.visible {
                if !etat.deplace {
                    etat.positionnee = false;
                } else {
                    etat.repositionner_deplace(old.unwrap_or((sw, sh)), (sw, sh));
                }
                continue;
            }
            if etat.deplace {
                etat.repositionner_deplace(old.unwrap_or((sw, sh)), (sw, sh));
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
                    Module::BarreSortsObjets2 => {
                        etat.placer_a_droite_de(vie_pos, vie_taille, sw, sh)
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
        if self.modules.get(Module::Emotes).visible && !self.modules.get(Module::Emotes).deplace {
            let (sw, sh) = (sw, sh);
            let (chat_pos, chat_taille) = {
                let c = self.modules.get(Module::Chat);
                (c.position, c.taille)
            };
            self.modules
                .get_mut(Module::Emotes)
                .placer_a_droite_de(chat_pos, chat_taille, sw, sh);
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
