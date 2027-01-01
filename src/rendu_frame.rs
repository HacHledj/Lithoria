use super::*;

impl App {
    pub fn mettre_a_jour_frame(&mut self) {
        let now = Instant::now();
        let dt = self
            .dernier_instant
            .map(|t| (now - t).as_secs_f32())
            .unwrap_or(0.016)
            .clamp(0.0, 0.1);
        self.dernier_instant = Some(now);
        self.update(dt);

        // Réseau : mise à jour réseau chaque frame.
        if self.client.is_some() {
            let mut perte: Option<String> = None;
            if let Some(c) = self.client.as_mut() {
                c.mettre_a_jour();
                // Intègre les messages de chat reçus du serveur.
                let recus = std::mem::take(&mut c.chat_recus);
                for (canal_nom, expediteur, texte, _seq) in recus {
                    if let Some(canal) = CanalChat::depuis_nom(&canal_nom) {
                        let i = CANAUX_CHAT.iter().position(|x| *x == canal).unwrap_or(0);
                        self.sim.chat_seq_counter += 1;
                        self.sim.chat_messages.push(MessageChat {
                            canal,
                            expediteur,
                            texte,
                            seq: self.sim.chat_seq_counter,
                        });
                        if !self.sim.chat_canaux_actifs[i] {
                            self.sim.chat_notif[i] += 1;
                        }
                    }
                }
                if !c.connecte {
                    perte = Some(
                        c.refus
                            .clone()
                            .unwrap_or_else(|| "Connexion perdue.".to_string()),
                    );
                }
            }
            if let Some(raison) = perte {
                self.client = None;
                self.deconnexion_serveur = Some(raison.clone());
                self.etat_ecran.deconnexion(raison.clone());
                self.sim.message_jeu = format!(
                    "Connexion au serveur perdue : {}. R : se reconnecter | Échap : revenir en local.",
                    raison
                );
            }
        }

        // Auto retour combat (logique déplacée dans SimState).
        self.sim.mettre_a_jour_fin_combat();
    }

