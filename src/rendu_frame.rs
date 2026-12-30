use super::*;

impl App {
    pub fn traiter_redraw(&mut self) {
                let now = Instant::now();
                let dt = self
                    .dernier_instant
                    .map(|t| (now - t).as_secs_f32())
                    .unwrap_or(0.016)
                    .clamp(0.0, 0.1);
                self.dernier_instant = Some(now);
                self.update(dt);

                // Multijoueur : mise à jour réseau chaque frame.
                if self.mode == Mode::Multijoueur {
                    let mut perte: Option<String> = None;
                    if let Some(c) = self.client.as_mut() {
                        c.mettre_a_jour();
                        // Intègre les messages de chat reçus du serveur.
                        let recus = std::mem::take(&mut c.chat_recus);
                        for (canal_nom, expediteur, texte, _seq) in recus {
                            if let Some(canal) = CanalChat::depuis_nom(&canal_nom) {
                                let i = CANAUX_CHAT.iter().position(|x| *x == canal).unwrap_or(0);
                                self.chat_seq_counter += 1;
                                self.chat_messages.push(MessageChat {
                                    canal,
                                    expediteur,
                                    texte,
                                    seq: self.chat_seq_counter,
                                });
                                if !self.chat_canaux_actifs[i] {
                                    self.chat_notif[i] += 1;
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
                        self.mode = Mode::Exploration;
                        self.message_jeu = format!("Connexion fermée : {}", raison);
                    }
                }

                // Auto retour combat
                if self.mode == Mode::Combat && self.partie.combat_termine && self.combat_retourne {
                    if self.partie.pv_monstre <= 0 {
                        self.pos_joueur = self.partie.pos_heros;
                        self.monstre_pos = None;
                        self.mode = Mode::Exploration;
                        let monstre = monstre_par_defaut();
                        let butin = self.heros.recevoir_butin(&monstre.butin, &self.objets);
                        let niveaux = self.heros.gagner_experience(monstre.experience);
                        let _ = self.heros.sauvegarder(CHEMIN_SAUVEGARDE);
                        let tb = if butin.is_empty() {
                            String::new()
                        } else {
                            format!(", butin : {}", butin.join(", "))
                        };
                        let tn = if niveaux == 0 {
                            String::new()
                        } else {
                            format!(
                                " | Niveau {} ! +{} points",
                                self.heros.niveau,
                                niveaux * POINTS_PAR_NIVEAU
                            )
                        };
                        self.message_jeu = format!(
                            "Monstre vaincu ! +{} XP{}{}. C = fiche | I = inventaire",
                            monstre.experience, tb, tn
                        );
                    } else {
                        self.retour_spawn_apres_mort();
                    }
                    self.combat_retourne = false;
                }

                // Queue UI
                let apercu_drag = self.modules.apercu_glissement();
                let sorts_panneau_lignes = {
                    let n_classe = self
                        .heros
                        .sorts
                        .iter()
                        .filter(|n| !mon_jeu_dragon::donnees::est_sort_commun(n))
                        .count();
                    let n_communs = self
                        .heros
                        .sorts
                        .iter()
                        .filter(|n| mon_jeu_dragon::donnees::est_sort_commun(n))
                        .count();
                    n_classe.max(n_communs).div_ceil(3).max(1)
                };
                let sorts_panneau_actifs_liste: Vec<String> = if self.sorts_onglet == 0 {
                    self.heros
                        .sorts
                        .iter()
                        .filter(|n| !mon_jeu_dragon::donnees::est_sort_commun(n))
                        .cloned()
                        .collect()
                } else {
                    self.heros
                        .sorts
                        .iter()
                        .filter(|n| mon_jeu_dragon::donnees::est_sort_commun(n))
                        .cloned()
                        .collect()
                };
                let curseur_visible = (self.temps_ui * 2.0).floor() as i32 % 2 == 0;
                if let Some(m) = self.moteur.as_mut() {
                    // HUD exploration
                    if !self.mode_editeur && self.mode == Mode::Exploration {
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
                            &self.message_jeu,
                            18.0,
                            [0.83, 0.83, 0.83, 1.0],
                        );
                    }
                    if self.mode == Mode::Multijoueur {
                        m.ui_text(20.0, 40.0, "MULTIJOUEUR", 24.0, [1.0, 0.65, 0.0, 1.0]);
                        if let Some(c) = self.client.as_ref()
                            && let Some(etat) = c.etat.as_ref()
                        {
                            m.ui_text(20.0, 66.0, &etat.message, 18.0, [0.83, 0.83, 0.83, 1.0]);
                        }
                    }
                    // Modules de combat : visibles uniquement pendant un combat.
                    for module_combat in [Module::OrdreCombattants, Module::FinDeTour] {
                        if self.mode == Mode::Combat {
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
                    let micro_visible =
                        self.modules.get(Module::MicroMenu).actif && !self.mode_editeur;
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
                    if self.modules.get(Module::MiniCarte).visible
                        && !self.modules.get(Module::MiniCarte).positionnee
                    {
                        let (sw, sh) = (m.size.width as f32, m.size.height as f32);
                        self.modules
                            .get_mut(Module::MiniCarte)
                            .placer_en_bas_droite(sw, sh);
                    }
                    if self.modules.get(Module::Chat).visible
                        && !self.modules.get(Module::Chat).positionnee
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
                                let (mx, my) = self.mouse_pos;
                                let mut survole: Option<usize> = None;
                                for (i, bouton) in etat.boutons().iter().enumerate() {
                                    let sur = bouton.contient(mx, my);
                                    bouton.dessiner_survol(m, sur);
                                    if sur {
                                        survole = Some(i);
                                    }
                                }
                                if let Some(i) = survole
                                    && let Some((_, module)) = Module::MICRO_BOUTONS.get(i)
                                {
                                    Self::dessiner_infobulle_survol(
                                        m,
                                        mx,
                                        my,
                                        module.description_bouton(),
                                    );
                                }
                            }
                            Module::FicheHeros => {
                                App::dessiner_panneau_fiche(
                                    m,
                                    etat,
                                    &self.heros,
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
                                let stats = self.heros.stats();
                                // Pendant le tour du joueur, l'état actif (`etat`) porte les
                                // PA/PM à jour ; sinon on lit la sauvegarde `etat_joueur`.
                                // Cela garantit que le module Vie se rafraîchit après chaque
                                // déplacement, lancement de sort, dégât reçu ou débuff.
                                let e = if self.partie.etat.est_tour_joueur() {
                                    &self.partie.etat
                                } else {
                                    &self.partie.etat_joueur
                                };
                                let (pv, pv_max, pa, pm, po) = if self.mode == Mode::Combat {
                                    (
                                        self.partie.pv_heros,
                                        self.partie.pv_heros_max,
                                        e.pa_restants,
                                        e.pm_restants,
                                        stats.po + self.partie.po_bonus,
                                    )
                                } else {
                                    (stats.pv_max, stats.pv_max, stats.pa, stats.pm, stats.po)
                                };
                                App::dessiner_module_vie(
                                    m,
                                    etat,
                                    (pv, pv_max),
                                    (pa, pm, po, stats.pi),
                                    self.mouse_pos,
                                );
                                let e = etat.taille_badges / 100.0;
                                etat.enregistrer_min_contenu(
                                    (99.0 * e + 4.0).max(10.0),
                                    (84.0 * e + 4.0).max(10.0),
                                );
                            }
                            Module::JaugesExperiences => {
                                let (x0, y0) = etat.position;
                                let req = Heros::experience_requise(self.heros.niveau).max(1);
                                let ratio =
                                    (self.heros.experience as f32 / req as f32).clamp(0.0, 1.0);
                                let texte_niv = format!("NIV. {}", self.heros.niveau);
                                let niv_w = m.ui_text_largeur(&texte_niv, 12.0);
                                let x = x0 + 6.0;
                                let y = y0 + etat.hauteur_barre() + 6.0;
                                let bar_w = (etat.taille.0 - 6.0 - 6.0 - niv_w - 6.0).max(40.0);
                                let bar_h = 12.0;
                                m.ui_rect(x, y, bar_w, bar_h, [0.15, 0.15, 0.2, 0.95]);
                                m.ui_rect(
                                    x,
                                    y,
                                    bar_w * ratio,
                                    bar_h,
                                    [0.7059, 0.3373, 0.9216, 0.95],
                                );
                                let texte_exp = format!("{} / {}", self.heros.experience, req);
                                let decalage = m.ui_decalage_vertical(11.0, bar_h);
                                m.ui_text_centre(
                                    x + bar_w / 2.0,
                                    y + decalage,
                                    &texte_exp,
                                    11.0,
                                    [1.0, 1.0, 1.0, 0.95],
                                );
                                m.ui_text(
                                    x + bar_w + 6.0,
                                    y + m.ui_decalage_vertical(12.0, bar_h),
                                    &texte_niv,
                                    12.0,
                                    [1.0, 1.0, 1.0, 1.0],
                                );
                                // Infobulle au survol de la barre d'expérience.
                                let (mx, my) = self.mouse_pos;
                                if mx >= x && mx <= x + bar_w && my >= y && my <= y + bar_h {
                                    Self::dessiner_infobulle_survol(
                                        m,
                                        mx,
                                        my,
                                        &format!(
                                            "Expérience : {} / {}",
                                            self.heros.experience, req
                                        ),
                                    );
                                }
                                etat.enregistrer_min_contenu(6.0 + 40.0 + 6.0 + niv_w + 6.0, 24.0);
                            }
                            Module::Sorts => {
                                App::dessiner_panneau_sorts(
                                    m,
                                    etat,
                                    &self.heros,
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
                                        if let Some(so) =
                                            Self::sort_par_nom(&self.partie.sorts, &nom)
                                        {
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
                                    &self.heros,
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
                                        && let Some(objet) = self.heros.inventaire.get(idx)
                                    {
                                        let cx = x0 + 360.0 + (idx % cols) as f32 * (cell + gap);
                                        let cy = y0 + 70.0 + (idx / cols) as f32 * (cell + gap);
                                        Self::dessiner_infobulle_objet(
                                            m,
                                            cx,
                                            cy,
                                            cell,
                                            &objet.infobulle(),
                                        );
                                    }
                                    if let Some(empl) = self.equipement_survole
                                        && let Some(objet) = self.heros.equipement.lire(empl)
                                        && let Some((_, sx, sy)) =
                                            App::positions_slots_equipement(x0, y0)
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
                                let (x0, y0) = etat.position;
                                m.ui_text(
                                    x0 + 12.0,
                                    y0 + etat.hauteur_barre() + 12.0,
                                    "Aucune quête suivie.",
                                    14.0,
                                    [0.83, 0.83, 0.83, 1.0],
                                );
                                m.ui_text(
                                    x0 + 12.0,
                                    y0 + 62.0,
                                    "Ouvre le panneau Quêtes pour en choisir une.",
                                    11.0,
                                    [0.6, 0.6, 0.6, 1.0],
                                );
                            }
                            Module::MiniCarte => {
                                let (x0, y0) = etat.position;
                                m.ui_text(
                                    x0 + 8.0,
                                    y0 + etat.taille.1 - 18.0,
                                    &format!(
                                        "Joueur : ({}, {})",
                                        self.pos_joueur.x, self.pos_joueur.y
                                    ),
                                    10.0,
                                    [1.0, 1.0, 1.0, 1.0],
                                );
                                etat.enregistrer_min_contenu(10.0, 10.0);
                            }
                            Module::Emotes => {
                                let (x0, y0) = etat.position;
                                let (mx, my) = self.mouse_pos;
                                let emotes =
                                    ["Salut", "Bravo", "Rire", "Triste", "Colère", "Merci"];
                                // Boutons d'emote de 20 x 20 px, libellé centré en dessous.
                                let cell = 20.0;
                                let col_pitch = 26.0;
                                let row_pitch = 26.0;
                                let mut emote_survole: Option<&str> = None;
                                for (i, e) in emotes.iter().enumerate() {
                                    let col = i % 3;
                                    let row = i / 3;
                                    let cx = x0 + 6.0 + col as f32 * col_pitch;
                                    let cy =
                                        y0 + etat.hauteur_barre() + 6.0 + row as f32 * row_pitch;
                                    let survole =
                                        mx >= cx && mx <= cx + cell && my >= cy && my <= cy + cell;
                                    let fond = if survole {
                                        [0.26, 0.3, 0.52, 0.98]
                                    } else {
                                        [0.15, 0.15, 0.3, 0.9]
                                    };
                                    m.ui_rect(cx, cy, cell, cell, fond);
                                    if survole {
                                        emote_survole = Some(e);
                                    }
                                }
                                if let Some(e) = emote_survole {
                                    Self::dessiner_infobulle_survol(m, mx, my, e);
                                }
                            }
                            Module::Chat => {
                                let (x0, y0) = etat.position;
                                let w = etat.taille.0;
                                let h = etat.taille.1;
                                // Boutons cochables des canaux (en haut du module).
                                let nb_canaux = CANAUX_CHAT.len();
                                let btn_gap = 4.0f32;
                                let btn_h = 20.0f32;
                                let btn_w = (w - 12.0 - btn_gap * (nb_canaux as f32 - 1.0))
                                    / nb_canaux as f32;
                                let by = y0 + etat.hauteur_barre() + 6.0;
                                // Zone des messages.
                                let msg_top = by + btn_h + 6.0;
                                let msg_h = h - (msg_top - y0) - 36.0;
                                m.ui_rect(
                                    x0 + 6.0,
                                    msg_top,
                                    w - 12.0,
                                    msg_h.max(20.0),
                                    [0.08, 0.08, 0.14, 0.9],
                                );
                                // Filtre les messages des canaux actifs, dans l'ordre chronologique.
                                let mut visibles: Vec<&MessageChat> = self
                                    .chat_messages
                                    .iter()
                                    .filter(|msg| {
                                        CANAUX_CHAT.iter().enumerate().any(|(i, c)| {
                                            *c == msg.canal && self.chat_canaux_actifs[i]
                                        })
                                    })
                                    .collect();
                                visibles.sort_by_key(|m| m.seq);
                                // Tri par seq (ordre chronologique) déjà garanti par l'insertion.
                                let line_h = 14.0f32;
                                let text_size = 11.0f32;
                                // Largeur utile : marge gauche + place pour la barre de défilement.
                                let max_w = (w - 24.0).max(10.0);
                                // Calcule les lignes visuelles de chaque message, en
                                // tenant compte des sauts de ligne explicites et en
                                // adaptant le texte à la largeur de la fenêtre.
                                let mut msgs_lines: Vec<([f32; 4], Vec<String>)> = Vec::new();
                                for msg in &visibles {
                                    let col = msg.canal.couleur();
                                    let aff = if msg.expediteur.is_empty() {
                                        msg.texte.clone()
                                    } else {
                                        format!("{} : {}", msg.expediteur, msg.texte)
                                    };
                                    let mut lines: Vec<String> = Vec::new();
                                    for para in aff.split('\n') {
                                        if para.is_empty() {
                                            lines.push(String::new());
                                            continue;
                                        }
                                        let mut current = String::new();
                                        for word in para.split_whitespace() {
                                            let candidate = if current.is_empty() {
                                                word.to_string()
                                            } else {
                                                format!("{} {}", current, word)
                                            };
                                            if m.ui_text_largeur(&candidate, text_size) <= max_w {
                                                current = candidate;
                                            } else {
                                                if !current.is_empty() {
                                                    lines.push(current.clone());
                                                }
                                                if m.ui_text_largeur(word, text_size) > max_w {
                                                    let mut chunk = String::new();
                                                    for ch in word.chars() {
                                                        let cand = format!("{}{}", chunk, ch);
                                                        if !chunk.is_empty()
                                                            && m.ui_text_largeur(&cand, text_size)
                                                                > max_w
                                                        {
                                                            lines.push(chunk.clone());
                                                            chunk.clear();
                                                            chunk.push(ch);
                                                        } else {
                                                            chunk = cand;
                                                        }
                                                    }
                                                    current = chunk;
                                                } else {
                                                    current = word.to_string();
                                                }
                                            }
                                        }
                                        if !current.is_empty() {
                                            lines.push(current);
                                        }
                                    }
                                    if lines.is_empty() {
                                        lines.push(String::new());
                                    }
                                    msgs_lines.push((col, lines));
                                }
                                // Aplatit toutes les lignes visuelles (couleur par message).
                                let mut all_lines: Vec<([f32; 4], String)> = Vec::new();
                                for (col, lines) in &msgs_lines {
                                    for line in lines {
                                        all_lines.push((*col, line.clone()));
                                    }
                                }
                                let total_h = all_lines.len() as f32 * line_h;
                                let visible_h = msg_h.max(20.0);
                                // Auto-défilement vers le bas si activé.
                                if self.chat_auto_scroll {
                                    self.chat_scroll = (total_h - visible_h).max(0.0);
                                }
                                let max_scroll = (total_h - visible_h).max(0.0);
                                // Ancrage en bas : si le contenu est plus court que la zone,
                                // les lignes commencent par le bas et montent.
                                let bottom_anchor = (visible_h - total_h).max(0.0);
                                if self.chat_scroll < 0.0 {
                                    self.chat_scroll = 0.0;
                                }
                                if self.chat_scroll > max_scroll {
                                    self.chat_scroll = max_scroll;
                                }
                                // Métriques pour la molette et la barre.
                                self.chat_msg_top = msg_top;
                                self.chat_msg_h = visible_h;
                                self.chat_max_scroll = max_scroll;
                                let track_x = x0 + w - 14.0;
                                let track_y = msg_top;
                                let track_h = visible_h;
                                self.chat_track_x = track_x;
                                self.chat_track_y = track_y;
                                self.chat_track_h = track_h;
                                // Dessin des lignes visibles selon le défilement.
                                // Le texte est découpé (scissor) à la zone grise des messages :
                                // il ne déborde jamais et disparaît progressivement en défilant.
                                let top = self.chat_scroll;
                                let bottom = top + visible_h;
                                let mut i = (top / line_h).floor() as usize;
                                let mut ly = msg_top + bottom_anchor + (i as f32 * line_h - top);
                                m.ui_clip(x0 + 6.0, msg_top, w - 12.0, visible_h);
                                while i < all_lines.len() && (i as f32 * line_h) < bottom {
                                    let (col, line) = &all_lines[i];
                                    if ly + line_h > msg_top && ly < msg_top + visible_h {
                                        m.ui_text(x0 + 8.0, ly, line, text_size, *col);
                                    }
                                    ly += line_h;
                                    i += 1;
                                }
                                m.ui_clip_retirer();
                                // Barre de défilement si le contenu dépasse.
                                if total_h > visible_h {
                                    m.ui_rect(
                                        track_x,
                                        track_y,
                                        6.0,
                                        track_h,
                                        [0.15, 0.15, 0.22, 0.9],
                                    );
                                    let ratio = visible_h / total_h;
                                    let bar_h = (visible_h * ratio).max(20.0);
                                    let bar_y = track_y
                                        + if max_scroll > 0.0 {
                                            (self.chat_scroll / max_scroll) * (track_h - bar_h)
                                        } else {
                                            0.0
                                        };
                                    m.ui_rect(track_x, bar_y, 6.0, bar_h, [0.45, 0.45, 0.6, 0.95]);
                                }
                                // Boutons cochables des canaux (dessinés après le texte
                                // pour que l'interface recouvre progressivement le texte).
                                {
                                    let mut bx = x0 + 6.0;
                                    for (i, canal) in CANAUX_CHAT.iter().enumerate() {
                                        let actif = self.chat_canaux_actifs[i];
                                        let (mx, my) = self.mouse_pos;
                                        let survole = mx >= bx
                                            && mx <= bx + btn_w
                                            && my >= by
                                            && my <= by + btn_h;
                                        let bg = match (actif, survole) {
                                            (true, true) => [0.28, 0.5, 0.8, 0.98],
                                            (true, false) => [0.2, 0.4, 0.7, 0.95],
                                            (false, true) => [0.26, 0.26, 0.34, 0.95],
                                            (false, false) => [0.18, 0.18, 0.24, 0.9],
                                        };
                                        m.ui_rect(bx, by, btn_w, btn_h, bg);
                                        let tc = if actif {
                                            [1.0, 1.0, 1.0, 1.0]
                                        } else {
                                            [0.55, 0.55, 0.6, 1.0]
                                        };
                                        m.ui_text(bx + 4.0, by + 4.0, canal.nom(), 10.0, tc);
                                        let notif = self.chat_notif[i];
                                        if !actif && notif > 0 {
                                            let badge = format!("{}", notif);
                                            m.ui_rect(
                                                bx + btn_w - 16.0,
                                                by + 2.0,
                                                14.0,
                                                14.0,
                                                [0.9, 0.2, 0.2, 0.95],
                                            );
                                            m.ui_text(
                                                bx + btn_w - 14.0,
                                                by + 4.0,
                                                &badge,
                                                9.0,
                                                [1.0, 1.0, 1.0, 1.0],
                                            );
                                        }
                                        bx += btn_w + btn_gap;
                                    }
                                    // Infobulle au survol d'un bouton de canal.
                                    let (mx, my) = self.mouse_pos;
                                    let mut bx2 = x0 + 6.0;
                                    for canal in CANAUX_CHAT.iter() {
                                        if mx >= bx2
                                            && mx <= bx2 + btn_w
                                            && my >= by
                                            && my <= by + btn_h
                                        {
                                            Self::dessiner_infobulle_survol(
                                                m,
                                                mx,
                                                my,
                                                &format!("Canal {}", canal.nom()),
                                            );
                                        }
                                        bx2 += btn_w + btn_gap;
                                    }
                                }
                                if visibles.is_empty() {
                                    m.ui_text(
                                        x0 + 6.0,
                                        msg_top + 6.0,
                                        "(aucun message)",
                                        12.0,
                                        [0.6, 0.6, 0.6, 1.0],
                                    );
                                }
                                let (mx, my) = self.mouse_pos;
                                let survol_saisie = mx >= x0 + 6.0
                                    && mx <= x0 + w - 6.0
                                    && my >= y0 + h - 30.0
                                    && my <= y0 + h - 6.0;
                                let fond_saisie = if self.chat_saisie_active {
                                    [0.05, 0.05, 0.12, 0.95]
                                } else if survol_saisie {
                                    [0.18, 0.18, 0.34, 0.98]
                                } else {
                                    [0.12, 0.12, 0.22, 0.9]
                                };
                                if self.chat_saisie_active {
                                    m.ui_rect(
                                        x0 + 4.0,
                                        y0 + h - 32.0,
                                        w - 8.0,
                                        28.0,
                                        [0.18, 0.18, 0.34, 0.98],
                                    );
                                }
                                m.ui_rect(x0 + 6.0, y0 + h - 30.0, w - 12.0, 24.0, fond_saisie);
                                if self.chat_saisie_active {
                                    let aff = if curseur_visible {
                                        if self.chat_texte_saisi.is_empty() {
                                            "|".to_string()
                                        } else {
                                            format!("{}|", self.chat_texte_saisi)
                                        }
                                    } else {
                                        self.chat_texte_saisi.clone()
                                    };
                                    m.ui_text(
                                        x0 + 10.0,
                                        y0 + h - 26.0,
                                        &aff,
                                        11.0,
                                        [1.0, 1.0, 1.0, 1.0],
                                    );
                                } else if self.chat_texte_saisi.is_empty() {
                                    m.ui_text(
                                        x0 + 10.0,
                                        y0 + h - 26.0,
                                        "Cliquez pour saisir...",
                                        11.0,
                                        [0.5, 0.5, 0.5, 1.0],
                                    );
                                } else {
                                    m.ui_text(
                                        x0 + 10.0,
                                        y0 + h - 26.0,
                                        &self.chat_texte_saisi,
                                        11.0,
                                        [0.9, 0.9, 0.9, 1.0],
                                    );
                                }
                                etat.enregistrer_min_contenu(220.0, 110.0);
                            }
                            Module::BarreSortsObjets => {
                                let (x0, y0) = etat.position;
                                let cell = 30.0;
                                let gap = 4.0;
                                let (mx, my) = self.mouse_pos;
                                for row in 0..3usize {
                                    for i in 0..12usize {
                                        let arr = match row {
                                            0 => &self.barre_sorts,
                                            1 => &self.barre_sorts2,
                                            _ => &self.barre_sorts3,
                                        };
                                        let cx = x0 + 6.0 + i as f32 * (cell + gap);
                                        let cy = y0
                                            + etat.hauteur_barre()
                                            + 6.0
                                            + row as f32 * (cell + gap);
                                        let nom = arr[i].clone();
                                        let _idx_cell = row * 12 + i;
                                        let survole = mx >= cx
                                            && mx <= cx + cell
                                            && my >= cy
                                            && my <= cy + cell
                                            && self.drag_sort.is_none();
                                        let bg = if let Some(s) = &nom {
                                            let lancable = self
                                                .partie
                                                .sorts
                                                .iter()
                                                .find(|x| x.nom == *s)
                                                .map(|so| self.partie.sort_lancable(so))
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
                                        let label = format!("{}.{}", row + 1, i + 1);
                                        m.ui_text(
                                            cx + 2.0,
                                            cy + 2.0,
                                            &label,
                                            9.0,
                                            [1.0, 0.84, 0.0, 1.0],
                                        );
                                    }
                                }
                                if self.heros.sorts.is_empty() {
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
                                if let Some(idx) =
                                    self.sort_survole.filter(|_| self.drag_sort.is_none())
                                {
                                    let (row, i) = (idx / 12, idx % 12);
                                    let arr = match row {
                                        0 => &self.barre_sorts,
                                        1 => &self.barre_sorts2,
                                        _ => &self.barre_sorts3,
                                    };
                                    if let Some(nom) = &arr[i]
                                        && let Some(so) =
                                            Self::sort_par_nom(&self.partie.sorts, nom)
                                    {
                                        let cx = x0 + 8.0 + i as f32 * (cell + gap);
                                        let cy = y0
                                            + etat.hauteur_barre()
                                            + 6.0
                                            + row as f32 * (cell + gap);
                                        Self::dessiner_infobulle_sort(
                                            m,
                                            cx,
                                            cy,
                                            cell,
                                            &so.infobulle(),
                                        );
                                    }
                                }
                                m.ui_mesure_reprendre();
                            }
                            Module::Groupe => {
                                let (x0, y0) = etat.position;
                                m.ui_text(
                                    x0 + 12.0,
                                    y0 + etat.hauteur_barre() + 12.0,
                                    "Groupe : vous seul",
                                    14.0,
                                    [1.0, 1.0, 1.0, 1.0],
                                );
                                m.ui_text(
                                    x0 + 12.0,
                                    y0 + 62.0,
                                    "Invitez des joueurs pour former un groupe.",
                                    11.0,
                                    [0.6, 0.6, 0.6, 1.0],
                                );
                            }
                            Module::Alterations => {
                                let (x0, y0) = etat.position;
                                m.ui_text(
                                    x0 + 12.0,
                                    y0 + etat.hauteur_barre() + 12.0,
                                    "Aucune altération active.",
                                    14.0,
                                    [0.83, 0.83, 0.83, 1.0],
                                );
                            }
                            Module::OrdreCombattants => {
                                let (x0, y0) = etat.position;
                                let tour = self.partie.etat.num_tour;
                                // La barre de titre est verticale à gauche : le contenu
                                // commence à droite de cette barre.
                                let barre_gauche = etat.largeur_barre_gauche();
                                let box_size = 55.0f32;
                                let gap = 8.0f32;
                                // Même marge de 6 px en haut que sur les autres côtés.
                                // Le décalage de 7 px du combattant actif est un effet de
                                // style : il ne compte pas dans la taille minimale et peut
                                // déborder du cadre.
                                let base_y = y0 + 6.0;
                                m.ui_mesure_plancher_haut(base_y);
                                // Zone rectangle 20 x 55 entre la barre de titre et les
                                // combattants : petits pictogrammes avec numéros.
                                let rx = x0 + barre_gauche + 6.0;
                                m.ui_rect(rx, base_y, 20.0, box_size, [0.12, 0.12, 0.2, 0.95]);
                                // Pictogramme sablier (numéro de tour).
                                let or = [1.0, 0.8, 0.3, 1.0];
                                m.ui_polygone(
                                    &[
                                        (rx + 4.0, base_y + 5.0),
                                        (rx + 16.0, base_y + 5.0),
                                        (rx + 10.0, base_y + 14.0),
                                    ],
                                    or,
                                );
                                m.ui_polygone(
                                    &[
                                        (rx + 4.0, base_y + 23.0),
                                        (rx + 16.0, base_y + 23.0),
                                        (rx + 10.0, base_y + 14.0),
                                    ],
                                    or,
                                );
                                let num = tour.to_string();
                                let num_w = m.ui_text_largeur(&num, 14.0);
                                m.ui_text(
                                    rx + (20.0 - num_w) / 2.0,
                                    base_y + 31.0,
                                    &num,
                                    14.0,
                                    [1.0, 1.0, 1.0, 1.0],
                                );
                                let x = rx + 20.0 + 6.0;
                                let joueur_actif = self.partie.etat.est_tour_joueur();
                                let monstre_actif = self.partie.placement_termine && !joueur_actif;
                                // Encadré du héros (allié : bleu).
                                let hero_y = if joueur_actif && self.partie.placement_termine {
                                    base_y - 7.0
                                } else {
                                    base_y
                                };
                                m.ui_rect(x, hero_y, box_size, box_size, [0.2, 0.4, 0.7, 0.95]);
                                // Barre de vie du héros (6 px, pleine hauteur, se vide par le haut).
                                let ratio_h = if self.partie.pv_heros_max > 0 {
                                    (self.partie.pv_heros as f32 / self.partie.pv_heros_max as f32)
                                        .clamp(0.0, 1.0)
                                } else {
                                    1.0
                                };
                                m.ui_rect(x, hero_y, 6.0, box_size, [0.15, 0.15, 0.2, 0.9]);
                                let fill_h = box_size * ratio_h;
                                m.ui_rect(
                                    x,
                                    hero_y + (box_size - fill_h),
                                    6.0,
                                    fill_h,
                                    [0.2, 0.8, 0.3, 0.95],
                                );
                                // Encadré du monstre (ennemi : rouge).
                                let monstre_x = x + box_size + gap;
                                let monstre_y = if monstre_actif { base_y - 7.0 } else { base_y };
                                m.ui_rect(
                                    monstre_x,
                                    monstre_y,
                                    box_size,
                                    box_size,
                                    [0.7, 0.2, 0.2, 0.95],
                                );
                                let ratio_m = if self.partie.pv_monstre_max > 0 {
                                    (self.partie.pv_monstre as f32
                                        / self.partie.pv_monstre_max as f32)
                                        .clamp(0.0, 1.0)
                                } else {
                                    1.0
                                };
                                m.ui_rect(
                                    monstre_x,
                                    monstre_y,
                                    6.0,
                                    box_size,
                                    [0.15, 0.15, 0.2, 0.9],
                                );
                                let fill_m = box_size * ratio_m;
                                m.ui_rect(
                                    monstre_x,
                                    monstre_y + (box_size - fill_m),
                                    6.0,
                                    fill_m,
                                    [0.2, 0.8, 0.3, 0.95],
                                );
                            }
                            Module::FinDeTour => {
                                let (x0, y0) = etat.position;
                                let w = etat.taille.0;
                                let label = if self.partie.placement_termine {
                                    "Fin de tour"
                                } else {
                                    "Prêt"
                                };
                                let bx = x0 + 12.0;
                                let by = y0 + etat.hauteur_barre() + 12.0;
                                let bw = (w - 24.0).max(40.0);
                                let bh = 32.0;
                                let (mx, my) = self.mouse_pos;
                                let survol = mx >= bx && mx <= bx + bw && my >= by && my <= by + bh;
                                let est_son_tour = !self.partie.combat_termine
                                    && (if self.partie.placement_termine {
                                        self.partie.etat.est_tour_joueur()
                                    } else {
                                        true
                                    });
                                let couleur_fond = if !est_son_tour {
                                    [0.35, 0.35, 0.35, 0.95]
                                } else if survol {
                                    [0.32, 0.62, 0.38, 0.95]
                                } else {
                                    [0.2, 0.45, 0.25, 0.95]
                                };
                                m.ui_rect(bx, by, bw, bh, couleur_fond);
                                let tw = m.ui_text_largeur(label, 14.0);
                                let tx = bx + (bw - tw) / 2.0;
                                let ty = by + m.ui_decalage_vertical(14.0, bh);
                                m.ui_text(tx, ty, label, 14.0, [1.0, 1.0, 1.0, 1.0]);
                                etat.enregistrer_min_contenu(90.0, 56.0);
                            }
                            Module::Quetes
                            | Module::Metiers
                            | Module::Succes
                            | Module::Encyclopedie
                            | Module::Contacts
                            | Module::Guilde
                            | Module::Boutique
                            | Module::Cosmetiques => {
                                let (x0, y0) = etat.position;
                                let (titre, ligne) = match etat.module {
                                    Module::Quetes => {
                                        ("Quêtes en cours", "(aucune quête pour le moment)")
                                    }
                                    Module::Metiers => ("Métiers", "(aucun métier appris)"),
                                    Module::Succes => ("Succès", "(aucun succès débloqué)"),
                                    Module::Encyclopedie => ("Encyclopédie", "(contenu à venir)"),
                                    Module::Contacts => ("Contacts", "(aucun contact)"),
                                    Module::Guilde => ("Guilde", "(aucune guilde)"),
                                    Module::Boutique => ("Boutique", "(bientôt disponible)"),
                                    _ => ("Cosmétiques", "(bientôt disponible)"),
                                };
                                m.ui_text(
                                    x0 + 24.0,
                                    y0 + etat.hauteur_barre() + 12.0,
                                    titre,
                                    18.0,
                                    [1.0, 0.84, 0.0, 1.0],
                                );
                                m.ui_text(x0 + 24.0, y0 + 70.0, ligne, 14.0, [0.6, 0.6, 0.6, 1.0]);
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
                            let (tx, ty, tw, th) =
                                ModulesHud::rect_curseur_taille_badges((mx, my, mw, mh));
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
                            let survole =
                                sx >= mx && sx <= mx + mw && sy >= iy && sy <= iy + item_h;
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
                        bouton.dessiner_etat(m, *actif, bouton.contient(mx, my));
                        if bouton.contient(mx, my) {
                            survole_fixe = Some(*module);
                        }
                    }
                    if let Some(module) = survole_fixe {
                        let texte = module.description_bouton();
                        if !texte.is_empty() {
                            Self::dessiner_infobulle_survol(m, mx, my, texte);
                        }
                    }
                    // Bouton Menu Principal en haut à droite.
                    let sw = m.size.width as f32;
                    let sh = m.size.height as f32;
                    let btn_w = 150.0f32;
                    let btn_h = 30.0f32;
                    let bx = sw - btn_w - 10.0;
                    let by = 10.0f32;
                    let survol_menu = mx >= bx && mx <= bx + btn_w && my >= by && my <= by + btn_h;
                    let fond_menu = if survol_menu {
                        [0.26, 0.3, 0.52, 0.95]
                    } else {
                        [0.18, 0.18, 0.28, 0.95]
                    };
                    m.ui_rect(bx, by, btn_w, btn_h, fond_menu);
                    if survol_menu {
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
                            let survole = mx >= px + 10.0
                                && mx <= px + pw - 10.0
                                && my >= byb
                                && my <= byb + bth;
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
                            let survole = mmx >= tx
                                && mmx <= tx + tab_w
                                && mmy >= tab_y
                                && mmy <= tab_y + tab_h;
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
                                if ouvert && self.options_onglet == 1 && *c == "Menus" {
                                    cy += 2.0 * 28.0 + 6.0;
                                }
                                if ouvert && self.options_onglet == 1 && *c == "Combat" {
                                    cy += 2.0 * 28.0 + 6.0;
                                }
                                if ouvert
                                    && self.options_onglet == 1
                                    && *c == "Barre de raccourcis rapide"
                                {
                                    cy += 37.0 * 28.0 + 6.0;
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
                                        let field_color =
                                            Self::couleur_champ(champ_actif, survole_champ);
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
                                        m.ui_text(
                                            b1x + 7.0,
                                            row_y + 4.0,
                                            "R",
                                            13.0,
                                            [1.0, 1.0, 1.0, 1.0],
                                        );
                                        m.ui_text(
                                            b2x + 7.0,
                                            row_y + 4.0,
                                            "X",
                                            13.0,
                                            [1.0, 1.0, 1.0, 1.0],
                                        );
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
                                        let field_color =
                                            Self::couleur_champ(champ_actif, survole_champ);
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
                                        m.ui_text(
                                            b1x + 7.0,
                                            row_y + 4.0,
                                            "R",
                                            13.0,
                                            [1.0, 1.0, 1.0, 1.0],
                                        );
                                        m.ui_text(
                                            b2x + 7.0,
                                            row_y + 4.0,
                                            "X",
                                            13.0,
                                            [1.0, 1.0, 1.0, 1.0],
                                        );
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
                                        let field_color =
                                            Self::couleur_champ(champ_actif, survole_champ);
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
                                        m.ui_text(
                                            b1x + 7.0,
                                            row_y + 4.0,
                                            "R",
                                            13.0,
                                            [1.0, 1.0, 1.0, 1.0],
                                        );
                                        m.ui_text(
                                            b2x + 7.0,
                                            row_y + 4.0,
                                            "X",
                                            13.0,
                                            [1.0, 1.0, 1.0, 1.0],
                                        );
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
                                        let field_color =
                                            Self::couleur_champ(champ_actif, survole_champ);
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
                                        m.ui_text(
                                            b1x + 7.0,
                                            row_y + 4.0,
                                            "R",
                                            13.0,
                                            [1.0, 1.0, 1.0, 1.0],
                                        );
                                        m.ui_text(
                                            b2x + 7.0,
                                            row_y + 4.0,
                                            "X",
                                            13.0,
                                            [1.0, 1.0, 1.0, 1.0],
                                        );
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
                            if ouvert
                                && self.options_onglet == 1
                                && *c == "Barre de raccourcis rapide"
                            {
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
                                        let field_color =
                                            Self::couleur_champ(champ_actif, survole_champ);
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
                                        m.ui_text(
                                            b1x + 7.0,
                                            row_y + 4.0,
                                            "R",
                                            13.0,
                                            [1.0, 1.0, 1.0, 1.0],
                                        );
                                        m.ui_text(
                                            b2x + 7.0,
                                            row_y + 4.0,
                                            "X",
                                            13.0,
                                            [1.0, 1.0, 1.0, 1.0],
                                        );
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
                                        let champ_actif =
                                            self.options_raccourci_actif == Some(16 + i);
                                        let field_color =
                                            Self::couleur_champ(champ_actif, survole_champ);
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
                                        m.ui_text(
                                            b1x + 7.0,
                                            row_y + 4.0,
                                            "R",
                                            13.0,
                                            [1.0, 1.0, 1.0, 1.0],
                                        );
                                        m.ui_text(
                                            b2x + 7.0,
                                            row_y + 4.0,
                                            "X",
                                            13.0,
                                            [1.0, 1.0, 1.0, 1.0],
                                        );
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
                                        let champ_actif =
                                            self.options_raccourci_actif == Some(28 + i);
                                        let field_color =
                                            Self::couleur_champ(champ_actif, survole_champ);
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
                                        m.ui_text(
                                            b1x + 7.0,
                                            row_y + 4.0,
                                            "R",
                                            13.0,
                                            [1.0, 1.0, 1.0, 1.0],
                                        );
                                        m.ui_text(
                                            b2x + 7.0,
                                            row_y + 4.0,
                                            "X",
                                            13.0,
                                            [1.0, 1.0, 1.0, 1.0],
                                        );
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
                        let survol_fermer =
                            mmx >= bx && mmx <= bx + bw && mmy >= by && mmy <= by + bh;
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

                // Rendu
                if let Some(m) = self.moteur.as_mut() {
                    let mut cases = Vec::new();
                    let h = self.carte.hauteur as i32;
                    for y in 0..(self.carte.hauteur as i32) {
                        for x in 0..(self.carte.largeur as i32) {
                            let t = self
                                .carte
                                .case(&Position::nouveau(x, y))
                                .unwrap_or(TypeCase::Herbe);
                            cases.push((x, (h - 1) - y, t));
                        }
                    }
                    let joueur_render = (self.hero_visuel.0, (h - 1) as f32 - self.hero_visuel.1);
                    let monstre_render = match self.mode {
                        Mode::Exploration => self
                            .monstre_pos
                            .map(|p| (p.x as f32, (h - 1) as f32 - p.y as f32)),
                        Mode::Combat => Some((
                            self.monstre_visuel.0,
                            (h - 1) as f32 - self.monstre_visuel.1,
                        )),
                        Mode::Multijoueur => None,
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
                    if self.mode == Mode::Combat
                        && !self.partie.combat_termine
                        && !self.partie.placement_termine
                    {
                        for p in self.partie.cases_de_placement_heros(&self.carte) {
                            surbrillance.push((p.x, (h - 1) - p.y));
                        }
                        couleur_surbrillance = [0.20, 0.40, 0.90];
                        for p in self.partie.cases_de_placement_monstre(&self.carte) {
                            surbrillance2.push((p.x, (h - 1) - p.y));
                        }
                        couleur_surbrillance2 = [0.90, 0.20, 0.20];
                    } else if self.mode == Mode::Combat
                        && !self.partie.combat_termine
                        && self.partie.placement_termine
                        && self.partie.etat.est_tour_joueur()
                    {
                        if self.sort_selectionne {
                            // Pendant un déplacement en cours, la portée (PO) est
                            // affichée sur la case d'arrivée finale (voir bloc
                            // plus bas) : on évite un double halo autour de la
                            // position intermédiaire du héros.
                            if !self.anim_en_cours {
                                for p in self.partie.cases_de_sort(&self.carte) {
                                    surbrillance.push((p.x, (h - 1) - p.y));
                                }
                                // Portée (PO) : violet, couleur du badge PO.
                                couleur_surbrillance = [0.54, 0.24, 0.82];
                            }
                        } else {
                            for p in self.partie.cases_de_deplacement(&self.carte) {
                                surbrillance.push((p.x, (h - 1) - p.y));
                            }
                            couleur_surbrillance = [0.30, 0.62, 0.16];
                        }
                    }
                    // Case survolée par la souris : mise en surbrillance si elle
                    // fait partie de la zone active (PM / sort / placement).
                    if let Some(pos_brut) =
                        App::case_sous_souris(m, self.mouse_pos.0, self.mouse_pos.1)
                    {
                        let pos = Position::nouveau(
                            pos_brut.x,
                            self.carte.hauteur as i32 - 1 - pos_brut.y,
                        );
                        if self.carte.est_dans(&pos) {
                            let dans_zone = if self.mode == Mode::Combat
                                && !self.partie.combat_termine
                                && !self.partie.placement_termine
                            {
                                self.partie
                                    .cases_de_placement_heros(&self.carte)
                                    .contains(&pos)
                            } else if self.mode == Mode::Combat
                                && !self.partie.combat_termine
                                && self.partie.placement_termine
                                && self.partie.etat.est_tour_joueur()
                            {
                                if self.sort_selectionne {
                                    self.partie.cases_de_sort(&self.carte).contains(&pos)
                                } else {
                                    self.partie.cases_de_deplacement(&self.carte).contains(&pos)
                                }
                            } else {
                                false
                            };
                            if dans_zone {
                                if self.mode == Mode::Combat
                                    && !self.partie.combat_termine
                                    && !self.partie.placement_termine
                                {
                                    survol.push((pos.x, (h - 1) - pos.y));
                                    couleur_survol = [0.40, 0.70, 1.00];
                                } else if self.sort_selectionne {
                                    // Prévisualisation en rouge de la zone d'effet du sort
                                    // centrée sur la case survolée (sans tuile orange).
                                    for p in cases_dans_zone(
                                        &pos,
                                        &self.partie.sort.forme,
                                        self.partie.sort.taille_zone,
                                        &self.carte,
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
                    if self.sort_selectionne && self.anim_en_cours {
                        // Case d'arrivée finale : celle cliquée pour le
                        // déplacement (ou la nouvelle cible en attente), pas la
                        // position intermédiaire du héros.
                        let dest = self.cible_en_attente.unwrap_or_else(|| {
                            self.chemin_anim
                                .last()
                                .copied()
                                .unwrap_or(self.partie.pos_heros)
                        });
                        for p in cases_dans_zone(
                            &dest,
                            &self.partie.sort.forme,
                            self.partie.sort.taille_zone,
                            &self.carte,
                        ) {
                            surbrillance2.push((p.x, (h - 1) - p.y));
                        }
                        couleur_surbrillance2 = [0.90, 0.20, 0.20];
                        // Prévisualisation de la PO (portée de lancement) sur la
                        // case d'arrivée finale : mêmes cases que si le héros
                        // était déjà à destination.
                        for p in self.partie.cases_de_sort_depuis(&self.carte, &dest) {
                            surbrillance.push((p.x, (h - 1) - p.y));
                        }
                        couleur_surbrillance = [0.54, 0.24, 0.82];
                    }
                    // Sorties de la carte courante.
                    let sorties: Vec<(i32, i32)> = self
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

                if let Some(w) = self.window.as_ref() {
                    w.request_redraw();
                }
                self.mettre_a_jour_titre();
            
    }

}