    pub fn dessiner_hud(&mut self) {
        // Écran d'entrée (titre / connexion) : on n'affiche pas le HUD de jeu.
        if self.etat_ecran.ecran != Ecran::EnJeu {
            if let Some(m) = self.moteur.as_mut() {
                let sw = m.size.width as f32;
                let sh = m.size.height as f32;
                m.ui_rect(0.0, 0.0, sw, sh, [0.05, 0.05, 0.1, 1.0]);
                match self.etat_ecran.ecran {
                    Ecran::Titre => {
                        m.ui_rect(
                            sw / 2.0 - 40.0,
                            sh / 2.0 - 130.0,
                            80.0,
                            80.0,
                            [0.8, 0.6, 0.2, 1.0],
                        );
                        let title = "LITHORIA";
                        let tw = m.ui_text_largeur(title, 48.0);
                        m.ui_text(
                            (sw - tw) / 2.0,
                            sh / 2.0 - 30.0,
                            title,
                            48.0,
                            [1.0, 0.9, 0.5, 1.0],
                        );
                        let bw = 200.0_f32;
                        let bh = 50.0_f32;
                        let bx = (sw - bw) / 2.0;
                        let by = sh / 2.0 + 60.0;
                        m.ui_rect(bx, by, bw, bh, [0.2, 0.3, 0.5, 1.0]);
                        let pt = "Jouer";
                        let tp = m.ui_text_largeur(pt, 20.0);
                        m.ui_text(
                            bx + (bw - tp) / 2.0,
                            by + 15.0,
                            pt,
                            20.0,
                            [1.0, 1.0, 1.0, 1.0],
                        );
                    }
                    Ecran::Serveurs => {
                        let title = "Serveurs";
                        let tw = m.ui_text_largeur(title, 32.0);
                        m.ui_text(
                            (sw - tw) / 2.0,
                            sh / 2.0 - 120.0,
                            title,
                            32.0,
                            [1.0, 0.9, 0.5, 1.0],
                        );
                        // Liste (un seul serveur local).
                        for (i, (label, addr)) in self.etat_ecran.serveurs.iter().enumerate() {
                            let ly = sh / 2.0 - 40.0 + i as f32 * 40.0;
                            let sel = i == self.etat_ecran.selection;
                            let bg = if sel {
                                [0.25, 0.35, 0.55, 1.0]
                            } else {
                                [0.18, 0.18, 0.28, 1.0]
                            };
                            m.ui_rect(sw / 2.0 - 200.0, ly, 400.0, 32.0, bg);
                            m.ui_text(
                                sw / 2.0 - 190.0,
                                ly + 8.0,
                                label,
                                16.0,
                                [1.0, 1.0, 1.0, 1.0],
                            );
                            m.ui_text(
                                sw / 2.0 - 190.0 + 200.0,
                                ly + 8.0,
                                addr,
                                14.0,
                                [0.7, 0.7, 0.7, 1.0],
                            );
                        }
                        if let Some(err) = self.etat_ecran.erreur.as_ref() {
                            m.ui_text(
                                sw / 2.0 - 200.0,
                                sh / 2.0 + 10.0,
                                err,
                                14.0,
                                [1.0, 0.4, 0.4, 1.0],
                            );
                        }
                        if self.etat_ecran.en_connexion {
                            m.ui_text(
                                sw / 2.0 - 80.0,
                                sh / 2.0 + 10.0,
                                "Connexion...",
                                16.0,
                                [0.8, 0.8, 1.0, 1.0],
                            );
                        }
                        let bw = 200.0_f32;
                        let bh = 44.0_f32;
                        let bx = (sw - bw) / 2.0;
                        let by = sh / 2.0 + 40.0;
                        m.ui_rect(bx, by, bw, bh, [0.2, 0.5, 0.3, 1.0]);
                        let pt = "Se connecter";
                        let tp = m.ui_text_largeur(pt, 18.0);
                        m.ui_text(
                            bx + (bw - tp) / 2.0,
                            by + 12.0,
                            pt,
                            18.0,
                            [1.0, 1.0, 1.0, 1.0],
                        );
                        let rbw = 120.0_f32;
                        let rbh = 36.0_f32;
                        let rbx = (sw - rbw) / 2.0;
                        let rby = sh / 2.0 + 100.0;
                        m.ui_rect(rbx, rby, rbw, rbh, [0.3, 0.2, 0.2, 1.0]);
                        let rt = "Retour";
                        let tr = m.ui_text_largeur(rt, 16.0);
                        m.ui_text(
                            rbx + (rbw - tr) / 2.0,
                            rby + 10.0,
                            rt,
                            16.0,
                            [1.0, 1.0, 1.0, 1.0],
                        );
                    }
                    Ecran::EnJeu => {}
                }
            }
            return;
        }
        // Queue UI
        let apercu_drag = self.modules.apercu_glissement();
        let sorts_panneau_lignes = {
            let n_classe = self
                .sim
                .heros
                .sorts
                .iter()
                .filter(|n| !mon_jeu_dragon::donnees::est_sort_commun(n))
                .count();
            let n_communs = self
                .sim
                .heros
                .sorts
                .iter()
                .filter(|n| mon_jeu_dragon::donnees::est_sort_commun(n))
                .count();
            n_classe.max(n_communs).div_ceil(3).max(1)
        };
        let sorts_panneau_actifs_liste: Vec<String> = if self.sorts_onglet == 0 {
            self.sim
                .heros
                .sorts
                .iter()
                .filter(|n| !mon_jeu_dragon::donnees::est_sort_commun(n))
                .cloned()
                .collect()
        } else {
            self.sim
                .heros
                .sorts
                .iter()
                .filter(|n| mon_jeu_dragon::donnees::est_sort_commun(n))
                .cloned()
                .collect()
        };
        let curseur_visible = (self.temps_ui * 2.0).floor() as i32 % 2 == 0;
        if let Some(m) = self.moteur.as_mut() {
            // HUD exploration
            if !self.mode_editeur && self.sim.mode == Mode::Exploration {
                m.ui_text(20.0, 40.0, "E = éditeur", 16.0, [0.83, 0.83, 0.83, 1.0]);
            }
            if self.mode_editeur {
                m.ui_text(20.0, 40.0, "MODE ÉDITEUR", 28.0, [1.0, 0.84, 0.0, 1.0]);
                m.ui_text(
                    20.0,
                    70.0,
                    "1=Herbe 2=Mur 3=Eau 4=Menhir",
                    20.0,
                    [1.0, 1.0, 1.0, 1.0],
                );
                m.ui_text(
                    20.0,
                    100.0,
                    "Ctrl+S = sauvegarder | Ctrl+L = charger | E = jeu",
                    18.0,
                    [0.83, 0.83, 0.83, 1.0],
                );
                m.ui_text(
                    20.0,
                    130.0,
                    &self.sim.message_jeu,
                    18.0,
                    [0.83, 0.83, 0.83, 1.0],
                );
            }
            if self.client.is_some() || self.deconnexion_serveur.is_some() {
                m.ui_text(20.0, 40.0, "EN LIGNE", 24.0, [1.0, 0.65, 0.0, 1.0]);
                let mut y = 66.0;
                if let Some(raison) = self.deconnexion_serveur.as_ref() {
                    let sw = m.size.width as f32;
                    let sh = m.size.height as f32;
                    let pw = 620.0_f32;
                    let ph = 190.0_f32;
                    let px = ((sw - pw) / 2.0).max(0.0);
                    let py = ((sh - ph) / 2.0).max(0.0);
                    m.ui_rect(px, py, pw, ph, [0.08, 0.06, 0.1, 0.95]);
                    m.ui_rect(px, py, pw, 2.0, [1.0, 0.4, 0.4, 1.0]);
                    m.ui_text(
                        px + 20.0,
                        py + 18.0,
                        "CONNEXION AU SERVEUR PERDUE",
                        24.0,
                        [1.0, 0.4, 0.4, 1.0],
                    );
                    m.ui_text(px + 20.0, py + 58.0, raison, 18.0, [1.0, 1.0, 1.0, 1.0]);
                    m.ui_text(
                        px + 20.0,
                        py + 100.0,
                        "R : se reconnecter au serveur local",
                        18.0,
                        [0.83, 0.88, 1.0, 1.0],
                    );
                    m.ui_text(
                        px + 20.0,
                        py + 130.0,
                        "Échap : revenir en mode local",
                        18.0,
                        [0.83, 0.88, 1.0, 1.0],
                    );
                } else if let Some(c) = self.client.as_ref() {
                    match c.etat.as_ref() {
                        Some(etat) => {
                            let mode = match etat.mode {
                                Mode::Exploration => "Exploration",
                                Mode::Combat => "Combat",
                            };
                            let lignes = [
                                format!(
                                    "{} | position ({}, {})",
                                    mode, etat.pos_joueur.x, etat.pos_joueur.y
                                ),
                                format!(
                                    "Héros : {} niveau {} | {} XP",
                                    etat.heros.nom, etat.heros.niveau, etat.heros.experience
                                ),
                                etat.message_jeu.clone(),
                            ];
                            for ligne in &lignes {
                                m.ui_text(20.0, y, ligne, 18.0, [0.83, 0.83, 0.83, 1.0]);
                                y += 20.0;
                            }
                            if let Some(combat) = etat.combat.as_ref() {
                                let infos = [
                                    format!(
                                        "Combat tour {} | PA {}/{} PM {}/{}",
                                        combat.tour,
                                        combat.pa,
                                        combat.pa_max,
                                        combat.pm,
                                        combat.pm_max
                                    ),
                                    format!(
                                        "Héros {} PV | {} {} PV",
                                        combat.pv_heros, combat.nom_monstre, combat.pv_monstre
                                    ),
                                    combat.message.clone(),
                                ];
                                for ligne in &infos {
                                    m.ui_text(20.0, y, ligne, 18.0, [1.0, 0.8, 0.6, 1.0]);
                                    y += 20.0;
                                }
                            }
                        }
                        None => {
                            m.ui_text(
                                20.0,
                                y,
                                "Connexion au serveur...",
                                18.0,
                                [0.83, 0.83, 0.83, 1.0],
                            );
                            y += 20.0;
                        }
                    }
                    if let Some(refus) = c.refus.as_ref() {
                        m.ui_text(
                            20.0,
                            y,
                            &format!("Refus : {}", refus),
                            18.0,
                            [1.0, 0.4, 0.4, 1.0],
                        );
                    }
                }
            }
            // Modules de combat : visibles uniquement pendant un combat.
            for module_combat in [Module::OrdreCombattants, Module::FinDeTour] {
                if self.sim.mode == Mode::Combat
                    || (self.client.is_some()
                        && self
                            .client
                            .as_ref()
                            .and_then(|c| c.etat.as_ref())
                            .is_some_and(|e| e.combat.is_some()))
                {
                    let m = self.modules.get_mut(module_combat);
                    if !m.actif {
                        m.actif = true;
                        m.visible = true;
                        // On ne réinitialise la position que si l'utilisateur
                        // n'a pas déplacé le module à la main, comme pour les
                        // autres modules.
                        if !m.deplace {
                            m.positionnee = false;
                        }
                    }
                } else {
                    let m = self.modules.get_mut(module_combat);
                    if !m.deplace {
                        m.positionnee = false;
                    }
                    m.actif = false;
                    m.visible = false;
                }
            }
            // Modules du HUD.
            let micro_visible = self.modules.get(Module::MicroMenu).actif && !self.mode_editeur;
            self.modules.afficher(Module::MicroMenu, micro_visible);
            // Repositionne le micro menu s'il n'a jamais été placé ou s'il est hors écran.
            if micro_visible {
                let mm = self.modules.get(Module::MicroMenu);
                let (sw, sh) = (m.size.width as f32, m.size.height as f32);
                let hors_ecran = mm.position.0 < 0.0
                    || mm.position.1 < 0.0
                    || mm.position.0 + mm.taille.0 > sw
                    || mm.position.1 + mm.taille.1 > sh;
                if !mm.positionnee || hors_ecran {
                    self.modules.get_mut(Module::MicroMenu).positionnee = false;
                    self.modules
                        .get_mut(Module::MicroMenu)
                        .placer_a_droite(sw, sh);
                }
            }
            if self.modules.get(Module::VieCaracteristiques).visible
                && !self.modules.get(Module::VieCaracteristiques).positionnee
            {
                let (sw, sh) = (m.size.width as f32, m.size.height as f32);
                self.modules
                    .get_mut(Module::VieCaracteristiques)
                    .placer_en_bas_centre(sw, sh);
            }
            if self.modules.get(Module::BarreSortsObjets).visible
                && !self.modules.get(Module::BarreSortsObjets).positionnee
            {
                let (sw, sh) = (m.size.width as f32, m.size.height as f32);
                let (vie_pos, vie_taille) = {
                    let v = self.modules.get(Module::VieCaracteristiques);
                    (v.position, v.taille)
                };
                self.modules
                    .get_mut(Module::BarreSortsObjets)
                    .placer_a_gauche_de(vie_pos, vie_taille, sw, sh);
            }
            if self.modules.get(Module::BarreSortsObjets2).visible
                && !self.modules.get(Module::BarreSortsObjets2).positionnee
            {
                let (sw, sh) = (m.size.width as f32, m.size.height as f32);
                let (vie_pos, vie_taille) = {
                    let v = self.modules.get(Module::VieCaracteristiques);
                    (v.position, v.taille)
                };
                self.modules
                    .get_mut(Module::BarreSortsObjets2)
                    .placer_a_droite_de(vie_pos, vie_taille, sw, sh);
            }
            if self.modules.get(Module::MiniCarte).visible
                && !self.modules.get(Module::MiniCarte).positionnee
            {
                let (sw, sh) = (m.size.width as f32, m.size.height as f32);
                self.modules
                    .get_mut(Module::MiniCarte)
                    .placer_en_bas_droite(sw, sh);
            }
            if self.modules.get(Module::Chat).visible && !self.modules.get(Module::Chat).positionnee
            {
                let (sw, sh) = (m.size.width as f32, m.size.height as f32);
                self.modules
                    .get_mut(Module::Chat)
                    .placer_en_bas_gauche(sw, sh);
            }
            if self.modules.get(Module::Emotes).visible
                && !self.modules.get(Module::Emotes).deplace
                && !self.modules.get(Module::Emotes).positionnee
            {
                let (sw, sh) = (m.size.width as f32, m.size.height as f32);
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
            if self.modules.get(Module::SuiviQuetes).visible
                && !self.modules.get(Module::SuiviQuetes).positionnee
            {
                let (sw, sh) = (m.size.width as f32, m.size.height as f32);
                self.modules
                    .get_mut(Module::SuiviQuetes)
                    .placer_a_gauche_200(sw, sh);
            }
            if self.modules.get(Module::Alterations).visible
                && !self.modules.get(Module::Alterations).positionnee
            {
                let (sw, sh) = (m.size.width as f32, m.size.height as f32);
                self.modules
                    .get_mut(Module::Alterations)
                    .placer_en_haut_centre(sw, sh);
            }
            if self.modules.get(Module::OrdreCombattants).visible
                && !self.modules.get(Module::OrdreCombattants).deplace
                && !self.modules.get(Module::OrdreCombattants).positionnee
            {
                let (sw, sh) = (m.size.width as f32, m.size.height as f32);
                self.modules
                    .get_mut(Module::OrdreCombattants)
                    .placer_en_haut_centre(sw, sh);
            }
            if self.modules.get(Module::FinDeTour).visible
                && !self.modules.get(Module::FinDeTour).deplace
                && !self.modules.get(Module::FinDeTour).positionnee
            {
                let (sw, sh) = (m.size.width as f32, m.size.height as f32);
                self.modules
                    .get_mut(Module::FinDeTour)
                    .placer_en_haut_centre(sw, sh);
            }
            if let Some((x, y, w, h)) = apercu_drag {
                m.ui_rect(x, y, w, h, [0.0, 0.0, 0.0, 0.35]);
            }
            for etat in self.modules.visibles_mut() {
                if self.mode_editeur && etat.module.est_panneau() {
                    continue;
                }
                etat.dessiner_cadre(m, self.mouse_pos);
                m.ui_mesure_debut();
                match etat.module {
                    Module::MicroMenu => {
                        App::dessiner_module_micro_menu(m, etat, self.mouse_pos);
                    }
                    Module::FicheHeros => {
                        App::dessiner_panneau_fiche(
                            m,
                            etat,
                            &self.sim.heros,
                            &self.modif_carac,
                            (self.champ_carac, &self.texte_champ),
                            &self.message_panneau,
                            (self.mouse_pos, curseur_visible),
                        );
                        // Taille fixe : la jauge d'expérience dépend de la largeur du panneau,
                        // une mesure automatique ferait grandir le panneau à chaque image.
                        etat.enregistrer_min_contenu(478.0, 454.0);
                    }
                    Module::VieCaracteristiques => {
                        App::dessiner_module_vie_caracteristiques(
                            m,
                            etat,
                            self.sim.mode,
                            &self.sim.heros,
                            &self.sim.partie,
                            self.mouse_pos,
                        );
                    }
                    Module::JaugesExperiences => {
                        App::dessiner_module_jauges_experience(
                            m,
                            etat,
                            &self.sim.heros,
                            self.mouse_pos,
                        );
                    }
                    Module::Sorts => {
                        App::dessiner_panneau_sorts(
                            m,
                            etat,
                            &self.sim.heros,
                            self.sorts_onglet,
                            &self.message_panneau,
                            self.mouse_pos,
                        );
                        let lignes = sorts_panneau_lignes;
                        etat.enregistrer_min_contenu(416.0, 60.0 + lignes as f32 * 38.0);
                        // Infobulle au survol dans le panneau Sorts.
                        if let Some(idx) = self
                            .sort_survole_panneau
                            .filter(|_| self.drag_sort.is_none())
                        {
                            let liste = &sorts_panneau_actifs_liste;
                            if idx < liste.len() {
                                let nom = liste[idx].clone();
                                if let Some(so) = Self::sort_par_nom(&self.sim.partie.sorts, &nom) {
                                    let (x0, y0) = etat.position;
                                    let entry_w = 120.0_f32;
                                    let entry_h = 34.0_f32;
                                    let gap = 4.0_f32;
                                    let cols = 3usize;
                                    let col = idx % cols;
                                    let row = idx / cols;
                                    let cx = x0 + 24.0 + col as f32 * (entry_w + gap);
                                    let cy = y0
                                        + etat.hauteur_barre()
                                        + 12.0
                                        + 40.0
                                        + row as f32 * (entry_h + gap);
                                    Self::dessiner_infobulle_sort(
                                        m,
                                        cx,
                                        cy,
                                        30.0_f32,
                                        &so.infobulle(),
                                    );
                                }
                            }
                        }
                    }
                    Module::Inventaire => {
                        App::dessiner_panneau_inventaire(
                            m,
                            etat,
                            &self.sim.heros,
                            &self.message_panneau,
                            self.mouse_pos,
                        );
                        etat.enregistrer_min_contenu(625.0, 675.0);
                        // Infobulle au survol d'un objet du sac ou équipé.
                        if self.drag_sort.is_none() {
                            let (x0, y0) = etat.position;
                            let cell = 45.0_f32;
                            let gap = 4.0_f32;
                            let cols = 5usize;
                            if let Some(idx) = self.objet_survole
                                && let Some(objet) = self.sim.heros.inventaire.get(idx)
                            {
                                let cx = x0 + 360.0 + (idx % cols) as f32 * (cell + gap);
                                let cy = y0 + 70.0 + (idx / cols) as f32 * (cell + gap);
                                Self::dessiner_infobulle_objet(m, cx, cy, cell, &objet.infobulle());
                            }
                            if let Some(empl) = self.equipement_survole
                                && let Some(objet) = self.sim.heros.equipement.lire(empl)
                                && let Some((_, sx, sy)) = App::positions_slots_equipement(x0, y0)
                                    .into_iter()
                                    .find(|(e, _, _)| *e == empl)
                            {
                                Self::dessiner_infobulle_objet(
                                    m,
                                    sx,
                                    sy,
                                    45.0_f32,
                                    &objet.infobulle(),
                                );
                            }
                        }
                    }
                    Module::SuiviQuetes => {
                        App::dessiner_module_suivi_quetes(m, etat);
                    }
                    Module::MiniCarte => {
                        App::dessiner_module_mini_carte(m, etat, &self.sim.pos_joueur);
                    }
                    Module::Emotes => {
                        App::dessiner_module_emotes(m, etat, self.mouse_pos);
                    }
                    Module::Chat => {
                        App::dessiner_module_chat(
                            m,
                            etat,
                            (
                                &self.sim.chat_messages,
                                &self.sim.chat_canaux_actifs,
                                &self.sim.chat_notif,
                                &self.sim.chat_texte_saisi,
                                self.sim.chat_saisie_active,
                                self.chat_auto_scroll,
                            ),
                            (
                                &mut self.chat_scroll,
                                &mut self.chat_msg_top,
                                &mut self.chat_msg_h,
                                &mut self.chat_max_scroll,
                                &mut self.chat_track_x,
                                &mut self.chat_track_y,
                                &mut self.chat_track_h,
                            ),
                            self.mouse_pos,
                            curseur_visible,
                        );
                    }

                    Module::BarreSortsObjets => {
                        App::dessiner_module_barre_sorts(
                            m,
                            etat,
                            (&self.barre_sorts, &self.barre_sorts2, &self.barre_sorts3),
                            (
                                &self.sim.heros,
                                &self.sim.partie,
                                self.drag_sort.as_ref(),
                                self.sort_survole,
                            ),
                            self.mouse_pos,
                            0,
                        );
                    }
                    Module::BarreSortsObjets2 => {
                        App::dessiner_module_barre_sorts(
                            m,
                            etat,
                            (&self.barre_sorts4, &self.barre_sorts5, &self.barre_sorts6),
                            (
                                &self.sim.heros,
                                &self.sim.partie,
                                self.drag_sort.as_ref(),
                                self.sort_survole,
                            ),
                            self.mouse_pos,
                            3,
                        );
                    }

                    Module::Groupe => {
                        App::dessiner_module_groupe(m, etat);
                    }
                    Module::Alterations => {
                        App::dessiner_module_alterations(m, etat);
                    }
                    Module::OrdreCombattants => {
                        App::dessiner_module_ordre_combattants(m, etat, &self.sim.partie);
                    }
                    Module::FinDeTour => {
                        App::dessiner_module_fin_de_tour(m, etat, &self.sim.partie, self.mouse_pos);
                    }
                    Module::Quetes
                    | Module::Metiers
                    | Module::Succes
                    | Module::Encyclopedie
                    | Module::Contacts
                    | Module::Guilde
                    | Module::Boutique
                    | Module::Cosmetiques => {
                        App::dessiner_module_panneau_generique(m, etat);
                    }
                }
                // Taille minimale automatique : boîte englobante du
                // contenu dessiné, avec la même marge de chaque côté.
                if etat.min_contenu_auto() {
                    if let Some((min_x, min_y, max_x, max_y)) = m.ui_mesure_fin() {
                        let (x0, y0) = etat.position;
                        let ox = x0 + etat.largeur_barre_gauche();
                        let oy = y0
                            + if etat.barre_a_gauche() {
                                0.0
                            } else {
                                etat.hauteur_barre()
                            };
                        let gauche = (min_x - ox).max(0.0);
                        let haut = (min_y - oy).max(0.0);
                        let droite = max_x - ox;
                        let bas = max_y - oy;
                        if droite > 0.0 && bas > 0.0 {
                            etat.enregistrer_min_contenu(
                                (droite + gauche).max(10.0),
                                (bas + haut).max(10.0),
                            );
                        }
                    }
                } else {
                    m.ui_mesure_fin();
                }
            }
            // Menu d'options d'un module (par-dessus tout).
            if let Some(module) = self.modules.menu_options_ouvert() {
                let (sw, sh) = (m.size.width as f32, m.size.height as f32);
                let (mx, my, mw, mh) = self.modules.rect_menu_options(module, sw, sh);
                m.ui_rect(mx, my, mw, mh, [0.12, 0.12, 0.18, 0.98]);
                let extra = ModulesHud::extra_menu_options(module);
                if module == Module::VieCaracteristiques {
                    let pct = self.modules.get(module).taille_badges;
                    let label = format!("Taille badges : {} %", pct.round() as i32);
                    m.ui_text(mx + 10.0, my + 8.0, &label, 13.0, [1.0, 1.0, 1.0, 1.0]);
                    let (tx, ty, tw, th) = ModulesHud::rect_curseur_taille_badges((mx, my, mw, mh));
                    m.ui_rect(tx, ty, tw, th, [0.25, 0.25, 0.35, 1.0]);
                    let ratio = ((pct - TAILLE_BADGES_MIN)
                        / (TAILLE_BADGES_MAX - TAILLE_BADGES_MIN))
                        .clamp(0.0, 1.0);
                    m.ui_rect(tx, ty, tw * ratio, th, [0.35, 0.55, 0.95, 1.0]);
                    let kx = tx + tw * ratio;
                    let ky = ty + th / 2.0;
                    m.ui_rect(kx - 4.0, ky - 8.0, 8.0, 16.0, [1.0, 1.0, 1.0, 1.0]);
                }
                let items = self.modules.get(module).options_menu();
                let item_h = 24.0;
                let (sx, sy) = self.mouse_pos;
                for (i, (_, label)) in items.iter().enumerate() {
                    let iy = my + 4.0 + extra + i as f32 * item_h;
                    let survole = sx >= mx && sx <= mx + mw && sy >= iy && sy <= iy + item_h;
                    if survole {
                        m.ui_rect(
                            mx + 2.0,
                            iy,
                            mw - 4.0,
                            item_h - 2.0,
                            [0.24, 0.26, 0.4, 0.95],
                        );
                    }
                    m.ui_text(
                        mx + 8.0,
                        iy + m.ui_decalage_vertical(14.0, item_h),
                        label,
                        13.0,
                        [1.0, 1.0, 1.0, 1.0],
                    );
                }
            }
            // Boutons fixes des modules, en haut à droite.
            let (mx, my) = self.mouse_pos;
            let boutons_fixes = self.modules.boutons_fixes(m.size.width as f32);
            let mut survole_fixe: Option<mon_jeu_dragon::modules::Module> = None;
            for (module, bouton, actif) in &boutons_fixes {
                let survol = bouton.contient(mx, my)
                    && !self.options_ouvert
                    && !self.menu_principal_ouvert
                    && self.modules.sous(mx, my).is_none();
                bouton.dessiner_etat(m, *actif, survol);
                if survol {
                    survole_fixe = Some(*module);
                }
            }
            if let Some(module) = survole_fixe
                && !self.options_ouvert
                && !self.menu_principal_ouvert
                && self.modules.sous(mx, my).is_none()
            {
                let texte = module.description_bouton();
                if !texte.is_empty() {
                    Self::dessiner_infobulle_survol(m, mx, my, texte);
                }
            }
            // Bouton carré d'affichage/masquage des boutons des modules.
            let sq_x = m.size.width as f32 - 5.0 - 150.0 - 6.0 - 30.0;
            let sq_y = 5.0f32;
            let sq_w = 30.0f32;
            let sq_h = 30.0f32;
            let survol_sq = mx >= sq_x
                && mx <= sq_x + sq_w
                && my >= sq_y
                && my <= sq_y + sq_h
                && !self.options_ouvert
                && !self.menu_principal_ouvert
                && self.modules.sous(mx, my).is_none();
            let fond_sq = if survol_sq {
                [0.26, 0.3, 0.52, 0.95]
            } else {
                [0.18, 0.18, 0.28, 0.95]
            };
            m.ui_rect(sq_x, sq_y, sq_w, sq_h, fond_sq);
            let sym = if self.modules.boutons_modules_visibles() {
                "-"
            } else {
                "+"
            };
            let tw_sym = m.ui_text_largeur(sym, 16.0);
            m.ui_text(
                sq_x + (sq_w - tw_sym) / 2.0,
                sq_y + m.ui_decalage_vertical(16.0, sq_h),
                sym,
                16.0,
                [1.0, 1.0, 1.0, 1.0],
            );
            if survol_sq
                && !self.options_ouvert
                && !self.menu_principal_ouvert
                && self.modules.sous(mx, my).is_none()
            {
                Self::dessiner_infobulle_survol(
                    m,
                    mx,
                    my,
                    "Afficher ou masquer les boutons des modules",
                );
            }
            // Bouton Menu Principal en haut à droite.
            let sw = m.size.width as f32;
            let sh = m.size.height as f32;
            let btn_w = 150.0f32;
            let btn_h = 30.0f32;
            let bx = sw - btn_w - 5.0;
            let by = 5.0f32;
            let survol_menu = mx >= bx
                && mx <= bx + btn_w
                && my >= by
                && my <= by + btn_h
                && !self.options_ouvert
                && !self.menu_principal_ouvert
                && self.modules.sous(mx, my).is_none();
            let fond_menu = if survol_menu {
                [0.26, 0.3, 0.52, 0.95]
            } else {
                [0.18, 0.18, 0.28, 0.95]
            };
            m.ui_rect(bx, by, btn_w, btn_h, fond_menu);
            if survol_menu
                && !self.options_ouvert
                && !self.menu_principal_ouvert
                && self.modules.sous(mx, my).is_none()
            {
                Self::dessiner_infobulle_survol(m, mx, my, "Ouvrir le menu principal");
            }
            let tw = m.ui_text_largeur("Menu Principal", 14.0);
            m.ui_text(
                bx + (btn_w - tw) / 2.0,
                by + m.ui_decalage_vertical(14.0, btn_h),
                "Menu Principal",
                14.0,
                [1.0, 1.0, 1.0, 1.0],
            );
            // Overlay du menu principal.
            if self.menu_principal_ouvert {
                m.ui_rect(0.0, 0.0, sw, sh, [0.0, 0.0, 0.0, 0.55]);
                let pw = 300.0f32;
                let bth = 40.0f32;
                let gap = 8.0f32;
                let labels = [
                    "Changer de personnage",
                    "Changer de serveur",
                    "Options",
                    "Quitter Lithoria",
                    "Revenir au jeu",
                ];
                let n = labels.len() as f32;
                let ph = n * bth + (n - 1.0) * gap + 20.0;
                let px = (sw - pw) / 2.0;
                let py = (sh - ph) / 2.0;
                m.ui_rect(px, py, pw, ph, [0.12, 0.12, 0.18, 0.98]);
                for (i, label) in labels.iter().enumerate() {
                    let byb = py + 10.0 + i as f32 * (bth + gap);
                    let survole =
                        mx >= px + 10.0 && mx <= px + pw - 10.0 && my >= byb && my <= byb + bth;
                    let fond_bouton = if survole {
                        [0.3, 0.34, 0.52, 1.0]
                    } else {
                        [0.22, 0.22, 0.32, 1.0]
                    };
                    m.ui_rect(px + 10.0, byb, pw - 20.0, bth, fond_bouton);
                    let twl = m.ui_text_largeur(label, 16.0);
                    m.ui_text(
                        px + 10.0 + (pw - 20.0 - twl) / 2.0,
                        byb + m.ui_decalage_vertical(16.0, bth),
                        label,
                        16.0,
                        [1.0, 1.0, 1.0, 1.0],
                    );
                }
                // Numéro de version au-dessus du dernier bouton.
                let version = env!("CARGO_PKG_VERSION");
                let vtext = format!("v{}", version);
                let twv = m.ui_text_largeur(&vtext, 10.0);
                let last_by = py + 10.0 + (labels.len() as f32 - 1.0) * (bth + gap);
                m.ui_text(
                    px + (pw - twv) / 2.0,
                    last_by + bth - 2.0,
                    &vtext,
                    10.0,
                    [0.7, 0.7, 0.7, 1.0],
                );
            }
            // Fenêtre Options.
            if self.options_ouvert {
                m.ui_rect(0.0, 0.0, sw, sh, [0.0, 0.0, 0.0, 0.55]);
                let pw = 520.0f32;
                let ph = 760.0f32;
                let px = (sw - pw) / 2.0;
                let py = (sh - ph) / 2.0;
                m.ui_rect(px, py, pw, ph, [0.12, 0.12, 0.18, 0.98]);
                // Titre.
                m.ui_rect(px, py, pw, 32.0, [0.18, 0.18, 0.28, 1.0]);
                let twt = m.ui_text_largeur("Options", 16.0);
                m.ui_text(
                    px + (pw - twt) / 2.0,
                    py + m.ui_decalage_vertical(16.0, 32.0),
                    "Options",
                    16.0,
                    [1.0, 1.0, 1.0, 1.0],
                );
                // Onglets.
                let tab_y = py + 40.0;
                let tab_h = 28.0f32;
                let tab_w = (pw - 20.0) / 2.0;
                let onglets = ["Général", "Raccourcis"];
                for (i, onglet) in onglets.iter().enumerate() {
                    let tx = px + 10.0 + i as f32 * tab_w;
                    let actif = self.options_onglet == i;
                    let (mmx, mmy) = self.mouse_pos;
                    let survole =
                        mmx >= tx && mmx <= tx + tab_w && mmy >= tab_y && mmy <= tab_y + tab_h;
                    let bg = if actif {
                        if survole {
                            [0.35, 0.35, 0.52, 1.0]
                        } else {
                            [0.28, 0.28, 0.42, 1.0]
                        }
                    } else if survole {
                        [0.28, 0.28, 0.40, 1.0]
                    } else {
                        [0.20, 0.20, 0.30, 1.0]
                    };
                    m.ui_rect(tx, tab_y, tab_w, tab_h, bg);
                    let tw = m.ui_text_largeur(onglet, 14.0);
                    m.ui_text(
                        tx + (tab_w - tw) / 2.0,
                        tab_y + m.ui_decalage_vertical(14.0, tab_h),
                        onglet,
                        14.0,
                        [1.0, 1.0, 1.0, 1.0],
                    );
                }
                // Catégories.
                let cats_general = ["Jeu", "Interface", "Affichage", "Son"];
                let cats_raccourcis = [
                    "Générale",
                    "Menus",
                    "Infobulle",
                    "Discussion",
                    "Options",
                    "Combat",
                    "Barre de raccourcis rapide",
                    "Divers",
                ];
                let cats: &[&str] = if self.options_onglet == 0 {
                    &cats_general
                } else {
                    &cats_raccourcis
                };
                // Zone de contenu défilable.
                let content_top = tab_y + tab_h + 8.0;
                let content_bottom = py + ph - 32.0 - 16.0 - 8.0;
                let visible_h = content_bottom - content_top;
                // Premier passage : calcul de la hauteur totale du contenu.
                let total_h = {
                    let mut cy = 0.0f32;
                    for (idx, c) in cats.iter().enumerate() {
                        cy += 30.0; // en-tête de catégorie
                        let ouvert = if self.options_onglet == 0 {
                            self.options_cat_general[idx]
                        } else {
                            self.options_cat_raccourcis[idx]
                        };
                        if ouvert && self.options_onglet == 0 && *c == "Jeu" {
                            for _ in 0..7usize {
                                cy += 28.0;
                            }
                        }
                        if ouvert && self.options_onglet == 1 && *c == "Menus" {
                            for _ in 0..2usize {
                                cy += 28.0;
                            }
                            cy += 6.0;
                        }
                        if ouvert && self.options_onglet == 1 && *c == "Combat" {
                            for _ in 0..2usize {
                                cy += 28.0;
                            }
                            cy += 6.0;
                        }
                        if ouvert && self.options_onglet == 1 && *c == "Barre de raccourcis rapide"
                        {
                            for ligne in 0..6usize {
                                for _ in 0..12usize {
                                    cy += 28.0;
                                }
                                // Ligne vide de séparation après les lignes 3, 4, 5 et 6,
                                // comme dans le passage de dessin.
                                if ligne >= 2 {
                                    cy += 28.0;
                                }
                            }
                            cy += 6.0;
                        }
                        if ouvert && self.options_onglet == 1 && *c == "Options" {
                            for _ in 0..2usize {
                                cy += 28.0;
                            }
                            cy += 6.0;
                        }
                    }
                    cy
                };
                self.options_contenu_hauteur = total_h;
                // Clamp du défilement.
                let max_scroll = (total_h - visible_h).max(0.0);
                if self.options_scroll < 0.0 {
                    self.options_scroll = 0.0;
                }
                if self.options_scroll > max_scroll {
                    self.options_scroll = max_scroll;
                }
                let scroll = self.options_scroll;
                // Second passage : dessin avec décalage de défilement.
                // Découpage du contenu à la zone visible (comme le chat) : rien ne déborde.
                m.ui_clip(px, content_top, pw, visible_h);
                let mut cy = content_top - scroll;
                for (idx, c) in cats.iter().enumerate() {
                    // En-tête de catégorie.
                    let header_y = cy;
                    if header_y + 24.0 > content_top && header_y < content_bottom {
                        let (mmx, mmy) = self.mouse_pos;
                        let survole = mmx >= px + 16.0
                            && mmx <= px + pw - 16.0
                            && mmy >= header_y
                            && mmy <= header_y + 24.0;
                        let fond_cat = if survole {
                            [0.25, 0.25, 0.36, 0.95]
                        } else {
                            [0.18, 0.18, 0.26, 0.9]
                        };
                        m.ui_rect(px + 16.0, header_y, pw - 32.0, 24.0, fond_cat);
                        let twc = m.ui_text_largeur(c, 13.0);
                        m.ui_text(
                            px + 24.0,
                            header_y + m.ui_decalage_vertical(13.0, 24.0),
                            c,
                            13.0,
                            [0.9, 0.9, 0.95, 1.0],
                        );
                        let _ = twc;
                        // Indicateur d'expansion.
                        let ouvert = if self.options_onglet == 0 {
                            self.options_cat_general[idx]
                        } else {
                            self.options_cat_raccourcis[idx]
                        };
                        let ind = if ouvert { "v" } else { ">" };
                        m.ui_text(
                            px + pw - 40.0,
                            header_y + m.ui_decalage_vertical(13.0, 24.0),
                            ind,
                            13.0,
                            [0.9, 0.9, 0.95, 1.0],
                        );
                    }
                    cy += 30.0;
                    // Champs des emplacements si catégorie ouverte.
                    let ouvert = if self.options_onglet == 0 {
                        self.options_cat_general[idx]
                    } else {
                        self.options_cat_raccourcis[idx]
                    };
                    if ouvert && self.options_onglet == 0 && *c == "Jeu" {
                        // Zoom molette : activation.
                        {
                            let row_y = cy;
                            if row_y + 24.0 > content_top && row_y < content_bottom {
                                m.ui_text(
                                    px + 24.0,
                                    row_y + 4.0,
                                    "Zoom molette activé",
                                    13.0,
                                    [0.9, 0.9, 0.95, 1.0],
                                );
                                let val = if self.zoom_molette_actif {
                                    "Oui"
                                } else {
                                    "Non"
                                };
                                m.ui_rect(
                                    px + 200.0,
                                    row_y,
                                    pw - 232.0,
                                    24.0,
                                    [0.22, 0.22, 0.32, 0.95],
                                );
                                m.ui_text(px + 208.0, row_y + 4.0, val, 13.0, [1.0, 1.0, 1.0, 1.0]);
                            }
                            cy += 28.0;
                        }
                        // Zoom molette : sensibilité.
                        {
                            let row_y = cy;
                            if row_y + 24.0 > content_top && row_y < content_bottom {
                                m.ui_text(
                                    px + 24.0,
                                    row_y + 4.0,
                                    "Sensibilité zoom",
                                    13.0,
                                    [0.9, 0.9, 0.95, 1.0],
                                );
                                let track_x = px + 200.0;
                                let track_w = pw - 272.0;
                                let track_y = row_y + 11.0;
                                let track_h = 6.0;
                                m.ui_rect(
                                    track_x,
                                    track_y,
                                    track_w,
                                    track_h,
                                    [0.25, 0.25, 0.35, 1.0],
                                );
                                let sens = self.zoom_molette_sensibilite;
                                let ratio = ((sens - 0.5) / 1.5).clamp(0.0, 1.0);
                                m.ui_rect(
                                    track_x,
                                    track_y,
                                    track_w * ratio,
                                    track_h,
                                    [0.35, 0.55, 0.95, 1.0],
                                );
                                let kx = track_x + track_w * ratio;
                                let ky = track_y + track_h / 2.0;
                                m.ui_rect(kx - 4.0, ky - 8.0, 8.0, 16.0, [1.0, 1.0, 1.0, 1.0]);
                                let val = format!("{:.1}x", sens);
                                m.ui_text(
                                    px + pw - 52.0,
                                    row_y + 4.0,
                                    &val,
                                    13.0,
                                    [1.0, 1.0, 1.0, 1.0],
                                );
                            }
                            cy += 28.0;
                        }
                        // Rotation caméra : activation.
                        {
                            let row_y = cy;
                            if row_y + 24.0 > content_top && row_y < content_bottom {
                                m.ui_text(
                                    px + 24.0,
                                    row_y + 4.0,
                                    "Rotation caméra activée",
                                    13.0,
                                    [0.9, 0.9, 0.95, 1.0],
                                );
                                let val = if self.rotation_camera_active {
                                    "Oui"
                                } else {
                                    "Non"
                                };
                                m.ui_rect(
                                    px + 200.0,
                                    row_y,
                                    pw - 232.0,
                                    24.0,
                                    [0.22, 0.22, 0.32, 0.95],
                                );
                                m.ui_text(px + 208.0, row_y + 4.0, val, 13.0, [1.0, 1.0, 1.0, 1.0]);
                            }
                            cy += 28.0;
                        }
                        // Rotation : clic droit maintenu.
                        {
                            let row_y = cy;
                            if row_y + 24.0 > content_top && row_y < content_bottom {
                                m.ui_text(
                                    px + 24.0,
                                    row_y + 4.0,
                                    "Rotation par clic droit",
                                    13.0,
                                    [0.9, 0.9, 0.95, 1.0],
                                );
                                let val = if self.rotation_camera_clic_droit {
                                    "Oui"
                                } else {
                                    "Non"
                                };
                                m.ui_rect(
                                    px + 200.0,
                                    row_y,
                                    pw - 232.0,
                                    24.0,
                                    [0.22, 0.22, 0.32, 0.95],
                                );
                                m.ui_text(px + 208.0, row_y + 4.0, val, 13.0, [1.0, 1.0, 1.0, 1.0]);
                            }
                            cy += 28.0;
                        }
                        // Rotation : sensibilité.
                        {
                            let row_y = cy;
                            if row_y + 24.0 > content_top && row_y < content_bottom {
                                m.ui_text(
                                    px + 24.0,
                                    row_y + 4.0,
                                    "Sensibilité rotation",
                                    13.0,
                                    [0.9, 0.9, 0.95, 1.0],
                                );
                                let track_x = px + 200.0;
                                let track_w = pw - 272.0;
                                let track_y = row_y + 11.0;
                                let track_h = 6.0;
                                m.ui_rect(
                                    track_x,
                                    track_y,
                                    track_w,
                                    track_h,
                                    [0.25, 0.25, 0.35, 1.0],
                                );
                                let sens = self.rotation_camera_sensibilite;
                                let ratio = ((sens - 0.5) / 1.5).clamp(0.0, 1.0);
                                m.ui_rect(
                                    track_x,
                                    track_y,
                                    track_w * ratio,
                                    track_h,
                                    [0.35, 0.55, 0.95, 1.0],
                                );
                                let kx = track_x + track_w * ratio;
                                let ky = track_y + track_h / 2.0;
                                m.ui_rect(kx - 4.0, ky - 8.0, 8.0, 16.0, [1.0, 1.0, 1.0, 1.0]);
                                let val = format!("{:.1}x", sens);
                                m.ui_text(
                                    px + pw - 52.0,
                                    row_y + 4.0,
                                    &val,
                                    13.0,
                                    [1.0, 1.0, 1.0, 1.0],
                                );
                            }
                            cy += 28.0;
                        }
                        // Rotation : inversion.
                        {
                            let row_y = cy;
                            if row_y + 24.0 > content_top && row_y < content_bottom {
                                m.ui_text(
                                    px + 24.0,
                                    row_y + 4.0,
                                    "Inverser rotation",
                                    13.0,
                                    [0.9, 0.9, 0.95, 1.0],
                                );
                                let val = if self.rotation_camera_inversee {
                                    "Oui"
                                } else {
                                    "Non"
                                };
                                m.ui_rect(
                                    px + 200.0,
                                    row_y,
                                    pw - 232.0,
                                    24.0,
                                    [0.22, 0.22, 0.32, 0.95],
                                );
                                m.ui_text(px + 208.0, row_y + 4.0, val, 13.0, [1.0, 1.0, 1.0, 1.0]);
                            }
                            cy += 28.0;
                        }
                        // Réinitialisation.
                        {
                            let row_y = cy;
                            if row_y + 24.0 > content_top && row_y < content_bottom {
                                let (mmx, mmy) = self.mouse_pos;
                                let survol = mmx >= px + 24.0
                                    && mmx <= px + pw - 24.0
                                    && mmy >= row_y
                                    && mmy <= row_y + 24.0;
                                let bg = if survol {
                                    [0.35, 0.35, 0.52, 1.0]
                                } else {
                                    [0.22, 0.22, 0.32, 0.95]
                                };
                                m.ui_rect(px + 24.0, row_y, pw - 48.0, 24.0, bg);
                                m.ui_text(
                                    px + 32.0,
                                    row_y + 4.0,
                                    "Réinitialiser les options caméra/zoom",
                                    13.0,
                                    [1.0, 1.0, 1.0, 1.0],
                                );
                            }
                            cy += 28.0;
                        }
                    }
                    if ouvert && self.options_onglet == 1 && *c == "Menus" {
                        // Champ Ouvrir Inventaire.
                        {
                            let row_y = cy;
                            if row_y + 24.0 > content_top && row_y < content_bottom {
                                m.ui_text(
                                    px + 24.0,
                                    row_y + 4.0,
                                    "Ouvrir Inventaire",
                                    13.0,
                                    [0.9, 0.9, 0.95, 1.0],
                                );
                                let survole_champ = self.mouse_pos.0 >= px + 200.0
                                    && self.mouse_pos.0 <= px + 200.0 + (pw - 272.0)
                                    && self.mouse_pos.1 >= row_y
                                    && self.mouse_pos.1 <= row_y + 24.0;
                                let champ_actif = self.options_raccourci_actif == Some(15);
                                let field_color = Self::couleur_champ(champ_actif, survole_champ);
                                if champ_actif {
                                    m.ui_rect(
                                        px + 198.0,
                                        row_y - 2.0,
                                        pw - 212.0,
                                        28.0,
                                        [0.18, 0.18, 0.34, 0.98],
                                    );
                                }
                                m.ui_rect(px + 200.0, row_y, pw - 272.0, 24.0, field_color);
                                let texte = if champ_actif {
                                    self.options_texte_raccourci.as_str()
                                } else {
                                    self.options_raccourci_ouvrir_inventaire.as_str()
                                };
                                let mut affiche = if texte.is_empty() {
                                    "...".to_string()
                                } else {
                                    texte.to_string()
                                };
                                if champ_actif && curseur_visible {
                                    affiche.push('|');
                                }
                                m.ui_text(
                                    px + 208.0,
                                    row_y + 4.0,
                                    &affiche,
                                    13.0,
                                    [1.0, 1.0, 1.0, 1.0],
                                );
                                // Boutons : remettre par défaut / supprimer.
                                let b1x = px + pw - 68.0;
                                let b2x = px + pw - 40.0;
                                let (mmx, mmy) = self.mouse_pos;
                                let survol_b1 = mmx >= b1x
                                    && mmx <= b1x + 24.0
                                    && mmy >= row_y
                                    && mmy <= row_y + 24.0;
                                let survol_b2 = mmx >= b2x
                                    && mmx <= b2x + 24.0
                                    && mmy >= row_y
                                    && mmy <= row_y + 24.0;
                                let fond_b1 = if survol_b1 {
                                    [0.3, 0.34, 0.52, 1.0]
                                } else {
                                    [0.22, 0.22, 0.32, 0.95]
                                };
                                let fond_b2 = if survol_b2 {
                                    [0.45, 0.25, 0.25, 1.0]
                                } else {
                                    [0.28, 0.15, 0.15, 0.95]
                                };
                                m.ui_rect(b1x, row_y, 24.0, 24.0, fond_b1);
                                m.ui_rect(b2x, row_y, 24.0, 24.0, fond_b2);
                                m.ui_text(b1x + 7.0, row_y + 4.0, "R", 13.0, [1.0, 1.0, 1.0, 1.0]);
                                m.ui_text(b2x + 7.0, row_y + 4.0, "X", 13.0, [1.0, 1.0, 1.0, 1.0]);
                                if survol_b1 {
                                    Self::dessiner_infobulle_survol(
                                        m,
                                        mmx,
                                        mmy,
                                        "Mettre le raccourci par défaut",
                                    );
                                }
                                if survol_b2 {
                                    Self::dessiner_infobulle_survol(
                                        m,
                                        mmx,
                                        mmy,
                                        "Supprimer le raccourci",
                                    );
                                }
                            }
                            cy += 28.0;
                        }
                        // Champ Fiche Caractéristiques.
                        {
                            let row_y = cy;
                            if row_y + 24.0 > content_top && row_y < content_bottom {
                                m.ui_text(
                                    px + 24.0,
                                    row_y + 4.0,
                                    "Fiche Caractéristiques",
                                    13.0,
                                    [0.9, 0.9, 0.95, 1.0],
                                );
                                let survole_champ = self.mouse_pos.0 >= px + 200.0
                                    && self.mouse_pos.0 <= px + 200.0 + (pw - 272.0)
                                    && self.mouse_pos.1 >= row_y
                                    && self.mouse_pos.1 <= row_y + 24.0;
                                let champ_actif = self.options_raccourci_actif == Some(14);
                                let field_color = Self::couleur_champ(champ_actif, survole_champ);
                                if champ_actif {
                                    m.ui_rect(
                                        px + 198.0,
                                        row_y - 2.0,
                                        pw - 212.0,
                                        28.0,
                                        [0.18, 0.18, 0.34, 0.98],
                                    );
                                }
                                m.ui_rect(px + 200.0, row_y, pw - 272.0, 24.0, field_color);
                                let texte = if champ_actif {
                                    self.options_texte_raccourci.as_str()
                                } else {
                                    self.options_raccourci_fiche_carac.as_str()
                                };
                                let mut affiche = if texte.is_empty() {
                                    "...".to_string()
                                } else {
                                    texte.to_string()
                                };
                                if champ_actif && curseur_visible {
                                    affiche.push('|');
                                }
                                m.ui_text(
                                    px + 208.0,
                                    row_y + 4.0,
                                    &affiche,
                                    13.0,
                                    [1.0, 1.0, 1.0, 1.0],
                                );
                                // Boutons : remettre par défaut / supprimer.
                                let b1x = px + pw - 68.0;
                                let b2x = px + pw - 40.0;
                                let (mmx, mmy) = self.mouse_pos;
                                let survol_b1 = mmx >= b1x
                                    && mmx <= b1x + 24.0
                                    && mmy >= row_y
                                    && mmy <= row_y + 24.0;
                                let survol_b2 = mmx >= b2x
                                    && mmx <= b2x + 24.0
                                    && mmy >= row_y
                                    && mmy <= row_y + 24.0;
                                let fond_b1 = if survol_b1 {
                                    [0.3, 0.34, 0.52, 1.0]
                                } else {
                                    [0.22, 0.22, 0.32, 0.95]
                                };
                                let fond_b2 = if survol_b2 {
                                    [0.45, 0.25, 0.25, 1.0]
                                } else {
                                    [0.28, 0.15, 0.15, 0.95]
                                };
                                m.ui_rect(b1x, row_y, 24.0, 24.0, fond_b1);
                                m.ui_rect(b2x, row_y, 24.0, 24.0, fond_b2);
                                m.ui_text(b1x + 7.0, row_y + 4.0, "R", 13.0, [1.0, 1.0, 1.0, 1.0]);
                                m.ui_text(b2x + 7.0, row_y + 4.0, "X", 13.0, [1.0, 1.0, 1.0, 1.0]);
                                if survol_b1 {
                                    Self::dessiner_infobulle_survol(
                                        m,
                                        mmx,
                                        mmy,
                                        "Mettre le raccourci par défaut",
                                    );
                                }
                                if survol_b2 {
                                    Self::dessiner_infobulle_survol(
                                        m,
                                        mmx,
                                        mmy,
                                        "Supprimer le raccourci",
                                    );
                                }
                            }
                            cy += 28.0;
                        }
                        cy += 6.0;
                    }
                    if ouvert && self.options_onglet == 1 && *c == "Combat" {
                        // Champ Fin de tour.
                        {
                            let row_y = cy;
                            if row_y + 24.0 > content_top && row_y < content_bottom {
                                m.ui_text(
                                    px + 24.0,
                                    row_y + 4.0,
                                    "Fin de tour",
                                    13.0,
                                    [0.9, 0.9, 0.95, 1.0],
                                );
                                let survole_champ = self.mouse_pos.0 >= px + 200.0
                                    && self.mouse_pos.0 <= px + 200.0 + (pw - 272.0)
                                    && self.mouse_pos.1 >= row_y
                                    && self.mouse_pos.1 <= row_y + 24.0;
                                let champ_actif = self.options_raccourci_actif == Some(13);
                                let field_color = Self::couleur_champ(champ_actif, survole_champ);
                                if champ_actif {
                                    m.ui_rect(
                                        px + 198.0,
                                        row_y - 2.0,
                                        pw - 212.0,
                                        28.0,
                                        [0.18, 0.18, 0.34, 0.98],
                                    );
                                }
                                m.ui_rect(px + 200.0, row_y, pw - 272.0, 24.0, field_color);
                                let texte = if champ_actif {
                                    self.options_texte_raccourci.as_str()
                                } else {
                                    self.options_raccourci_fin_de_tour.as_str()
                                };
                                let mut affiche = if texte.is_empty() {
                                    "...".to_string()
                                } else {
                                    texte.to_string()
                                };
                                if champ_actif && curseur_visible {
                                    affiche.push('|');
                                }
                                m.ui_text(
                                    px + 208.0,
                                    row_y + 4.0,
                                    &affiche,
                                    13.0,
                                    [1.0, 1.0, 1.0, 1.0],
                                );
                                // Boutons : remettre par défaut / supprimer.
                                let b1x = px + pw - 68.0;
                                let b2x = px + pw - 40.0;
                                let (mmx, mmy) = self.mouse_pos;
                                let survol_b1 = mmx >= b1x
                                    && mmx <= b1x + 24.0
                                    && mmy >= row_y
                                    && mmy <= row_y + 24.0;
                                let survol_b2 = mmx >= b2x
                                    && mmx <= b2x + 24.0
                                    && mmy >= row_y
                                    && mmy <= row_y + 24.0;
                                let fond_b1 = if survol_b1 {
                                    [0.3, 0.34, 0.52, 1.0]
                                } else {
                                    [0.22, 0.22, 0.32, 0.95]
                                };
                                let fond_b2 = if survol_b2 {
                                    [0.45, 0.25, 0.25, 1.0]
                                } else {
                                    [0.28, 0.15, 0.15, 0.95]
                                };
                                m.ui_rect(b1x, row_y, 24.0, 24.0, fond_b1);
                                m.ui_rect(b2x, row_y, 24.0, 24.0, fond_b2);
                                m.ui_text(b1x + 7.0, row_y + 4.0, "R", 13.0, [1.0, 1.0, 1.0, 1.0]);
                                m.ui_text(b2x + 7.0, row_y + 4.0, "X", 13.0, [1.0, 1.0, 1.0, 1.0]);
                                if survol_b1 {
                                    Self::dessiner_infobulle_survol(
                                        m,
                                        mmx,
                                        mmy,
                                        "Mettre le raccourci par défaut",
                                    );
                                }
                                if survol_b2 {
                                    Self::dessiner_infobulle_survol(
                                        m,
                                        mmx,
                                        mmy,
                                        "Supprimer le raccourci",
                                    );
                                }
                            }
                            cy += 28.0;
                        }
                        // Champ Corps à corps.
                        {
                            let row_y = cy;
                            if row_y + 24.0 > content_top && row_y < content_bottom {
                                m.ui_text(
                                    px + 24.0,
                                    row_y + 4.0,
                                    "Corps à corps",
                                    13.0,
                                    [0.9, 0.9, 0.95, 1.0],
                                );
                                let survole_champ = self.mouse_pos.0 >= px + 200.0
                                    && self.mouse_pos.0 <= px + 200.0 + (pw - 272.0)
                                    && self.mouse_pos.1 >= row_y
                                    && self.mouse_pos.1 <= row_y + 24.0;
                                let champ_actif = self.options_raccourci_actif == Some(12);
                                let field_color = Self::couleur_champ(champ_actif, survole_champ);
                                if champ_actif {
                                    m.ui_rect(
                                        px + 198.0,
                                        row_y - 2.0,
                                        pw - 212.0,
                                        28.0,
                                        [0.18, 0.18, 0.34, 0.98],
                                    );
                                }
                                m.ui_rect(px + 200.0, row_y, pw - 272.0, 24.0, field_color);
                                let texte = if champ_actif {
                                    self.options_texte_raccourci.as_str()
                                } else {
                                    self.options_raccourci_corps_a_corps.as_str()
                                };
                                let mut affiche = if texte.is_empty() {
                                    "...".to_string()
                                } else {
                                    texte.to_string()
                                };
                                if champ_actif && curseur_visible {
                                    affiche.push('|');
                                }
                                m.ui_text(
                                    px + 208.0,
                                    row_y + 4.0,
                                    &affiche,
                                    13.0,
                                    [1.0, 1.0, 1.0, 1.0],
                                );
                                // Boutons : remettre par défaut / supprimer.
                                let b1x = px + pw - 68.0;
                                let b2x = px + pw - 40.0;
                                let (mmx, mmy) = self.mouse_pos;
                                let survol_b1 = mmx >= b1x
                                    && mmx <= b1x + 24.0
                                    && mmy >= row_y
                                    && mmy <= row_y + 24.0;
                                let survol_b2 = mmx >= b2x
                                    && mmx <= b2x + 24.0
                                    && mmy >= row_y
                                    && mmy <= row_y + 24.0;
                                let fond_b1 = if survol_b1 {
                                    [0.3, 0.34, 0.52, 1.0]
                                } else {
                                    [0.22, 0.22, 0.32, 0.95]
                                };
                                let fond_b2 = if survol_b2 {
                                    [0.45, 0.25, 0.25, 1.0]
                                } else {
                                    [0.28, 0.15, 0.15, 0.95]
                                };
                                m.ui_rect(b1x, row_y, 24.0, 24.0, fond_b1);
                                m.ui_rect(b2x, row_y, 24.0, 24.0, fond_b2);
                                m.ui_text(b1x + 7.0, row_y + 4.0, "R", 13.0, [1.0, 1.0, 1.0, 1.0]);
                                m.ui_text(b2x + 7.0, row_y + 4.0, "X", 13.0, [1.0, 1.0, 1.0, 1.0]);
                                if survol_b1 {
                                    Self::dessiner_infobulle_survol(
                                        m,
                                        mmx,
                                        mmy,
                                        "Mettre le raccourci par défaut",
                                    );
                                }
                                if survol_b2 {
                                    Self::dessiner_infobulle_survol(
                                        m,
                                        mmx,
                                        mmy,
                                        "Supprimer le raccourci",
                                    );
                                }
                            }
                            cy += 28.0;
                        }
                        cy += 6.0;
                    }
                    if ouvert && self.options_onglet == 1 && *c == "Options" {
                        // Champ Zoom avant.
                        {
                            let row_y = cy;
                            if row_y + 24.0 > content_top && row_y < content_bottom {
                                m.ui_text(
                                    px + 24.0,
                                    row_y + 4.0,
                                    "Zoom avant",
                                    13.0,
                                    [0.9, 0.9, 0.95, 1.0],
                                );
                                let survole_champ = self.mouse_pos.0 >= px + 200.0
                                    && self.mouse_pos.0 <= px + 200.0 + (pw - 272.0)
                                    && self.mouse_pos.1 >= row_y
                                    && self.mouse_pos.1 <= row_y + 24.0;
                                let champ_actif = self.options_raccourci_actif == Some(40);
                                let field_color = Self::couleur_champ(champ_actif, survole_champ);
                                if champ_actif {
                                    m.ui_rect(
                                        px + 198.0,
                                        row_y - 2.0,
                                        pw - 212.0,
                                        28.0,
                                        [0.18, 0.18, 0.34, 0.98],
                                    );
                                }
                                m.ui_rect(px + 200.0, row_y, pw - 272.0, 24.0, field_color);
                                let texte = if champ_actif {
                                    self.options_texte_raccourci.as_str()
                                } else {
                                    self.options_raccourci_zoom_avant.as_str()
                                };
                                let mut affiche = if texte.is_empty() {
                                    "...".to_string()
                                } else {
                                    texte.to_string()
                                };
                                if champ_actif && curseur_visible {
                                    affiche.push('|');
                                }
                                m.ui_text(
                                    px + 208.0,
                                    row_y + 4.0,
                                    &affiche,
                                    13.0,
                                    [1.0, 1.0, 1.0, 1.0],
                                );
                                let b1x = px + pw - 68.0;
                                let b2x = px + pw - 40.0;
                                let (mmx, mmy) = self.mouse_pos;
                                let survol_b1 = mmx >= b1x
                                    && mmx <= b1x + 24.0
                                    && mmy >= row_y
                                    && mmy <= row_y + 24.0;
                                let survol_b2 = mmx >= b2x
                                    && mmx <= b2x + 24.0
                                    && mmy >= row_y
                                    && mmy <= row_y + 24.0;
                                let fond_b1 = if survol_b1 {
                                    [0.3, 0.34, 0.52, 1.0]
                                } else {
                                    [0.22, 0.22, 0.32, 0.95]
                                };
                                let fond_b2 = if survol_b2 {
                                    [0.45, 0.25, 0.25, 1.0]
                                } else {
                                    [0.28, 0.15, 0.15, 0.95]
                                };
                                m.ui_rect(b1x, row_y, 24.0, 24.0, fond_b1);
                                m.ui_rect(b2x, row_y, 24.0, 24.0, fond_b2);
                                m.ui_text(b1x + 7.0, row_y + 4.0, "R", 13.0, [1.0, 1.0, 1.0, 1.0]);
                                m.ui_text(b2x + 7.0, row_y + 4.0, "X", 13.0, [1.0, 1.0, 1.0, 1.0]);
                            }
                            cy += 28.0;
                        }
                        // Champ Zoom arrière.
                        {
                            let row_y = cy;
                            if row_y + 24.0 > content_top && row_y < content_bottom {
                                m.ui_text(
                                    px + 24.0,
                                    row_y + 4.0,
                                    "Zoom arrière",
                                    13.0,
                                    [0.9, 0.9, 0.95, 1.0],
                                );
                                let survole_champ = self.mouse_pos.0 >= px + 200.0
                                    && self.mouse_pos.0 <= px + 200.0 + (pw - 272.0)
                                    && self.mouse_pos.1 >= row_y
                                    && self.mouse_pos.1 <= row_y + 24.0;
                                let champ_actif = self.options_raccourci_actif == Some(41);
                                let field_color = Self::couleur_champ(champ_actif, survole_champ);
                                if champ_actif {
                                    m.ui_rect(
                                        px + 198.0,
                                        row_y - 2.0,
                                        pw - 212.0,
                                        28.0,
                                        [0.18, 0.18, 0.34, 0.98],
                                    );
                                }
                                m.ui_rect(px + 200.0, row_y, pw - 272.0, 24.0, field_color);
                                let texte = if champ_actif {
                                    self.options_texte_raccourci.as_str()
                                } else {
                                    self.options_raccourci_zoom_arriere.as_str()
                                };
                                let mut affiche = if texte.is_empty() {
                                    "...".to_string()
                                } else {
                                    texte.to_string()
                                };
                                if champ_actif && curseur_visible {
                                    affiche.push('|');
                                }
                                m.ui_text(
                                    px + 208.0,
                                    row_y + 4.0,
                                    &affiche,
                                    13.0,
                                    [1.0, 1.0, 1.0, 1.0],
                                );
                                let b1x = px + pw - 68.0;
                                let b2x = px + pw - 40.0;
                                let (mmx, mmy) = self.mouse_pos;
                                let survol_b1 = mmx >= b1x
                                    && mmx <= b1x + 24.0
                                    && mmy >= row_y
                                    && mmy <= row_y + 24.0;
                                let survol_b2 = mmx >= b2x
                                    && mmx <= b2x + 24.0
                                    && mmy >= row_y
                                    && mmy <= row_y + 24.0;
                                let fond_b1 = if survol_b1 {
                                    [0.3, 0.34, 0.52, 1.0]
                                } else {
                                    [0.22, 0.22, 0.32, 0.95]
                                };
                                let fond_b2 = if survol_b2 {
                                    [0.45, 0.25, 0.25, 1.0]
                                } else {
                                    [0.28, 0.15, 0.15, 0.95]
                                };
                                m.ui_rect(b1x, row_y, 24.0, 24.0, fond_b1);
                                m.ui_rect(b2x, row_y, 24.0, 24.0, fond_b2);
                                m.ui_text(b1x + 7.0, row_y + 4.0, "R", 13.0, [1.0, 1.0, 1.0, 1.0]);
                                m.ui_text(b2x + 7.0, row_y + 4.0, "X", 13.0, [1.0, 1.0, 1.0, 1.0]);
                            }
                            cy += 28.0;
                        }
                        cy += 6.0;
                    }
                    if ouvert && self.options_onglet == 1 && *c == "Barre de raccourcis rapide" {
                        for i in 0..12usize {
                            let row_y = cy;
                            if row_y + 24.0 > content_top && row_y < content_bottom {
                                let label = format!("Emplacement 1.{}", i + 1);
                                m.ui_text(
                                    px + 24.0,
                                    row_y + 4.0,
                                    &label,
                                    13.0,
                                    [0.9, 0.9, 0.95, 1.0],
                                );
                                let survole_champ = self.mouse_pos.0 >= px + 200.0
                                    && self.mouse_pos.0 <= px + 200.0 + (pw - 272.0)
                                    && self.mouse_pos.1 >= row_y
                                    && self.mouse_pos.1 <= row_y + 24.0;
                                let champ_actif = self.options_raccourci_actif == Some(i);
                                let field_color = Self::couleur_champ(champ_actif, survole_champ);
                                if champ_actif {
                                    m.ui_rect(
                                        px + 198.0,
                                        row_y - 2.0,
                                        pw - 212.0,
                                        28.0,
                                        [0.18, 0.18, 0.34, 0.98],
                                    );
                                }
                                m.ui_rect(px + 200.0, row_y, pw - 272.0, 24.0, field_color);
                                let texte = if champ_actif {
                                    self.options_texte_raccourci.as_str()
                                } else {
                                    self.options_raccourcis[i].as_str()
                                };
                                let mut affiche = if texte.is_empty() {
                                    "...".to_string()
                                } else {
                                    texte.to_string()
                                };
                                if champ_actif && curseur_visible {
                                    affiche.push('|');
                                }
                                m.ui_text(
                                    px + 208.0,
                                    row_y + 4.0,
                                    &affiche,
                                    13.0,
                                    [1.0, 1.0, 1.0, 1.0],
                                );
                                // Boutons : remettre par défaut / supprimer.
                                let b1x = px + pw - 68.0;
                                let b2x = px + pw - 40.0;
                                let (mmx, mmy) = self.mouse_pos;
                                let survol_b1 = mmx >= b1x
                                    && mmx <= b1x + 24.0
                                    && mmy >= row_y
                                    && mmy <= row_y + 24.0;
                                let survol_b2 = mmx >= b2x
                                    && mmx <= b2x + 24.0
                                    && mmy >= row_y
                                    && mmy <= row_y + 24.0;
                                let fond_b1 = if survol_b1 {
                                    [0.3, 0.34, 0.52, 1.0]
                                } else {
                                    [0.22, 0.22, 0.32, 0.95]
                                };
                                let fond_b2 = if survol_b2 {
                                    [0.45, 0.25, 0.25, 1.0]
                                } else {
                                    [0.28, 0.15, 0.15, 0.95]
                                };
                                m.ui_rect(b1x, row_y, 24.0, 24.0, fond_b1);
                                m.ui_rect(b2x, row_y, 24.0, 24.0, fond_b2);
                                m.ui_text(b1x + 7.0, row_y + 4.0, "R", 13.0, [1.0, 1.0, 1.0, 1.0]);
                                m.ui_text(b2x + 7.0, row_y + 4.0, "X", 13.0, [1.0, 1.0, 1.0, 1.0]);
                                if survol_b1 {
                                    Self::dessiner_infobulle_survol(
                                        m,
                                        mmx,
                                        mmy,
                                        "Mettre le raccourci par défaut",
                                    );
                                }
                                if survol_b2 {
                                    Self::dessiner_infobulle_survol(
                                        m,
                                        mmx,
                                        mmy,
                                        "Supprimer le raccourci",
                                    );
                                }
                            }
                            cy += 28.0;
                        }
                        // Ligne 2.
                        for i in 0..12usize {
                            let row_y = cy;
                            if row_y + 24.0 > content_top && row_y < content_bottom {
                                let label = format!("Emplacement 2.{}", i + 1);
                                m.ui_text(
                                    px + 24.0,
                                    row_y + 4.0,
                                    &label,
                                    13.0,
                                    [0.9, 0.9, 0.95, 1.0],
                                );
                                let survole_champ = self.mouse_pos.0 >= px + 200.0
                                    && self.mouse_pos.0 <= px + 200.0 + (pw - 272.0)
                                    && self.mouse_pos.1 >= row_y
                                    && self.mouse_pos.1 <= row_y + 24.0;
                                let champ_actif = self.options_raccourci_actif == Some(16 + i);
                                let field_color = Self::couleur_champ(champ_actif, survole_champ);
                                if champ_actif {
                                    m.ui_rect(
                                        px + 198.0,
                                        row_y - 2.0,
                                        pw - 212.0,
                                        28.0,
                                        [0.18, 0.18, 0.34, 0.98],
                                    );
                                }
                                m.ui_rect(px + 200.0, row_y, pw - 272.0, 24.0, field_color);
                                let texte = if champ_actif {
                                    self.options_texte_raccourci.as_str()
                                } else {
                                    self.options_raccourcis2[i].as_str()
                                };
                                let mut affiche = if texte.is_empty() {
                                    "...".to_string()
                                } else {
                                    texte.to_string()
                                };
                                if champ_actif && curseur_visible {
                                    affiche.push('|');
                                }
                                m.ui_text(
                                    px + 208.0,
                                    row_y + 4.0,
                                    &affiche,
                                    13.0,
                                    [1.0, 1.0, 1.0, 1.0],
                                );
                                // Boutons : remettre par défaut / supprimer.
                                let b1x = px + pw - 68.0;
                                let b2x = px + pw - 40.0;
                                let (mmx, mmy) = self.mouse_pos;
                                let survol_b1 = mmx >= b1x
                                    && mmx <= b1x + 24.0
                                    && mmy >= row_y
                                    && mmy <= row_y + 24.0;
                                let survol_b2 = mmx >= b2x
                                    && mmx <= b2x + 24.0
                                    && mmy >= row_y
                                    && mmy <= row_y + 24.0;
                                let fond_b1 = if survol_b1 {
                                    [0.3, 0.34, 0.52, 1.0]
                                } else {
                                    [0.22, 0.22, 0.32, 0.95]
                                };
                                let fond_b2 = if survol_b2 {
                                    [0.45, 0.25, 0.25, 1.0]
                                } else {
                                    [0.28, 0.15, 0.15, 0.95]
                                };
                                m.ui_rect(b1x, row_y, 24.0, 24.0, fond_b1);
                                m.ui_rect(b2x, row_y, 24.0, 24.0, fond_b2);
                                m.ui_text(b1x + 7.0, row_y + 4.0, "R", 13.0, [1.0, 1.0, 1.0, 1.0]);
                                m.ui_text(b2x + 7.0, row_y + 4.0, "X", 13.0, [1.0, 1.0, 1.0, 1.0]);
                                if survol_b1 {
                                    Self::dessiner_infobulle_survol(
                                        m,
                                        mmx,
                                        mmy,
                                        "Mettre le raccourci par défaut",
                                    );
                                }
                                if survol_b2 {
                                    Self::dessiner_infobulle_survol(
                                        m,
                                        mmx,
                                        mmy,
                                        "Supprimer le raccourci",
                                    );
                                }
                            }
                            cy += 28.0;
                        }
                        // Ligne 3.
                        for i in 0..12usize {
                            let row_y = cy;
                            if row_y + 24.0 > content_top && row_y < content_bottom {
                                let label = format!("Emplacement 3.{}", i + 1);
                                m.ui_text(
                                    px + 24.0,
                                    row_y + 4.0,
                                    &label,
                                    13.0,
                                    [0.9, 0.9, 0.95, 1.0],
                                );
                                let survole_champ = self.mouse_pos.0 >= px + 200.0
                                    && self.mouse_pos.0 <= px + 200.0 + (pw - 272.0)
                                    && self.mouse_pos.1 >= row_y
                                    && self.mouse_pos.1 <= row_y + 24.0;
                                let champ_actif = self.options_raccourci_actif == Some(28 + i);
                                let field_color = Self::couleur_champ(champ_actif, survole_champ);
                                if champ_actif {
                                    m.ui_rect(
                                        px + 198.0,
                                        row_y - 2.0,
                                        pw - 212.0,
                                        28.0,
                                        [0.18, 0.18, 0.34, 0.98],
                                    );
                                }
                                m.ui_rect(px + 200.0, row_y, pw - 272.0, 24.0, field_color);
                                let texte = if champ_actif {
                                    self.options_texte_raccourci.as_str()
                                } else {
                                    self.options_raccourcis3[i].as_str()
                                };
                                let mut affiche = if texte.is_empty() {
                                    "...".to_string()
                                } else {
                                    texte.to_string()
                                };
                                if champ_actif && curseur_visible {
                                    affiche.push('|');
                                }
                                m.ui_text(
                                    px + 208.0,
                                    row_y + 4.0,
                                    &affiche,
                                    13.0,
                                    [1.0, 1.0, 1.0, 1.0],
                                );
                                // Boutons : remettre par défaut / supprimer.
                                let b1x = px + pw - 68.0;
                                let b2x = px + pw - 40.0;
                                let (mmx, mmy) = self.mouse_pos;
                                let survol_b1 = mmx >= b1x
                                    && mmx <= b1x + 24.0
                                    && mmy >= row_y
                                    && mmy <= row_y + 24.0;
                                let survol_b2 = mmx >= b2x
                                    && mmx <= b2x + 24.0
                                    && mmy >= row_y
                                    && mmy <= row_y + 24.0;
                                let fond_b1 = if survol_b1 {
                                    [0.3, 0.34, 0.52, 1.0]
                                } else {
                                    [0.22, 0.22, 0.32, 0.95]
                                };
                                let fond_b2 = if survol_b2 {
                                    [0.45, 0.25, 0.25, 1.0]
                                } else {
                                    [0.28, 0.15, 0.15, 0.95]
                                };
                                m.ui_rect(b1x, row_y, 24.0, 24.0, fond_b1);
                                m.ui_rect(b2x, row_y, 24.0, 24.0, fond_b2);
                                m.ui_text(b1x + 7.0, row_y + 4.0, "R", 13.0, [1.0, 1.0, 1.0, 1.0]);
                                m.ui_text(b2x + 7.0, row_y + 4.0, "X", 13.0, [1.0, 1.0, 1.0, 1.0]);
                                if survol_b1 {
                                    Self::dessiner_infobulle_survol(
                                        m,
                                        mmx,
                                        mmy,
                                        "Mettre le raccourci par défaut",
                                    );
                                }
                                if survol_b2 {
                                    Self::dessiner_infobulle_survol(
                                        m,
                                        mmx,
                                        mmy,
                                        "Supprimer le raccourci",
                                    );
                                }
                            }
                            cy += 28.0;
                        }
                        cy += 28.0;
                        // Ligne 4.
                        for i in 0..12usize {
                            let row_y = cy;
                            if row_y + 24.0 > content_top && row_y < content_bottom {
                                let label = format!("Emplacement 4.{}", i + 1);
                                m.ui_text(
                                    px + 24.0,
                                    row_y + 4.0,
                                    &label,
                                    13.0,
                                    [0.9, 0.9, 0.95, 1.0],
                                );
                                let survole_champ = self.mouse_pos.0 >= px + 200.0
                                    && self.mouse_pos.0 <= px + 200.0 + (pw - 272.0)
                                    && self.mouse_pos.1 >= row_y
                                    && self.mouse_pos.1 <= row_y + 24.0;
                                let champ_actif = self.options_raccourci_actif == Some(28 + i);
                                let field_color = Self::couleur_champ(champ_actif, survole_champ);
                                if champ_actif {
                                    m.ui_rect(
                                        px + 198.0,
                                        row_y - 2.0,
                                        pw - 212.0,
                                        28.0,
                                        [0.18, 0.18, 0.34, 0.98],
                                    );
                                }
                                m.ui_rect(px + 200.0, row_y, pw - 272.0, 24.0, field_color);
                                let texte = if champ_actif {
                                    self.options_texte_raccourci.as_str()
                                } else {
                                    self.options_raccourcis4[i].as_str()
                                };
                                let mut affiche = if texte.is_empty() {
                                    "...".to_string()
                                } else {
                                    texte.to_string()
                                };
                                if champ_actif && curseur_visible {
                                    affiche.push('|');
                                }
                                m.ui_text(
                                    px + 208.0,
                                    row_y + 4.0,
                                    &affiche,
                                    13.0,
                                    [1.0, 1.0, 1.0, 1.0],
                                );
                                // Boutons : remettre par défaut / supprimer.
                                let b1x = px + pw - 68.0;
                                let b2x = px + pw - 40.0;
                                let (mmx, mmy) = self.mouse_pos;
                                let survol_b1 = mmx >= b1x
                                    && mmx <= b1x + 24.0
                                    && mmy >= row_y
                                    && mmy <= row_y + 24.0;
                                let survol_b2 = mmx >= b2x
                                    && mmx <= b2x + 24.0
                                    && mmy >= row_y
                                    && mmy <= row_y + 24.0;
                                let fond_b1 = if survol_b1 {
                                    [0.3, 0.34, 0.52, 1.0]
                                } else {
                                    [0.22, 0.22, 0.32, 0.95]
                                };
                                let fond_b2 = if survol_b2 {
                                    [0.45, 0.25, 0.25, 1.0]
                                } else {
                                    [0.28, 0.15, 0.15, 0.95]
                                };
                                m.ui_rect(b1x, row_y, 24.0, 24.0, fond_b1);
                                m.ui_rect(b2x, row_y, 24.0, 24.0, fond_b2);
                                m.ui_text(b1x + 7.0, row_y + 4.0, "R", 13.0, [1.0, 1.0, 1.0, 1.0]);
                                m.ui_text(b2x + 7.0, row_y + 4.0, "X", 13.0, [1.0, 1.0, 1.0, 1.0]);
                                if survol_b1 {
                                    Self::dessiner_infobulle_survol(
                                        m,
                                        mmx,
                                        mmy,
                                        "Mettre le raccourci par défaut",
                                    );
                                }
                                if survol_b2 {
                                    Self::dessiner_infobulle_survol(
                                        m,
                                        mmx,
                                        mmy,
                                        "Supprimer le raccourci",
                                    );
                                }
                            }
                            cy += 28.0;
                        }
                        cy += 28.0;
                        // Ligne 5.
                        for i in 0..12usize {
                            let row_y = cy;
                            if row_y + 24.0 > content_top && row_y < content_bottom {
                                let label = format!("Emplacement 5.{}", i + 1);
                                m.ui_text(
                                    px + 24.0,
                                    row_y + 4.0,
                                    &label,
                                    13.0,
                                    [0.9, 0.9, 0.95, 1.0],
                                );
                                let survole_champ = self.mouse_pos.0 >= px + 200.0
                                    && self.mouse_pos.0 <= px + 200.0 + (pw - 272.0)
                                    && self.mouse_pos.1 >= row_y
                                    && self.mouse_pos.1 <= row_y + 24.0;
                                let champ_actif = self.options_raccourci_actif == Some(28 + i);
                                let field_color = Self::couleur_champ(champ_actif, survole_champ);
                                if champ_actif {
                                    m.ui_rect(
                                        px + 198.0,
                                        row_y - 2.0,
                                        pw - 212.0,
                                        28.0,
                                        [0.18, 0.18, 0.34, 0.98],
                                    );
                                }
                                m.ui_rect(px + 200.0, row_y, pw - 272.0, 24.0, field_color);
                                let texte = if champ_actif {
                                    self.options_texte_raccourci.as_str()
                                } else {
                                    self.options_raccourcis5[i].as_str()
                                };
                                let mut affiche = if texte.is_empty() {
                                    "...".to_string()
                                } else {
                                    texte.to_string()
                                };
                                if champ_actif && curseur_visible {
                                    affiche.push('|');
                                }
                                m.ui_text(
                                    px + 208.0,
                                    row_y + 4.0,
                                    &affiche,
                                    13.0,
                                    [1.0, 1.0, 1.0, 1.0],
                                );
                                // Boutons : remettre par défaut / supprimer.
                                let b1x = px + pw - 68.0;
                                let b2x = px + pw - 40.0;
                                let (mmx, mmy) = self.mouse_pos;
                                let survol_b1 = mmx >= b1x
                                    && mmx <= b1x + 24.0
                                    && mmy >= row_y
                                    && mmy <= row_y + 24.0;
                                let survol_b2 = mmx >= b2x
                                    && mmx <= b2x + 24.0
                                    && mmy >= row_y
                                    && mmy <= row_y + 24.0;
                                let fond_b1 = if survol_b1 {
                                    [0.3, 0.34, 0.52, 1.0]
                                } else {
                                    [0.22, 0.22, 0.32, 0.95]
                                };
                                let fond_b2 = if survol_b2 {
                                    [0.45, 0.25, 0.25, 1.0]
                                } else {
                                    [0.28, 0.15, 0.15, 0.95]
                                };
                                m.ui_rect(b1x, row_y, 24.0, 24.0, fond_b1);
                                m.ui_rect(b2x, row_y, 24.0, 24.0, fond_b2);
                                m.ui_text(b1x + 7.0, row_y + 4.0, "R", 13.0, [1.0, 1.0, 1.0, 1.0]);
                                m.ui_text(b2x + 7.0, row_y + 4.0, "X", 13.0, [1.0, 1.0, 1.0, 1.0]);
                                if survol_b1 {
                                    Self::dessiner_infobulle_survol(
                                        m,
                                        mmx,
                                        mmy,
                                        "Mettre le raccourci par défaut",
                                    );
                                }
                                if survol_b2 {
                                    Self::dessiner_infobulle_survol(
                                        m,
                                        mmx,
                                        mmy,
                                        "Supprimer le raccourci",
                                    );
                                }
                            }
                            cy += 28.0;
                        }
                        cy += 28.0;
                        // Ligne 6.
                        for i in 0..12usize {
                            let row_y = cy;
                            if row_y + 24.0 > content_top && row_y < content_bottom {
                                let label = format!("Emplacement 6.{}", i + 1);
                                m.ui_text(
                                    px + 24.0,
                                    row_y + 4.0,
                                    &label,
                                    13.0,
                                    [0.9, 0.9, 0.95, 1.0],
                                );
                                let survole_champ = self.mouse_pos.0 >= px + 200.0
                                    && self.mouse_pos.0 <= px + 200.0 + (pw - 272.0)
                                    && self.mouse_pos.1 >= row_y
                                    && self.mouse_pos.1 <= row_y + 24.0;
                                let champ_actif = self.options_raccourci_actif == Some(28 + i);
                                let field_color = Self::couleur_champ(champ_actif, survole_champ);
                                if champ_actif {
                                    m.ui_rect(
                                        px + 198.0,
                                        row_y - 2.0,
                                        pw - 212.0,
                                        28.0,
                                        [0.18, 0.18, 0.34, 0.98],
                                    );
                                }
                                m.ui_rect(px + 200.0, row_y, pw - 272.0, 24.0, field_color);
                                let texte = if champ_actif {
                                    self.options_texte_raccourci.as_str()
                                } else {
                                    self.options_raccourcis6[i].as_str()
                                };
                                let mut affiche = if texte.is_empty() {
                                    "...".to_string()
                                } else {
                                    texte.to_string()
                                };
                                if champ_actif && curseur_visible {
                                    affiche.push('|');
                                }
                                m.ui_text(
                                    px + 208.0,
                                    row_y + 4.0,
                                    &affiche,
                                    13.0,
                                    [1.0, 1.0, 1.0, 1.0],
                                );
                                // Boutons : remettre par défaut / supprimer.
                                let b1x = px + pw - 68.0;
                                let b2x = px + pw - 40.0;
                                let (mmx, mmy) = self.mouse_pos;
                                let survol_b1 = mmx >= b1x
                                    && mmx <= b1x + 24.0
                                    && mmy >= row_y
                                    && mmy <= row_y + 24.0;
                                let survol_b2 = mmx >= b2x
                                    && mmx <= b2x + 24.0
                                    && mmy >= row_y
                                    && mmy <= row_y + 24.0;
                                let fond_b1 = if survol_b1 {
                                    [0.3, 0.34, 0.52, 1.0]
                                } else {
                                    [0.22, 0.22, 0.32, 0.95]
                                };
                                let fond_b2 = if survol_b2 {
                                    [0.45, 0.25, 0.25, 1.0]
                                } else {
                                    [0.28, 0.15, 0.15, 0.95]
                                };
                                m.ui_rect(b1x, row_y, 24.0, 24.0, fond_b1);
                                m.ui_rect(b2x, row_y, 24.0, 24.0, fond_b2);
                                m.ui_text(b1x + 7.0, row_y + 4.0, "R", 13.0, [1.0, 1.0, 1.0, 1.0]);
                                m.ui_text(b2x + 7.0, row_y + 4.0, "X", 13.0, [1.0, 1.0, 1.0, 1.0]);
                                if survol_b1 {
                                    Self::dessiner_infobulle_survol(
                                        m,
                                        mmx,
                                        mmy,
                                        "Mettre le raccourci par défaut",
                                    );
                                }
                                if survol_b2 {
                                    Self::dessiner_infobulle_survol(
                                        m,
                                        mmx,
                                        mmy,
                                        "Supprimer le raccourci",
                                    );
                                }
                            }
                            cy += 28.0;
                        }
                        cy += 28.0;
                        cy += 6.0;
                    }
                }
                // Fin du découpage du contenu.
                m.ui_clip_retirer();
                // Barre de défilement.
                if total_h > visible_h {
                    let track_x = px + pw - 14.0;
                    m.ui_rect(
                        track_x,
                        content_top,
                        6.0,
                        visible_h,
                        [0.15, 0.15, 0.22, 0.9],
                    );
                    let ratio = visible_h / total_h;
                    let bar_h = (visible_h * ratio).max(20.0);
                    let bar_y = content_top + (scroll / max_scroll) * (visible_h - bar_h);
                    m.ui_rect(track_x, bar_y, 6.0, bar_h, [0.45, 0.45, 0.6, 0.95]);
                    // Métriques pour le glissement.
                    self.options_track_x = track_x;
                    self.options_track_y = content_top;
                    self.options_track_h = visible_h;
                } else {
                    self.options_track_x = 0.0;
                    self.options_track_y = 0.0;
                    self.options_track_h = 0.0;
                }
                // Bouton Fermer.
                let bw = 120.0f32;
                let bh = 32.0f32;
                let bx = px + (pw - bw) / 2.0;
                let by = py + ph - bh - 16.0;
                let (mmx, mmy) = self.mouse_pos;
                let survol_fermer = mmx >= bx && mmx <= bx + bw && mmy >= by && mmy <= by + bh;
                let fond_fermer = if survol_fermer {
                    [0.3, 0.34, 0.52, 1.0]
                } else {
                    [0.22, 0.22, 0.32, 1.0]
                };
                m.ui_rect(bx, by, bw, bh, fond_fermer);
                let twf = m.ui_text_largeur("Fermer", 14.0);
                m.ui_text(
                    bx + (bw - twf) / 2.0,
                    by + m.ui_decalage_vertical(14.0, bh),
                    "Fermer",
                    14.0,
                    [1.0, 1.0, 1.0, 1.0],
                );
            }
        }
        // Glisser-déposer d'un sort : affichage flottant.
        if let Some(m) = self.moteur.as_mut()
            && let Some(d) = &self.drag_sort
        {
            let cell = 30.0f32;
            let fx = d.mx - d.grab_x;
            let fy = d.my - d.grab_y;
            m.ui_rect(fx, fy, cell, cell, [0.15, 0.15, 0.3, 0.95]);
            m.ui_text(fx + 2.0, fy + 14.0, &d.nom, 8.0, [1.0, 1.0, 1.0, 1.0]);
        }

        // Dessin différé des infobulles (au-dessus de tout).
        if let Some(m) = self.moteur.as_mut() {
            let draws = std::mem::take(&mut m.ui_post_draws);
            for draw in draws {
                draw(m);
            }
        }
    }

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
            // extra cubes: editor cursor
            let mut extra: Vec<(f32, f32, [f32; 3])> = Vec::new();
            if self.mode_editeur {
                extra.push((
                    self.cursor.x as f32,
                    (h - 1) as f32 - self.cursor.y as f32,
                    [1.0, 1.0, 0.0],
                ));
            }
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
            m.rendre_frame(
                &cases,
                joueur_render,
                monstre_render,
                &extra,
                [
                    (&surbrillance[..], couleur_surbrillance),
                    (&surbrillance2[..], couleur_surbrillance2),
                    (&survol[..], couleur_survol),
                ],
                &sorties,
            );
        }
    }

    pub fn traiter_redraw(&mut self) {
        self.mettre_a_jour_frame();
        self.dessiner_hud();
        self.dessiner_monde();
        if let Some(w) = self.window.as_ref() {
            w.request_redraw();
        }
        self.mettre_a_jour_titre();
    }
}
