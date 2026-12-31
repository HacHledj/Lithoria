use super::*;

impl App {
    pub fn traiter_modifiers(&mut self, m: winit::event::Modifiers) {
        self.ctrl_down = m.state().control_key();
        self.shift_down = m.state().shift_key();
        self.alt_down = m.state().alt_key();
        if self.ctrl_down && self.modules.en_glissement() {
            self.modules.annuler_apercu();
        }
    }

    pub fn traiter_clavier_presse(
        &mut self,
        code: winit::keyboard::KeyCode,
        text: Option<winit::keyboard::SmolStr>,
    ) {
        if self.traiter_clavier_chat(code, text.clone()) {
            return;
        }
        if self.traiter_clavier_raccourci(code, text.clone()) {
            return;
        }
        self.traiter_clavier_jeu_dispatcher(code, text);
    }

    pub fn traiter_clavier_relache(&mut self, code: winit::keyboard::KeyCode) {
        if code == KeyCode::ControlLeft || code == KeyCode::ControlRight {
            self.ctrl_down = false;
            if self.modules.en_glissement() {
                self.modules.annuler_apercu();
            }
        }
        if code == KeyCode::ShiftLeft || code == KeyCode::ShiftRight {
            self.shift_down = false;
        }
        if code == KeyCode::AltLeft || code == KeyCode::AltRight {
            self.alt_down = false;
        }
    }

    pub fn traiter_molette(&mut self, delta: winit::event::MouseScrollDelta) {
        let dy = match delta {
            winit::event::MouseScrollDelta::LineDelta(_, y) => y * 120.0,
            winit::event::MouseScrollDelta::PixelDelta(p) => p.y as f32,
        };
        // Défilement du contenu de la fenêtre Options si la souris est dessus.
        if self.options_ouvert {
            let (sw, sh) = self
                .moteur
                .as_ref()
                .map(|m| (m.size.width as f32, m.size.height as f32))
                .unwrap_or((1280.0, 720.0));
            let pw = 520.0f32;
            let ph = 760.0f32;
            let px = (sw - pw) / 2.0;
            let py = (sh - ph) / 2.0;
            let (mx, my) = self.mouse_pos;
            if mx >= px && mx <= px + pw && my >= py && my <= py + ph {
                self.options_scroll -= dy;
                let visible_h = ph - 132.0;
                let max_scroll = (self.options_contenu_hauteur - visible_h).max(0.0);
                if self.options_scroll < 0.0 {
                    self.options_scroll = 0.0;
                }
                if self.options_scroll > max_scroll {
                    self.options_scroll = max_scroll;
                }
                self.mettre_a_jour_titre();
                return;
            }
        }
        // Défilement du module Chat si la souris est dessus.
        if self.modules.get(Module::Chat).visible {
            let etat = self.modules.get(Module::Chat);
            let (cx, cy) = etat.position;
            let (cw, ch) = etat.taille;
            let (mx, my) = self.mouse_pos;
            if mx >= cx && mx <= cx + cw && my >= cy && my <= cy + ch {
                self.chat_auto_scroll = false;
                self.chat_scroll -= dy;
                if self.chat_scroll < 0.0 {
                    self.chat_scroll = 0.0;
                }
                if self.chat_scroll > self.chat_max_scroll {
                    self.chat_scroll = self.chat_max_scroll;
                }
                if self.chat_max_scroll <= 0.0 || self.chat_scroll >= self.chat_max_scroll - 0.5 {
                    self.chat_auto_scroll = true;
                }
                self.mettre_a_jour_titre();
                return;
            }
        }
        // Le zoom à la molette est ignoré si un modificateur est maintenu.
        if self.ctrl_down || self.shift_down || self.alt_down {
            return;
        }
        if !self.zoom_molette_actif {
            return;
        }
        self.zoomer_camera(dy);
        if let Some(m) = self.moteur.as_mut() {
            let px = self.sim.hero_visuel.0;
            let pz = (self.sim.carte.hauteur as f32 - 1.0) - self.sim.hero_visuel.1;
            m.camera.target = Vec3::new(px, 0.0, pz);
            let d = 8.0 * self.zoom_camera;
            m.camera.position = Vec3::new(px, d, pz + d);
        }
    }

    pub fn traiter_clic_souris_relache(&mut self, button: winit::event::MouseButton) {
        if matches!(button, winit::event::MouseButton::Right) {
            self.souris_droite_maintenue = false;
        }
        if matches!(button, winit::event::MouseButton::Left) {
            self.chat_scroll_dragging = false;
            self.options_scroll_dragging = false;
            if self.options_slider_zoom_actif || self.options_slider_rotation_actif {
                self.sauvegarder_options_generales();
            }
            self.options_slider_zoom_actif = false;
            self.options_slider_rotation_actif = false;
            // Fin du glisser-déposer d'un sort.
            if let Some(d) = self.drag_sort.take() {
                let (mx, my) = self.mouse_pos;
                let dragging = self.sort_dragging;
                self.sort_dragging = false;
                if dragging {
                    // Déterminer la case de la barre sous la souris.
                    let mut cible: Option<usize> = None;
                    let etat_barre = self.modules.get(Module::BarreSortsObjets);
                    if etat_barre.visible {
                        let (x0, y0) = etat_barre.position;
                        let cell = 30.0_f32;
                        let gap = 4.0_f32;
                        for row in 0..3usize {
                            for i in 0..12usize {
                                let cx = x0 + 8.0 + i as f32 * (cell + gap);
                                let cy = y0
                                    + etat_barre.hauteur_barre()
                                    + 6.0
                                    + row as f32 * (cell + gap);
                                if mx >= cx && mx <= cx + cell && my >= cy && my <= cy + cell {
                                    cible = Some(row * 12 + i);
                                    break;
                                }
                            }
                            if cible.is_some() {
                                break;
                            }
                        }
                    }
                    if cible.is_none() {
                        let etat_barre2 = self.modules.get(Module::BarreSortsObjets2);
                        if etat_barre2.visible {
                            let (x0, y0) = etat_barre2.position;
                            let cell = 30.0_f32;
                            let gap = 4.0_f32;
                            for row in 0..3usize {
                                for i in 0..12usize {
                                    let cx = x0 + 8.0 + i as f32 * (cell + gap);
                                    let cy = y0
                                        + etat_barre2.hauteur_barre()
                                        + 6.0
                                        + row as f32 * (cell + gap);
                                    if mx >= cx && mx <= cx + cell && my >= cy && my <= cy + cell {
                                        cible = Some(36 + row * 12 + i);
                                        break;
                                    }
                                }
                                if cible.is_some() {
                                    break;
                                }
                            }
                        }
                    }
                    match cible {
                        Some(i) => {
                            let dst_row = i / 12;
                            let dst_idx = i % 12;
                            match d.source {
                                DragSource::Panneau => {
                                    *self.barre_slot_mut(dst_row, dst_idx) = Some(d.nom.clone());
                                }
                                DragSource::Barre(j) => {
                                    let src_row = j / 12;
                                    let src_idx = j % 12;
                                    // Déplace le sort vers la cible (ou l'échange si elle
                                    // est occupée) : la source est toujours vidée si la
                                    // cible est vide, sans duplication.
                                    self.echanger_slots_barre(src_row, src_idx, dst_row, dst_idx);
                                }
                            }
                        }
                        None => {
                            // Retirer si la source est la barre.
                            if let DragSource::Barre(j) = d.source {
                                *self.barre_slot_mut(j / 12, j % 12) = None;
                            }
                        }
                    }
                    self.sauvegarder_barre_sorts();
                    self.mettre_a_jour_titre();
                } else {
                    // Pas de déplacement : clic simple. Sélection de sort en combat si barre.
                    if self.sim.mode == Mode::Combat
                        && !self.sim.partie.combat_termine
                        && self.sim.partie.placement_termine
                        && let DragSource::Barre(i) = d.source
                    {
                        let nom_opt = self.barre_slot(i / 12, i % 12);
                        if let Some(nom) = nom_opt {
                            let lancable = self
                                .sim
                                .partie
                                .sorts
                                .iter()
                                .find(|x| x.nom == nom)
                                .map(|so| self.sim.partie.sort_lancable(so))
                                .unwrap_or(false);
                            if lancable {
                                if self.sort_selectionne && self.sim.partie.sort.nom == nom {
                                    self.sort_selectionne = false;
                                } else {
                                    if let Some(sort) =
                                        self.sim.partie.sorts.iter().find(|x| x.nom == nom)
                                    {
                                        self.sim.partie.sort = sort.clone();
                                        self.sim.partie.carac_lanceur = self
                                            .sim
                                            .heros
                                            .stats()
                                            .caracteristiques
                                            .get(self.sim.partie.sort.caracteristique);
                                    }
                                    self.sort_selectionne = true;
                                }
                                self.mettre_a_jour_titre();
                            }
                        }
                    }
                }
            }
            self.modules.fin_glissement();
            self.modules.fin_redimensionnement();
            self.curseur_taille_badges_actif = false;
            self.sauvegarder_preferences();
        }
    }

    pub fn traiter_mouvement_souris(&mut self, position: winit::dpi::PhysicalPosition<f64>) {
        let prev_x = self.mouse_pos.0;
        self.mouse_pos = (position.x as f32, position.y as f32);
        if self.rotation_camera_active
            && self.rotation_camera_clic_droit
            && self.souris_droite_maintenue
            && !self.options_ouvert
            && !self.menu_principal_ouvert
        {
            let delta = self.mouse_pos.0 - prev_x;
            let sign = if self.rotation_camera_inversee {
                -1.0
            } else {
                1.0
            };
            self.camera_yaw += delta * self.rotation_camera_sensibilite * 0.005 * sign;
        }
        // Mise à jour du glisser-déposer de sort.
        if let Some(d) = self.drag_sort.as_mut() {
            let (mx, my) = self.mouse_pos;
            if (mx - self.drag_start.0).abs() > 4.0 || (my - self.drag_start.1).abs() > 4.0 {
                self.sort_dragging = true;
            }
            d.mx = mx;
            d.my = my;
        }
        // Glissement de la barre de défilement du chat.
        // Glissement des curseurs de sensibilité (Options > Général > Jeu).
        if self.options_slider_zoom_actif {
            let (sw, _) = self.moteur.as_ref().map_or((1280.0, 720.0), |m| {
                (m.size.width as f32, m.size.height as f32)
            });
            let pw = 520.0f32;
            let px = (sw - pw) / 2.0;
            let fx = px + 200.0;
            let fw = pw - 272.0;
            let ratio = ((self.mouse_pos.0 - fx) / fw).clamp(0.0, 1.0);
            self.zoom_molette_sensibilite = 0.5 + ratio * 1.5;
        }
        if self.options_slider_rotation_actif {
            let (sw, _) = self.moteur.as_ref().map_or((1280.0, 720.0), |m| {
                (m.size.width as f32, m.size.height as f32)
            });
            let pw = 520.0f32;
            let px = (sw - pw) / 2.0;
            let fx = px + 200.0;
            let fw = pw - 272.0;
            let ratio = ((self.mouse_pos.0 - fx) / fw).clamp(0.0, 1.0);
            self.rotation_camera_sensibilite = 0.5 + ratio * 1.5;
        }
        if self.chat_scroll_dragging {
            let total_h = self.chat_msg_h + self.chat_max_scroll;
            if total_h > 0.0 && self.chat_track_h > 0.0 {
                let thumb_h = (self.chat_msg_h / total_h * self.chat_track_h).max(20.0);
                if self.chat_track_h > thumb_h && self.chat_max_scroll > 0.0 {
                    let thumb_top = self.mouse_pos.1 - self.chat_scroll_grab_offset;
                    let rel = (thumb_top - self.chat_track_y) / (self.chat_track_h - thumb_h);
                    let rel = rel.clamp(0.0, 1.0);
                    self.chat_scroll = rel * self.chat_max_scroll;
                    self.chat_auto_scroll = self.chat_scroll >= self.chat_max_scroll - 0.5;
                }
            }
        }
        // Glissement de la barre de défilement des Options.
        if self.options_scroll_dragging {
            let total_h = self.options_contenu_hauteur;
            let visible_h = self.options_track_h;
            let max_scroll = (total_h - visible_h).max(0.0);
            if max_scroll > 0.0 && visible_h > 0.0 {
                let ratio = visible_h / total_h;
                let bar_h = (visible_h * ratio).max(20.0);
                if visible_h > bar_h {
                    let thumb_top = self.mouse_pos.1 - self.options_scroll_grab_offset;
                    let rel = (thumb_top - self.options_track_y) / (visible_h - bar_h);
                    let rel = rel.clamp(0.0, 1.0);
                    self.options_scroll = rel * max_scroll;
                }
            }
        }
        // Détection du sort survolé (infobulle) dans la barre de sorts (combat et exploration).
        // Pas d'infobulle pendant un glisser-déposer : seulement au survol.
        self.sort_survole = None;
        {
            let etat = self.modules.get(Module::BarreSortsObjets);
            let (mxg, myg) = self.mouse_pos;
            if etat.visible
                && self.drag_sort.is_none()
                && !self.options_ouvert
                && !self.menu_principal_ouvert
                && self.modules.sous(mxg, myg) == Some(Module::BarreSortsObjets)
            {
                let (x0, y0) = etat.position;
                let cell = 30.0_f32;
                let gap = 4.0_f32;
                for row in 0..3usize {
                    for i in 0..12usize {
                        let cx = x0 + 8.0 + i as f32 * (cell + gap);
                        let cy = y0 + etat.hauteur_barre() + 6.0 + row as f32 * (cell + gap);
                        let mx = self.mouse_pos.0;
                        let my = self.mouse_pos.1;
                        let arr = match row {
                            0 => &self.barre_sorts,
                            1 => &self.barre_sorts2,
                            _ => &self.barre_sorts3,
                        };
                        if mx >= cx
                            && mx <= cx + cell
                            && my >= cy
                            && my <= cy + cell
                            && arr[i].is_some()
                        {
                            self.sort_survole = Some(row * 12 + i);
                        }
                    }
                }
            }
        }
        // Deuxième barre de sorts.
        {
            let etat = self.modules.get(Module::BarreSortsObjets2);
            let (mxg, myg) = self.mouse_pos;
            if etat.visible
                && self.drag_sort.is_none()
                && !self.options_ouvert
                && !self.menu_principal_ouvert
                && self.modules.sous(mxg, myg) == Some(Module::BarreSortsObjets2)
            {
                let (x0, y0) = etat.position;
                let cell = 30.0_f32;
                let gap = 4.0_f32;
                for row in 0..3usize {
                    for i in 0..12usize {
                        let cx = x0 + 8.0 + i as f32 * (cell + gap);
                        let cy = y0 + etat.hauteur_barre() + 6.0 + row as f32 * (cell + gap);
                        let mx = self.mouse_pos.0;
                        let my = self.mouse_pos.1;
                        let arr = match row {
                            0 => &self.barre_sorts4,
                            1 => &self.barre_sorts5,
                            _ => &self.barre_sorts6,
                        };
                        if mx >= cx
                            && mx <= cx + cell
                            && my >= cy
                            && my <= cy + cell
                            && arr[i].is_some()
                        {
                            self.sort_survole = Some(36 + row * 12 + i);
                        }
                    }
                }
            }
        }
        // Détection du sort survolé dans le panneau Sorts.
        self.sort_survole_panneau = None;
        let etat_panneau = self.modules.get(Module::Sorts);
        let (mxp, myp) = self.mouse_pos;
        if etat_panneau.visible
            && self.drag_sort.is_none()
            && !self.options_ouvert
            && !self.menu_principal_ouvert
            && self.modules.sous(mxp, myp) == Some(Module::Sorts)
        {
            let (x0, y0) = etat_panneau.position;
            let entry_w = 120.0_f32;
            let entry_h = 34.0_f32;
            let gap = 4.0_f32;
            let cols = 3usize;
            let liste = self.sorts_panneau_actifs();
            for (i, _s) in liste.iter().enumerate() {
                let col = i % cols;
                let row = i / cols;
                let cx = x0 + 24.0 + col as f32 * (entry_w + gap);
                let cy =
                    y0 + etat_panneau.hauteur_barre() + 12.0 + 40.0 + row as f32 * (entry_h + gap);
                let mx = self.mouse_pos.0;
                let my = self.mouse_pos.1;
                if mx >= cx && mx <= cx + entry_w && my >= cy && my <= cy + entry_h {
                    self.sort_survole_panneau = Some(i);
                }
            }
        }
        // Détection de l'objet survolé (infobulle) dans le panneau Inventaire.
        self.objet_survole = None;
        self.equipement_survole = None;
        let etat_inv = self.modules.get(Module::Inventaire);
        let (mxi, myi) = self.mouse_pos;
        if etat_inv.visible
            && self.drag_sort.is_none()
            && !self.options_ouvert
            && !self.menu_principal_ouvert
            && self.modules.sous(mxi, myi) == Some(Module::Inventaire)
        {
            let (x0, y0) = etat_inv.position;
            let cell = 45.0_f32;
            let gap = 4.0_f32;
            let cols = 5usize;
            let mx = self.mouse_pos.0;
            let my = self.mouse_pos.1;
            for (i, _o) in self.sim.heros.inventaire.iter().enumerate() {
                let cx = x0 + 360.0 + (i % cols) as f32 * (cell + gap);
                let cy = y0 + 70.0 + (i / cols) as f32 * (cell + gap);
                if mx >= cx && mx <= cx + cell && my >= cy && my <= cy + cell {
                    self.objet_survole = Some(i);
                }
            }
            for (empl, sx, sy) in App::positions_slots_equipement(x0, y0) {
                if mx >= sx
                    && mx <= sx + 45.0
                    && my >= sy
                    && my <= sy + 45.0
                    && self.sim.heros.equipement.lire(empl).is_some()
                {
                    self.equipement_survole = Some(empl);
                }
            }
        }
        if self.curseur_taille_badges_actif
            && let Some(module) = self.modules.menu_options_ouvert()
            && module == Module::VieCaracteristiques
        {
            let (sw, sh) = self.moteur.as_ref().map_or((1280.0, 720.0), |m| {
                (m.size.width as f32, m.size.height as f32)
            });
            let menu = self.modules.rect_menu_options(module, sw, sh);
            let valeur = ModulesHud::valeur_curseur_taille_badges(self.mouse_pos.0, menu);
            self.modules.get_mut(module).definir_taille_badges(valeur);
        }
        if self.modules.en_redimensionnement() {
            let (sw, sh) = self
                .moteur
                .as_ref()
                .map_or((f32::INFINITY, f32::INFINITY), |m| {
                    (m.size.width as f32, m.size.height as f32)
                });
            self.modules
                .redimensionner(self.mouse_pos.0, self.mouse_pos.1, sw, sh);
        } else if self.modules.en_glissement() {
            let (sw, sh) = self
                .moteur
                .as_ref()
                .map_or((f32::INFINITY, f32::INFINITY), |m| {
                    (m.size.width as f32, m.size.height as f32)
                });
            self.modules
                .glisser(self.mouse_pos.0, self.mouse_pos.1, sw, sh, !self.ctrl_down);
        }
        // Curseur adapté aux poignées de redimensionnement.
        if !self.modules.en_redimensionnement()
            && !self.modules.en_glissement()
            && let Some(window) = self.window.as_ref()
        {
            if let Some(poignee) = self
                .modules
                .poignee_sous(self.mouse_pos.0, self.mouse_pos.1)
            {
                use winit::window::CursorIcon;
                let icon = match poignee {
                    mon_jeu_dragon::modules::PoigneeRedimensionnement::Gauche
                    | mon_jeu_dragon::modules::PoigneeRedimensionnement::Droite => {
                        CursorIcon::EwResize
                    }
                    mon_jeu_dragon::modules::PoigneeRedimensionnement::Haut
                    | mon_jeu_dragon::modules::PoigneeRedimensionnement::Bas => {
                        CursorIcon::NsResize
                    }
                    mon_jeu_dragon::modules::PoigneeRedimensionnement::HautGauche
                    | mon_jeu_dragon::modules::PoigneeRedimensionnement::BasDroite => {
                        CursorIcon::NwseResize
                    }
                    mon_jeu_dragon::modules::PoigneeRedimensionnement::HautDroite
                    | mon_jeu_dragon::modules::PoigneeRedimensionnement::BasGauche => {
                        CursorIcon::NeswResize
                    }
                };
                window.set_cursor(icon);
            } else {
                window.set_cursor(winit::window::CursorIcon::Default);
            }
        }
    }

    pub fn traiter_clic_souris_presse(
        &mut self,
        button: winit::event::MouseButton,
        event_loop: &ActiveEventLoop,
    ) {
        if matches!(button, winit::event::MouseButton::Right)
            && self.rotation_camera_active
            && self.rotation_camera_clic_droit
        {
            self.souris_droite_maintenue = true;
        }
        let (mx, my) = self.mouse_pos;
        if matches!(button, winit::event::MouseButton::Left) {
            self.sim.chat_saisie_active = false;
            self.champ_carac = None;
            self.texte_champ.clear();
            self.champ_nouveau = false;
        }
        self.gerer_deselection_sort(button, mx, my);
        if self.traiter_clic_menu_principal(button, mx, my, event_loop) {
            return;
        }
        if self.traiter_clic_options(button, mx, my) {
            return;
        }
        if self.traiter_clic_canaux_chat(button, mx, my) {
            return;
        }
        self.traiter_clic_moteur(button, mx, my);
    }
    fn gerer_deselection_sort(&mut self, button: winit::event::MouseButton, mx: f32, my: f32) {
        if matches!(button, winit::event::MouseButton::Left) && self.sort_selectionne {
            let mut case_valide = false;
            let sur_panneau = self.modules.sous(mx, my).is_some()
                || self.options_ouvert
                || self.menu_principal_ouvert;
            if !sur_panneau
                && self.sim.mode == Mode::Combat
                && !self.sim.partie.combat_termine
                && self.sim.partie.placement_termine
                && self.sim.partie.etat.est_tour_joueur()
                && self.sim.partie.sort_lancable(&self.sim.partie.sort)
                && let Some(m) = self.moteur.as_ref()
                && let Some(pos_brut) = Self::case_sous_souris(m, mx, my)
            {
                let pos =
                    Position::nouveau(pos_brut.x, self.sim.carte.hauteur as i32 - 1 - pos_brut.y);
                if self.sim.carte.est_dans(&pos) {
                    let valides = self.sim.partie.cases_de_sort(&self.sim.carte);
                    case_valide = valides.contains(&pos);
                }
            }
            if self.options_ouvert {
                let (sw, sh) = self
                    .moteur
                    .as_ref()
                    .map(|m| (m.size.width as f32, m.size.height as f32))
                    .unwrap_or((1280.0, 720.0));
                let pw = 520.0f32;
                let ph = 760.0f32;
                let px = (sw - pw) / 2.0;
                let py = (sh - ph) / 2.0;
                if mx >= px && mx <= px + pw && my >= py && my <= py + ph {
                    case_valide = false;
                }
            }
            if !case_valide {
                self.sort_selectionne = false;
                self.mettre_a_jour_titre();
            }
        }
    }

    fn traiter_clic_menu_principal(
        &mut self,
        button: winit::event::MouseButton,
        mx: f32,
        my: f32,
        event_loop: &ActiveEventLoop,
    ) -> bool {
        if matches!(button, winit::event::MouseButton::Left) {
            let (sw, sh) = self
                .moteur
                .as_ref()
                .map(|m| (m.size.width as f32, m.size.height as f32))
                .unwrap_or((1280.0, 720.0));
            if self.menu_principal_ouvert {
                let pw = 300.0f32;
                let btn_h = 40.0f32;
                let gap = 8.0f32;
                let labels = [
                    "Changer de personnage",
                    "Changer de serveur",
                    "Options",
                    "Quitter Lithoria",
                    "Revenir au jeu",
                ];
                let n = labels.len() as f32;
                let ph = n * btn_h + (n - 1.0) * gap + 20.0;
                let px = (sw - pw) / 2.0;
                let py = (sh - ph) / 2.0;
                for (i, label) in labels.iter().enumerate() {
                    let by = py + 10.0 + i as f32 * (btn_h + gap);
                    if mx >= px + 10.0 && mx <= px + pw - 10.0 && my >= by && my <= by + btn_h {
                        match *label {
                            "Revenir au jeu" => {
                                self.menu_principal_ouvert = false;
                            }
                            "Quitter Lithoria" => {
                                self.sauvegarder_preferences();
                                event_loop.exit();
                            }
                            "Options" => {
                                self.options_ouvert = true;
                                self.options_onglet = 0;
                                self.menu_principal_ouvert = false;
                                self.sim.chat_saisie_active = false;
                            }
                            _ => {
                                self.sim.message_jeu = format!("{} : bientôt disponible", label);
                                self.menu_principal_ouvert = false;
                            }
                        }
                        break;
                    }
                }
                return true;
            } else {
                let btn_w = 150.0f32;
                let btn_h = 30.0f32;
                let bx = sw - btn_w - 5.0;
                let by = 5.0f32;
                if mx >= bx && mx <= bx + btn_w && my >= by && my <= by + btn_h {
                    self.menu_principal_ouvert = true;
                    self.sim.chat_saisie_active = false;
                    return true;
                }
            }
        }
        false
    }

    fn traiter_clic_options(
        &mut self,
        button: winit::event::MouseButton,
        mx: f32,
        my: f32,
    ) -> bool {
        if self.options_ouvert && matches!(button, winit::event::MouseButton::Left) {
            // Valide le champ de raccourci actif avant tout autre traitement (désélection).
            self.valider_raccourci_actif();
            // Un champ de la fiche ou du chat ne garde pas le focus.
            self.sim.chat_saisie_active = false;
            self.champ_carac = None;
            self.texte_champ.clear();
            self.champ_nouveau = false;
            let (sw, sh) = self
                .moteur
                .as_ref()
                .map(|m| (m.size.width as f32, m.size.height as f32))
                .unwrap_or((1280.0, 720.0));
            let pw = 520.0f32;
            let ph = 760.0f32;
            let px = (sw - pw) / 2.0;
            let py = (sh - ph) / 2.0;
            // Onglets.
            let tab_y = py + 40.0;
            let tab_h = 28.0f32;
            let tab_w = (pw - 20.0) / 2.0;
            for i in 0..2usize {
                let tx = px + 10.0 + i as f32 * tab_w;
                if mx >= tx && mx <= tx + tab_w && my >= tab_y && my <= tab_y + tab_h {
                    self.options_onglet = i;
                    self.options_raccourci_actif = None;
                    self.options_texte_raccourci.clear();
                    self.options_raccourci_nouveau = false;
                    return true;
                }
            }
            // Clic sur la barre de défilement des Options : démarre le glissement.
            {
                let content_top = tab_y + tab_h + 8.0;
                let content_bottom = py + ph - 32.0 - 16.0 - 8.0;
                let visible_h = content_bottom - content_top;
                let track_x = px + pw - 14.0;
                let track_y = content_top;
                let track_h = visible_h;
                let total_h = self.options_contenu_hauteur;
                let max_scroll = (total_h - visible_h).max(0.0);
                if mx >= track_x
                    && mx <= track_x + 6.0
                    && my >= track_y
                    && my <= track_y + track_h
                    && max_scroll > 0.0
                {
                    let ratio = visible_h / total_h;
                    let bar_h = (visible_h * ratio).max(20.0);
                    let bar_y = track_y
                        + if max_scroll > 0.0 {
                            (self.options_scroll / max_scroll) * (visible_h - bar_h)
                        } else {
                            0.0
                        };
                    if my >= bar_y && my <= bar_y + bar_h {
                        // Saisie sur la barre : on conserve le décalage pour éviter le saut.
                        self.options_scroll_grab_offset = my - bar_y;
                        self.options_scroll_dragging = true;
                    } else {
                        // Clic sur la piste : défilement d'une page.
                        if my < bar_y {
                            self.options_scroll = (self.options_scroll - visible_h).max(0.0);
                        } else {
                            self.options_scroll = (self.options_scroll + visible_h).min(max_scroll);
                        }
                    }
                    return true;
                }
            }
            // Bouton Fermer (vérifié avant les catégories pour rester cliquable quel que soit le défilement).
            {
                let bw = 120.0f32;
                let bh = 32.0f32;
                let bx = px + (pw - bw) / 2.0;
                let by = py + ph - bh - 16.0;
                if mx >= bx && mx <= bx + bw && my >= by && my <= by + bh {
                    self.valider_raccourci_actif();
                    self.options_ouvert = false;
                    return true;
                }
            }
            // Clic sur une catégorie : afficher/masquer.
            {
                let cats: &[&str] = if self.options_onglet == 0 {
                    &["Jeu", "Interface", "Affichage", "Son"]
                } else {
                    &[
                        "Générale",
                        "Menus",
                        "Infobulle",
                        "Discussion",
                        "Options",
                        "Combat",
                        "Barre de raccourcis rapide",
                        "Divers",
                    ]
                };
                let content_top = tab_y + tab_h + 8.0;
                let scroll = self.options_scroll;
                let mut cy = content_top - scroll;
                for (idx, c) in cats.iter().enumerate() {
                    let header_y = cy;
                    if mx >= px + 16.0
                        && mx <= px + pw - 16.0
                        && my >= header_y
                        && my <= header_y + 24.0
                    {
                        if self.options_onglet == 0 {
                            self.options_cat_general[idx] = !self.options_cat_general[idx];
                        } else {
                            self.options_cat_raccourcis[idx] = !self.options_cat_raccourcis[idx];
                        }
                        return true;
                    }
                    cy += 30.0;
                    let ouvert = if self.options_onglet == 0 {
                        self.options_cat_general[idx]
                    } else {
                        self.options_cat_raccourcis[idx]
                    };
                    if ouvert && self.options_onglet == 0 && *c == "Jeu" {
                        // Zoom molette : activation (clic sur la valeur).
                        {
                            let fy = cy;
                            let fx = px + 200.0;
                            let fw = pw - 232.0;
                            if mx >= fx && mx <= fx + fw && my >= fy && my <= fy + 24.0 {
                                self.zoom_molette_actif = !self.zoom_molette_actif;
                                self.sauvegarder_options_generales();
                                return true;
                            }
                        }
                        // Zoom molette : sensibilité (curseur).
                        {
                            let fy = cy + 28.0;
                            let fx = px + 200.0;
                            let fw = pw - 272.0;
                            if mx >= fx && mx <= fx + fw && my >= fy && my <= fy + 24.0 {
                                self.options_slider_zoom_actif = true;
                                let ratio = ((mx - fx) / fw).clamp(0.0, 1.0);
                                self.zoom_molette_sensibilite = 0.5 + ratio * 1.5;
                                self.sauvegarder_options_generales();
                                return true;
                            }
                        }
                        // Rotation caméra : activation.
                        {
                            let fy = cy + 56.0;
                            let fx = px + 200.0;
                            let fw = pw - 232.0;
                            if mx >= fx && mx <= fx + fw && my >= fy && my <= fy + 24.0 {
                                self.rotation_camera_active = !self.rotation_camera_active;
                                self.sauvegarder_options_generales();
                                return true;
                            }
                        }
                        // Rotation : clic droit.
                        {
                            let fy = cy + 84.0;
                            let fx = px + 200.0;
                            let fw = pw - 232.0;
                            if mx >= fx && mx <= fx + fw && my >= fy && my <= fy + 24.0 {
                                self.rotation_camera_clic_droit = !self.rotation_camera_clic_droit;
                                self.sauvegarder_options_generales();
                                return true;
                            }
                        }
                        // Rotation : sensibilité (curseur).
                        {
                            let fy = cy + 112.0;
                            let fx = px + 200.0;
                            let fw = pw - 272.0;
                            if mx >= fx && mx <= fx + fw && my >= fy && my <= fy + 24.0 {
                                self.options_slider_rotation_actif = true;
                                let ratio = ((mx - fx) / fw).clamp(0.0, 1.0);
                                self.rotation_camera_sensibilite = 0.5 + ratio * 1.5;
                                self.sauvegarder_options_generales();
                                return true;
                            }
                        }
                        // Rotation : inversion.
                        {
                            let fy = cy + 140.0;
                            let fx = px + 200.0;
                            let fw = pw - 232.0;
                            if mx >= fx && mx <= fx + fw && my >= fy && my <= fy + 24.0 {
                                self.rotation_camera_inversee = !self.rotation_camera_inversee;
                                self.sauvegarder_options_generales();
                                return true;
                            }
                        }
                        // Réinitialisation.
                        {
                            let fy = cy + 168.0;
                            let fx = px + 24.0;
                            let fw = pw - 48.0;
                            if mx >= fx && mx <= fx + fw && my >= fy && my <= fy + 24.0 {
                                self.zoom_molette_actif = true;
                                self.zoom_molette_sensibilite = 1.0;
                                self.rotation_camera_active = true;
                                self.rotation_camera_clic_droit = true;
                                self.rotation_camera_sensibilite = 1.0;
                                self.rotation_camera_inversee = false;
                                self.camera_yaw = 0.0;
                                self.sauvegarder_options_generales();
                                return true;
                            }
                        }
                        cy += 7.0 * 28.0 + 6.0;
                        continue;
                    }
                    if ouvert && self.options_onglet == 1 && *c == "Menus" {
                        // Champ Ouvrir Inventaire.
                        {
                            let fx = px + 200.0;
                            let fy = cy;
                            let fw = pw - 272.0;
                            let fh = 24.0;
                            if mx >= fx && mx <= fx + fw && my >= fy && my <= fy + fh {
                                self.options_raccourci_actif = Some(15);
                                self.options_texte_raccourci =
                                    self.options_raccourci_ouvrir_inventaire.clone();
                                self.options_raccourci_nouveau = true;
                                return true;
                            }
                            // Boutons réinitialiser / supprimer.
                            let b1x = px + pw - 68.0;
                            let b2x = px + pw - 40.0;
                            if mx >= b1x && mx <= b1x + 24.0 && my >= fy && my <= fy + 24.0 {
                                self.options_raccourci_ouvrir_inventaire =
                                    self.raccourci_par_defaut(15);
                                self.sauvegarder_raccourcis();
                                self.options_raccourci_actif = None;
                                self.options_texte_raccourci.clear();
                                self.options_raccourci_nouveau = false;
                                return true;
                            }
                            if mx >= b2x && mx <= b2x + 24.0 && my >= fy && my <= fy + 24.0 {
                                self.options_raccourci_ouvrir_inventaire.clear();
                                self.sauvegarder_raccourcis();
                                self.options_raccourci_actif = None;
                                self.options_texte_raccourci.clear();
                                self.options_raccourci_nouveau = false;
                                return true;
                            }
                            cy += 28.0;
                        }
                        // Champ Fiche Caractéristiques.
                        {
                            let fx = px + 200.0;
                            let fy = cy;
                            let fw = pw - 272.0;
                            let fh = 24.0;
                            if mx >= fx && mx <= fx + fw && my >= fy && my <= fy + fh {
                                self.options_raccourci_actif = Some(14);
                                self.options_texte_raccourci =
                                    self.options_raccourci_fiche_carac.clone();
                                self.options_raccourci_nouveau = true;
                                return true;
                            }
                            let b1x = px + pw - 68.0;
                            let b2x = px + pw - 40.0;
                            if mx >= b1x && mx <= b1x + 24.0 && my >= fy && my <= fy + 24.0 {
                                self.options_raccourci_fiche_carac = self.raccourci_par_defaut(14);
                                self.sauvegarder_raccourcis();
                                self.options_raccourci_actif = None;
                                self.options_texte_raccourci.clear();
                                self.options_raccourci_nouveau = false;
                                return true;
                            }
                            if mx >= b2x && mx <= b2x + 24.0 && my >= fy && my <= fy + 24.0 {
                                self.options_raccourci_fiche_carac.clear();
                                self.sauvegarder_raccourcis();
                                self.options_raccourci_actif = None;
                                self.options_texte_raccourci.clear();
                                self.options_raccourci_nouveau = false;
                                return true;
                            }
                            cy += 28.0;
                        }
                        cy += 6.0;
                    }
                    if ouvert && self.options_onglet == 1 && *c == "Combat" {
                        // Champ Fin de tour.
                        {
                            let fx = px + 200.0;
                            let fy = cy;
                            let fw = pw - 272.0;
                            let fh = 24.0;
                            if mx >= fx && mx <= fx + fw && my >= fy && my <= fy + fh {
                                self.options_raccourci_actif = Some(13);
                                self.options_texte_raccourci =
                                    self.options_raccourci_fin_de_tour.clone();
                                self.options_raccourci_nouveau = true;
                                return true;
                            }
                            let b1x = px + pw - 68.0;
                            let b2x = px + pw - 40.0;
                            if mx >= b1x && mx <= b1x + 24.0 && my >= fy && my <= fy + 24.0 {
                                self.options_raccourci_fin_de_tour = self.raccourci_par_defaut(13);
                                self.sauvegarder_raccourcis();
                                self.options_raccourci_actif = None;
                                self.options_texte_raccourci.clear();
                                self.options_raccourci_nouveau = false;
                                return true;
                            }
                            if mx >= b2x && mx <= b2x + 24.0 && my >= fy && my <= fy + 24.0 {
                                self.options_raccourci_fin_de_tour.clear();
                                self.sauvegarder_raccourcis();
                                self.options_raccourci_actif = None;
                                self.options_texte_raccourci.clear();
                                self.options_raccourci_nouveau = false;
                                return true;
                            }
                            cy += 28.0;
                        }
                        // Champ Corps à corps.
                        {
                            let fx = px + 200.0;
                            let fy = cy;
                            let fw = pw - 272.0;
                            let fh = 24.0;
                            if mx >= fx && mx <= fx + fw && my >= fy && my <= fy + fh {
                                self.options_raccourci_actif = Some(12);
                                self.options_texte_raccourci =
                                    self.options_raccourci_corps_a_corps.clone();
                                self.options_raccourci_nouveau = true;
                                return true;
                            }
                            let b1x = px + pw - 68.0;
                            let b2x = px + pw - 40.0;
                            if mx >= b1x && mx <= b1x + 24.0 && my >= fy && my <= fy + 24.0 {
                                self.options_raccourci_corps_a_corps =
                                    self.raccourci_par_defaut(12);
                                self.sauvegarder_raccourcis();
                                self.options_raccourci_actif = None;
                                self.options_texte_raccourci.clear();
                                self.options_raccourci_nouveau = false;
                                return true;
                            }
                            if mx >= b2x && mx <= b2x + 24.0 && my >= fy && my <= fy + 24.0 {
                                self.options_raccourci_corps_a_corps.clear();
                                self.sauvegarder_raccourcis();
                                self.options_raccourci_actif = None;
                                self.options_texte_raccourci.clear();
                                self.options_raccourci_nouveau = false;
                                return true;
                            }
                            cy += 28.0;
                        }
                        cy += 6.0;
                    }
                    if ouvert && self.options_onglet == 1 && *c == "Options" {
                        // Champ Zoom avant.
                        {
                            let fx = px + 200.0;
                            let fy = cy;
                            let fw = pw - 272.0;
                            let fh = 24.0;
                            if mx >= fx && mx <= fx + fw && my >= fy && my <= fy + fh {
                                self.options_raccourci_actif = Some(40);
                                self.options_texte_raccourci =
                                    self.options_raccourci_zoom_avant.clone();
                                self.options_raccourci_nouveau = true;
                                return true;
                            }
                            let b1x = px + pw - 68.0;
                            let b2x = px + pw - 40.0;
                            if mx >= b1x && mx <= b1x + 24.0 && my >= fy && my <= fy + 24.0 {
                                self.options_raccourci_zoom_avant = self.raccourci_par_defaut(40);
                                self.sauvegarder_raccourcis();
                                self.options_raccourci_actif = None;
                                self.options_texte_raccourci.clear();
                                self.options_raccourci_nouveau = false;
                                return true;
                            }
                            if mx >= b2x && mx <= b2x + 24.0 && my >= fy && my <= fy + 24.0 {
                                self.options_raccourci_zoom_avant.clear();
                                self.sauvegarder_raccourcis();
                                self.options_raccourci_actif = None;
                                self.options_texte_raccourci.clear();
                                self.options_raccourci_nouveau = false;
                                return true;
                            }
                            cy += 28.0;
                        }
                        // Champ Zoom arrière.
                        {
                            let fx = px + 200.0;
                            let fy = cy;
                            let fw = pw - 272.0;
                            let fh = 24.0;
                            if mx >= fx && mx <= fx + fw && my >= fy && my <= fy + fh {
                                self.options_raccourci_actif = Some(41);
                                self.options_texte_raccourci =
                                    self.options_raccourci_zoom_arriere.clone();
                                self.options_raccourci_nouveau = true;
                                return true;
                            }
                            let b1x = px + pw - 68.0;
                            let b2x = px + pw - 40.0;
                            if mx >= b1x && mx <= b1x + 24.0 && my >= fy && my <= fy + 24.0 {
                                self.options_raccourci_zoom_arriere = self.raccourci_par_defaut(41);
                                self.sauvegarder_raccourcis();
                                self.options_raccourci_actif = None;
                                self.options_texte_raccourci.clear();
                                self.options_raccourci_nouveau = false;
                                return true;
                            }
                            if mx >= b2x && mx <= b2x + 24.0 && my >= fy && my <= fy + 24.0 {
                                self.options_raccourci_zoom_arriere.clear();
                                self.sauvegarder_raccourcis();
                                self.options_raccourci_actif = None;
                                self.options_texte_raccourci.clear();
                                self.options_raccourci_nouveau = false;
                                return true;
                            }
                            cy += 28.0;
                        }
                        cy += 6.0;
                    }
                    if ouvert && self.options_onglet == 1 && *c == "Barre de raccourcis rapide" {
                        for i in 0..12usize {
                            let fx = px + 200.0;
                            let fy = cy;
                            let fw = pw - 272.0;
                            let fh = 24.0;
                            if mx >= fx && mx <= fx + fw && my >= fy && my <= fy + fh {
                                self.options_raccourci_actif = Some(i);
                                self.options_texte_raccourci = self.options_raccourcis[i].clone();
                                self.options_raccourci_nouveau = true;
                                return true;
                            }
                            let b1x = px + pw - 68.0;
                            let b2x = px + pw - 40.0;
                            if mx >= b1x && mx <= b1x + 24.0 && my >= fy && my <= fy + 24.0 {
                                self.options_raccourcis[i] = self.raccourci_par_defaut(i);
                                self.sauvegarder_raccourcis();
                                self.options_raccourci_actif = None;
                                self.options_texte_raccourci.clear();
                                self.options_raccourci_nouveau = false;
                                return true;
                            }
                            if mx >= b2x && mx <= b2x + 24.0 && my >= fy && my <= fy + 24.0 {
                                self.options_raccourcis[i].clear();
                                self.sauvegarder_raccourcis();
                                self.options_raccourci_actif = None;
                                self.options_texte_raccourci.clear();
                                self.options_raccourci_nouveau = false;
                                return true;
                            }
                            cy += 28.0;
                        }
                        // Ligne 2 : emplacements 2.1 à 2.12.
                        for i in 0..12usize {
                            let fx = px + 200.0;
                            let fy = cy;
                            let fw = pw - 272.0;
                            let fh = 24.0;
                            if mx >= fx && mx <= fx + fw && my >= fy && my <= fy + fh {
                                self.options_raccourci_actif = Some(16 + i);
                                self.options_texte_raccourci = self.options_raccourcis2[i].clone();
                                self.options_raccourci_nouveau = true;
                                return true;
                            }
                            let b1x = px + pw - 68.0;
                            let b2x = px + pw - 40.0;
                            if mx >= b1x && mx <= b1x + 24.0 && my >= fy && my <= fy + 24.0 {
                                self.options_raccourcis2[i] = self.raccourci_par_defaut(16 + i);
                                self.sauvegarder_raccourcis();
                                self.options_raccourci_actif = None;
                                self.options_texte_raccourci.clear();
                                self.options_raccourci_nouveau = false;
                                return true;
                            }
                            if mx >= b2x && mx <= b2x + 24.0 && my >= fy && my <= fy + 24.0 {
                                self.options_raccourcis2[i].clear();
                                self.sauvegarder_raccourcis();
                                self.options_raccourci_actif = None;
                                self.options_texte_raccourci.clear();
                                self.options_raccourci_nouveau = false;
                                return true;
                            }
                            cy += 28.0;
                        }
                        // Ligne 3 : emplacements 3.1 à 3.12.
                        for i in 0..12usize {
                            let fx = px + 200.0;
                            let fy = cy;
                            let fw = pw - 272.0;
                            let fh = 24.0;
                            if mx >= fx && mx <= fx + fw && my >= fy && my <= fy + fh {
                                self.options_raccourci_actif = Some(28 + i);
                                self.options_texte_raccourci = self.options_raccourcis3[i].clone();
                                self.options_raccourci_nouveau = true;
                                return true;
                            }
                            let b1x = px + pw - 68.0;
                            let b2x = px + pw - 40.0;
                            if mx >= b1x && mx <= b1x + 24.0 && my >= fy && my <= fy + 24.0 {
                                self.options_raccourcis3[i] = self.raccourci_par_defaut(28 + i);
                                self.sauvegarder_raccourcis();
                                self.options_raccourci_actif = None;
                                self.options_texte_raccourci.clear();
                                self.options_raccourci_nouveau = false;
                                return true;
                            }
                            if mx >= b2x && mx <= b2x + 24.0 && my >= fy && my <= fy + 24.0 {
                                self.options_raccourcis3[i].clear();
                                self.sauvegarder_raccourcis();
                                self.options_raccourci_actif = None;
                                self.options_texte_raccourci.clear();
                                self.options_raccourci_nouveau = false;
                                return true;
                            }
                            cy += 28.0;
                        }
                        cy += 28.0;
                        // Ligne 4 : emplacements 4.1 à 4.12.
                        for i in 0..12usize {
                            let fx = px + 200.0;
                            let fy = cy;
                            let fw = pw - 272.0;
                            let fh = 24.0;
                            if mx >= fx && mx <= fx + fw && my >= fy && my <= fy + fh {
                                self.options_raccourci_actif = Some(48 + i);
                                self.options_texte_raccourci = self.options_raccourcis4[i].clone();
                                self.options_raccourci_nouveau = true;
                                return true;
                            }
                            let b1x = px + pw - 68.0;
                            let b2x = px + pw - 40.0;
                            if mx >= b1x && mx <= b1x + 24.0 && my >= fy && my <= fy + 24.0 {
                                self.options_raccourcis4[i] = self.raccourci_par_defaut(48 + i);
                                self.sauvegarder_raccourcis();
                                self.options_raccourci_actif = None;
                                self.options_texte_raccourci.clear();
                                self.options_raccourci_nouveau = false;
                                return true;
                            }
                            if mx >= b2x && mx <= b2x + 24.0 && my >= fy && my <= fy + 24.0 {
                                self.options_raccourcis4[i].clear();
                                self.sauvegarder_raccourcis();
                                self.options_raccourci_actif = None;
                                self.options_texte_raccourci.clear();
                                self.options_raccourci_nouveau = false;
                                return true;
                            }
                            cy += 28.0;
                        }
                        cy += 28.0;
                        // Ligne 5 : emplacements 5.1 à 5.12.
                        for i in 0..12usize {
                            let fx = px + 200.0;
                            let fy = cy;
                            let fw = pw - 272.0;
                            let fh = 24.0;
                            if mx >= fx && mx <= fx + fw && my >= fy && my <= fy + fh {
                                self.options_raccourci_actif = Some(60 + i);
                                self.options_texte_raccourci = self.options_raccourcis5[i].clone();
                                self.options_raccourci_nouveau = true;
                                return true;
                            }
                            let b1x = px + pw - 68.0;
                            let b2x = px + pw - 40.0;
                            if mx >= b1x && mx <= b1x + 24.0 && my >= fy && my <= fy + 24.0 {
                                self.options_raccourcis5[i] = self.raccourci_par_defaut(60 + i);
                                self.sauvegarder_raccourcis();
                                self.options_raccourci_actif = None;
                                self.options_texte_raccourci.clear();
                                self.options_raccourci_nouveau = false;
                                return true;
                            }
                            if mx >= b2x && mx <= b2x + 24.0 && my >= fy && my <= fy + 24.0 {
                                self.options_raccourcis5[i].clear();
                                self.sauvegarder_raccourcis();
                                self.options_raccourci_actif = None;
                                self.options_texte_raccourci.clear();
                                self.options_raccourci_nouveau = false;
                                return true;
                            }
                            cy += 28.0;
                        }
                        cy += 28.0;
                        // Ligne 6 : emplacements 6.1 à 6.12.
                        for i in 0..12usize {
                            let fx = px + 200.0;
                            let fy = cy;
                            let fw = pw - 272.0;
                            let fh = 24.0;
                            if mx >= fx && mx <= fx + fw && my >= fy && my <= fy + fh {
                                self.options_raccourci_actif = Some(72 + i);
                                self.options_texte_raccourci = self.options_raccourcis6[i].clone();
                                self.options_raccourci_nouveau = true;
                                return true;
                            }
                            let b1x = px + pw - 68.0;
                            let b2x = px + pw - 40.0;
                            if mx >= b1x && mx <= b1x + 24.0 && my >= fy && my <= fy + 24.0 {
                                self.options_raccourcis6[i] = self.raccourci_par_defaut(72 + i);
                                self.sauvegarder_raccourcis();
                                self.options_raccourci_actif = None;
                                self.options_texte_raccourci.clear();
                                self.options_raccourci_nouveau = false;
                                return true;
                            }
                            if mx >= b2x && mx <= b2x + 24.0 && my >= fy && my <= fy + 24.0 {
                                self.options_raccourcis6[i].clear();
                                self.sauvegarder_raccourcis();
                                self.options_raccourci_actif = None;
                                self.options_texte_raccourci.clear();
                                self.options_raccourci_nouveau = false;
                                return true;
                            }
                            cy += 28.0;
                        }
                        cy += 28.0;
                        cy += 6.0;
                    }
                }
            }
            // Clic à l'intérieur mais hors champ : valide le champ actif.
            if !(mx < px || mx > px + pw || my < py || my > py + ph) {
                self.valider_raccourci_actif();
            }
            return true;
        }
        false
    }

    fn traiter_clic_canaux_chat(
        &mut self,
        button: winit::event::MouseButton,
        mx: f32,
        my: f32,
    ) -> bool {
        // Boutons canaux du module Chat (cochables).
        if matches!(button, winit::event::MouseButton::Left)
            && self.modules.get(Module::Chat).visible
        {
            let etat = self.modules.get(Module::Chat);
            let (cx0, cy0) = etat.position;
            let cw = etat.taille.0;
            let nb_canaux = CANAUX_CHAT.len();
            let btn_gap = 4.0f32;
            let btn_h = 20.0f32;
            let btn_w = (cw - 16.0 - btn_gap * (nb_canaux as f32 - 1.0)) / nb_canaux as f32;
            let by = cy0 + etat.hauteur_barre() + 6.0;
            let mut bx = cx0 + 8.0;
            for i in 0..nb_canaux {
                if mx >= bx && mx <= bx + btn_w && my >= by && my <= by + btn_h {
                    self.sim.chat_canaux_actifs[i] = !self.sim.chat_canaux_actifs[i];
                    if self.sim.chat_canaux_actifs[i] {
                        self.sim.chat_notif[i] = 0;
                    }
                    return true;
                }
                bx += btn_w + btn_gap;
            }
            // Clic sur la barre de défilement du chat : démarre le glissement.
            if matches!(button, winit::event::MouseButton::Left)
                && self.modules.get(Module::Chat).visible
            {
                let track_x = self.chat_track_x;
                let track_y = self.chat_track_y;
                let track_h = self.chat_track_h;
                let mx = self.mouse_pos.0;
                let my = self.mouse_pos.1;
                if mx >= track_x
                    && mx <= track_x + 6.0
                    && my >= track_y
                    && my <= track_y + track_h
                    && self.chat_max_scroll > 0.0
                {
                    self.chat_auto_scroll = false;
                    let total_h = self.chat_msg_h + self.chat_max_scroll;
                    let thumb_h = (self.chat_msg_h / total_h * track_h).max(20.0);
                    let thumb_top = track_y
                        + if self.chat_max_scroll > 0.0 {
                            (self.chat_scroll / self.chat_max_scroll) * (track_h - thumb_h)
                        } else {
                            0.0
                        };
                    if my >= thumb_top && my <= thumb_top + thumb_h {
                        // Saisie sur la barre : on conserve le décalage pour éviter le saut.
                        self.chat_scroll_grab_offset = my - thumb_top;
                        self.chat_scroll_dragging = true;
                    } else {
                        // Clic sur la piste : défilement d'une page.
                        let visible_h = self.chat_msg_h;
                        if my < thumb_top {
                            self.chat_scroll = (self.chat_scroll - visible_h).max(0.0);
                        } else {
                            self.chat_scroll =
                                (self.chat_scroll + visible_h).min(self.chat_max_scroll);
                        }
                        if self.chat_scroll >= self.chat_max_scroll - 0.5 {
                            self.chat_auto_scroll = true;
                        }
                    }
                    return true;
                }
            }
            // Clic dans la zone de saisie du chat : active la saisie.
            if matches!(button, winit::event::MouseButton::Left)
                && self.modules.get(Module::Chat).visible
            {
                let etat = self.modules.get(Module::Chat);
                let (cx0, cy0) = etat.position;
                let cw = etat.taille.0;
                let ch = etat.taille.1;
                let ix = cx0 + 8.0;
                let iy = cy0 + ch - 36.0;
                let iw = cw - 16.0;
                let ih = 24.0;
                if mx >= ix && mx <= ix + iw && my >= iy && my <= iy + ih {
                    self.sim.chat_saisie_active = true;
                    return true;
                } else {
                    self.sim.chat_saisie_active = false;
                }
            }
        }
        false
    }

    fn traiter_clic_moteur(&mut self, button: winit::event::MouseButton, mx: f32, my: f32) -> bool {
        if self.traiter_clic_modules(button, mx, my) {
            return true;
        }
        self.traiter_clic_jeu(button, mx, my)
    }

    fn traiter_clic_modules(
        &mut self,
        button: winit::event::MouseButton,
        mx: f32,
        my: f32,
    ) -> bool {
        if let Some(m) = self.moteur.as_ref() {
            // Bouton carré d'affichage/masquage des boutons des modules.
            if matches!(button, winit::event::MouseButton::Left) {
                let sw = m.size.width as f32;
                let sq = self.modules.bouton_toggle_modules(sw);
                if sq.contient(mx, my)
                    && !self.options_ouvert
                    && !self.menu_principal_ouvert
                    && self.modules.sous(mx, my).is_none()
                {
                    self.modules.basculer_boutons_modules();
                    return true;
                }
            }
            // Boutons fixes des modules en haut à droite.
            if matches!(button, winit::event::MouseButton::Left) {
                let sw = m.size.width as f32;
                if self.modules.clic_bouton_fixe(mx, my, sw) {
                    self.sauvegarder_preferences();
                    return true;
                }
            }
            // Clic sur un module : il passe au premier plan.
            if matches!(button, winit::event::MouseButton::Left) {
                self.modules.mettre_au_devant_sous(mx, my);
            }
            // Menu d'options : clic sur un item.
            if matches!(button, winit::event::MouseButton::Left) {
                let (sw, sh) = self
                    .moteur
                    .as_ref()
                    .map(|m| (m.size.width as f32, m.size.height as f32))
                    .unwrap_or((1280.0, 720.0));
                // Curseur « Taille badges » du module Vie : clic et glissement.
                if let Some(module) = self.modules.curseur_taille_badges_sous(mx, my, sw, sh) {
                    let menu = self.modules.rect_menu_options(module, sw, sh);
                    let valeur = ModulesHud::valeur_curseur_taille_badges(mx, menu);
                    self.modules.get_mut(module).definir_taille_badges(valeur);
                    self.curseur_taille_badges_actif = true;
                    return true;
                }
                if let Some((module, idx)) = self.modules.menu_options_ouvert().and_then(|m| {
                    self.modules
                        .item_menu_options_sous(mx, my, sw, sh)
                        .map(|i| (m, i))
                }) {
                    let action = self.modules.get(module).options_menu()[idx].0;
                    self.executer_action_menu(module, action);
                    self.modules.fermer_menu_options();
                    self.curseur_taille_badges_actif = false;
                    self.sauvegarder_preferences();
                    self.mettre_a_jour_titre();
                    return true;
                }
                // Clic sur le bouton d'options (engrenage / trois points).
                if let Some(module) = self.modules.bouton_options_sous(mx, my) {
                    if self.modules.menu_options_ouvert() == Some(module) {
                        self.modules.fermer_menu_options();
                    } else {
                        self.modules.ouvrir_menu_options(module);
                    }
                    self.curseur_taille_badges_actif = false;
                    return true;
                }
                // Clic ailleurs : fermer le menu ouvert.
                if self.modules.menu_options_ouvert().is_some() {
                    self.modules.fermer_menu_options();
                    self.curseur_taille_badges_actif = false;
                }
            }
            // Croix de fermeture des modules (avant le glissement, car
            // elle se trouve dans la barre de titre).
            if matches!(button, winit::event::MouseButton::Left)
                && self.modules.fermer_sous(mx, my).is_some()
            {
                self.sim.chat_saisie_active = false;
                self.message_panneau.clear();
                self.mettre_a_jour_titre();
                self.sauvegarder_preferences();
                return true;
            }
            // Double-clic sur une barre de titre : retour à la position d'origine.
            if matches!(button, winit::event::MouseButton::Left) {
                if let Some(module) = self.modules.module_de_barre(mx, my) {
                    let maintenant = Instant::now();
                    let est_double = self
                        .dernier_clic_titre
                        .as_ref()
                        .map(|(t, m)| {
                            *m == module
                                && maintenant.duration_since(*t) < Duration::from_millis(400)
                        })
                        .unwrap_or(false);
                    if est_double {
                        let verrouille = self.modules.get(module).verrouille;
                        if verrouille {
                            // Module verrouillé : pas de replacement automatique.
                            self.dernier_clic_titre = None;
                            return true;
                        } else if let Some((sw, sh)) = self
                            .moteur
                            .as_ref()
                            .map(|m| (m.size.width as f32, m.size.height as f32))
                        {
                            self.modules.placer_par_defaut(module, sw, sh);
                            self.dernier_clic_titre = None;
                            self.message_panneau.clear();
                            self.mettre_a_jour_titre();
                            self.sauvegarder_preferences();
                            return true;
                        } else {
                            self.dernier_clic_titre = None;
                        }
                    } else {
                        self.dernier_clic_titre = Some((maintenant, module));
                    }
                } else {
                    self.dernier_clic_titre = None;
                }
            }
            // Redimensionnement d'un module par ses bords.
            if matches!(button, winit::event::MouseButton::Left)
                && let Some(module) = self.modules.commencer_redimensionnement(mx, my)
            {
                self.modules.mettre_au_devant(module);
                return true;
            }
            // Modules du HUD : glissement par la barre de titre.
            if matches!(button, winit::event::MouseButton::Left)
                && self.modules.commencer_glissement(mx, my)
            {
                return true;
            }
            // Bouton du module « Fin de tour » (Prêt / Fin de tour).
            if self.sim.mode == Mode::Combat
                && matches!(button, winit::event::MouseButton::Left)
                && self.modules.get(Module::FinDeTour).visible
            {
                let etat = self.modules.get(Module::FinDeTour);
                let (x0, y0) = etat.position;
                let w = etat.taille.0;
                let bx = x0 + 12.0;
                let by = y0 + etat.hauteur_barre() + 12.0;
                let bw = (w - 24.0).max(40.0);
                let bh = 32.0;
                if mx >= bx && mx <= bx + bw && my >= by && my <= by + bh {
                    if !self.sim.partie.placement_termine {
                        self.sim.partie.placement_termine = true;
                        self.sim
                            .partie
                            .set_message("Prêt ! Le combat commence.".to_string());
                    } else if !self.sim.partie.combat_termine
                        && self.sim.partie.etat.est_tour_joueur()
                    {
                        if self.sim.anim_en_cours {
                            self.sim.fin_tour_demandee = true;
                        } else {
                            self.sim.partie.terminer_tour_joueur();
                            self.sim.monstre_attente = 0.0;
                        }
                    }
                    self.mettre_a_jour_titre();
                    return true;
                }
                // Petits boutons carrés sous le bouton principal (abandon, ping, ...).
                {
                    let cell = 20.0f32;
                    let gap = 4.0f32;
                    let nbtn = 6usize;
                    let row_w = nbtn as f32 * cell + (nbtn - 1) as f32 * gap;
                    let start_x = bx + (bw - row_w) / 2.0;
                    let row_y = by + bh + 8.0;
                    for i in 0..nbtn {
                        let cx = start_x + i as f32 * (cell + gap);
                        let cy = row_y;
                        if mx >= cx && mx <= cx + cell && my >= cy && my <= cy + cell {
                            self.mettre_a_jour_titre();
                            return true;
                        }
                    }
                }
            }

            // Micro menu : boutons, meme si un panneau est ouvert.
            if !self.mode_editeur && matches!(button, winit::event::MouseButton::Left) {
                let boutons = if self.modules.get(Module::MicroMenu).visible {
                    self.modules.get(Module::MicroMenu).boutons()
                } else {
                    Vec::new()
                };
                for (i, bouton) in boutons.iter().enumerate() {
                    if !bouton.contient(mx, my) {
                        continue;
                    }
                    if let Some((_, module)) = Module::MICRO_BOUTONS.get(i) {
                        self.basculer_panneau(*module);
                        return true;
                    }
                }
            }

            // Boutons cliquables des panneaux.
            if self.panneau_ouvert() && matches!(button, winit::event::MouseButton::Left) {
                if self.modules.get(Module::FicheHeros).visible {
                    let (fx, fy) = self.modules.get(Module::FicheHeros).position;
                    let spent = [
                        self.sim.heros.points_repartis.force as i32,
                        self.sim.heros.points_repartis.agilite as i32,
                        self.sim.heros.points_repartis.intelligence as i32,
                        self.sim.heros.points_repartis.chance as i32,
                        self.sim.heros.points_repartis.vitalite as i32,
                        self.sim.heros.points_repartis.sagesse as i32,
                    ];
                    let total_dispo =
                        self.sim.heros.points_carac as i32 + spent.iter().sum::<i32>();
                    let total_modif: i32 = self.modif_carac.iter().sum();
                    let restants = total_dispo - total_modif;
                    let hb = self.modules.get(Module::FicheHeros).hauteur_barre();
                    let lignes_y = fy + hb + 160.0;
                    for i in 0..6 {
                        let by = lignes_y + i as f32 * 40.0;
                        // MIN
                        if mx >= fx + 24.0 + 150.0
                            && mx <= fx + 24.0 + 150.0 + 50.0
                            && my >= by
                            && my <= by + 28.0
                        {
                            self.modif_carac[i] = 0;
                            if self.champ_carac == Some(i) {
                                self.texte_champ = "0".to_string();
                                self.champ_nouveau = false;
                            }
                            self.mettre_a_jour_titre();
                            return true;
                        }
                        // -1
                        if mx >= fx + 24.0 + 210.0
                            && mx <= fx + 24.0 + 210.0 + 40.0
                            && my >= by
                            && my <= by + 28.0
                        {
                            if self.modif_carac[i] > 0 {
                                self.modif_carac[i] -= 1;
                            }
                            if self.champ_carac == Some(i) {
                                self.texte_champ = self.modif_carac[i].to_string();
                                self.champ_nouveau = false;
                            }
                            self.mettre_a_jour_titre();
                            return true;
                        }
                        // Champ quantite (selection).
                        if mx >= fx + 24.0 + 260.0
                            && mx <= fx + 24.0 + 260.0 + 60.0
                            && my >= by
                            && my <= by + 28.0
                        {
                            self.champ_carac = Some(i);
                            self.sim.chat_saisie_active = false;
                            self.options_raccourci_actif = None;
                            self.texte_champ = self.modif_carac[i].to_string();
                            self.champ_nouveau = true;
                            self.mettre_a_jour_titre();
                            return true;
                        }
                        // +1
                        if mx >= fx + 24.0 + 330.0
                            && mx <= fx + 24.0 + 330.0 + 40.0
                            && my >= by
                            && my <= by + 28.0
                        {
                            if restants > 0 {
                                self.modif_carac[i] += 1;
                            }
                            if self.champ_carac == Some(i) {
                                self.texte_champ = self.modif_carac[i].to_string();
                                self.champ_nouveau = false;
                            }
                            self.mettre_a_jour_titre();
                            return true;
                        }
                        // MAX
                        if mx >= fx + 24.0 + 380.0
                            && mx <= fx + 24.0 + 380.0 + 50.0
                            && my >= by
                            && my <= by + 28.0
                        {
                            self.modif_carac[i] += restants.max(0);
                            if self.champ_carac == Some(i) {
                                self.texte_champ = self.modif_carac[i].to_string();
                                self.champ_nouveau = false;
                            }
                            self.mettre_a_jour_titre();
                            return true;
                        }
                    }
                    // Valider.
                    let valider_y = lignes_y + 6.0 * 40.0 + 10.0;
                    if mx >= fx + 24.0 + 310.0
                        && mx <= fx + 24.0 + 310.0 + 120.0
                        && my >= valider_y
                        && my <= valider_y + 32.0
                    {
                        // Applique les modifications.
                        let old_spent = [
                            self.sim.heros.points_repartis.force as i32,
                            self.sim.heros.points_repartis.agilite as i32,
                            self.sim.heros.points_repartis.intelligence as i32,
                            self.sim.heros.points_repartis.chance as i32,
                            self.sim.heros.points_repartis.vitalite as i32,
                            self.sim.heros.points_repartis.sagesse as i32,
                        ];
                        let total_dispo =
                            self.sim.heros.points_carac as i32 + old_spent.iter().sum::<i32>();
                        let total_modif: i32 = self.modif_carac.iter().sum();
                        self.sim.heros.points_carac = (total_dispo - total_modif).max(0) as u32;
                        let pr = &mut self.sim.heros.points_repartis;
                        pr.vitalite = self.modif_carac[0].max(0) as u32;
                        pr.force = self.modif_carac[1].max(0) as u32;
                        pr.intelligence = self.modif_carac[2].max(0) as u32;
                        pr.chance = self.modif_carac[3].max(0) as u32;
                        pr.agilite = self.modif_carac[4].max(0) as u32;
                        pr.sagesse = self.modif_carac[5].max(0) as u32;
                        let _ = self.sim.heros.sauvegarder(CHEMIN_SAUVEGARDE);
                        self.message_panneau = "Caractéristiques mises à jour.".to_string();
                        let pr2 = &self.sim.heros.points_repartis;
                        self.modif_carac = [
                            pr2.vitalite as i32,
                            pr2.force as i32,
                            pr2.intelligence as i32,
                            pr2.chance as i32,
                            pr2.agilite as i32,
                            pr2.sagesse as i32,
                        ];
                        self.champ_carac = None;
                        self.texte_champ.clear();
                        self.champ_nouveau = false;
                        self.mettre_a_jour_titre();
                        return true;
                    }
                    // Reinitialiser : remet toutes les modifications en attente a 0.
                    if mx >= fx + 24.0 + 272.0
                        && mx <= fx + 24.0 + 272.0 + 32.0
                        && my >= valider_y
                        && my <= valider_y + 32.0
                    {
                        self.modif_carac = [0; 6];
                        self.champ_carac = None;
                        self.texte_champ.clear();
                        self.champ_nouveau = false;
                        self.message_panneau = "Modifications annulées.".to_string();
                        self.mettre_a_jour_titre();
                        return true;
                    }
                } else if self.modules.get(Module::Inventaire).visible {
                    let (px, py) = self.modules.get(Module::Inventaire).position;
                    // Clic sur un slot d'equipement = retirer.
                    let slot_size = 45.0;
                    for (empl, sx, sy) in App::positions_slots_equipement(px, py) {
                        if mx >= sx
                            && mx <= sx + slot_size
                            && my >= sy
                            && my <= sy + slot_size
                            && self.sim.heros.equipement.lire(empl).is_some()
                        {
                            self.message_panneau = match self.sim.heros.retirer(empl) {
                                Ok(m) => {
                                    let _ = self.sim.heros.sauvegarder(CHEMIN_SAUVEGARDE);
                                    m
                                }
                                Err(err) => err,
                            };
                            self.mettre_a_jour_titre();
                            return true;
                        }
                    }
                    // Clic sur une case du sac = equiper.
                    let grid_x = px + 360.0;
                    let grid_y = py + 70.0;
                    let cell = 45.0;
                    let gap = 4.0;
                    let cols = 5usize;
                    for i in 0..self.sim.heros.inventaire.len() {
                        let col = i % cols;
                        let row = i / cols;
                        let cx = grid_x + col as f32 * (cell + gap);
                        let cy = grid_y + row as f32 * (cell + gap);
                        if mx >= cx && mx <= cx + cell && my >= cy && my <= cy + cell {
                            self.message_panneau = match self.sim.heros.equiper(i) {
                                Ok(m) => {
                                    let _ = self.sim.heros.sauvegarder(CHEMIN_SAUVEGARDE);
                                    m
                                }
                                Err(e) => e,
                            };
                            self.mettre_a_jour_titre();
                            return true;
                        }
                    }
                }
            }
            // Clic sur un onglet du panneau Sorts.
            {
                let mx = self.mouse_pos.0;
                let my = self.mouse_pos.1;
                let etat_panneau = self.modules.get(Module::Sorts);
                if etat_panneau.visible {
                    let (x0, y0) = etat_panneau.position;
                    let y = y0 + etat_panneau.hauteur_barre() + 12.0;
                    let tab_y = y + 4.0;
                    let tab_h = 28.0_f32;
                    let tab_w = (etat_panneau.taille.0 - 48.0 - 4.0) / 2.0;
                    for k in 0..2usize {
                        let tx = x0 + 24.0 + k as f32 * (tab_w + 4.0);
                        if mx >= tx && mx <= tx + tab_w && my >= tab_y && my <= tab_y + tab_h {
                            self.sorts_onglet = k;
                            self.sort_survole_panneau = None;
                            self.mettre_a_jour_titre();
                            return true;
                        }
                    }
                }
            }
            // Glisser-déposer : démarrer un drag uniquement avec le clic gauche maintenu.
            if matches!(button, winit::event::MouseButton::Left) {
                let mx = self.mouse_pos.0;
                let my = self.mouse_pos.1;
                // Panneau Sorts.
                let etat_panneau = self.modules.get(Module::Sorts);
                if etat_panneau.visible {
                    let (x0, y0) = etat_panneau.position;
                    let entry_w = 120.0_f32;
                    let entry_h = 34.0_f32;
                    let gap = 4.0_f32;
                    let cols = 3usize;
                    let liste = self.sorts_panneau_actifs();
                    for (i, s) in liste.iter().enumerate() {
                        let col = i % cols;
                        let row = i / cols;
                        let cx = x0 + 24.0 + col as f32 * (entry_w + gap);
                        let cy = y0
                            + etat_panneau.hauteur_barre()
                            + 12.0
                            + 40.0
                            + row as f32 * (entry_h + gap);
                        if mx >= cx && mx <= cx + entry_w && my >= cy && my <= cy + entry_h {
                            self.drag_sort = Some(DragSort {
                                source: DragSource::Panneau,
                                nom: s.clone(),
                                mx,
                                my,
                                grab_x: mx - cx,
                                grab_y: my - cy,
                            });
                            self.sort_dragging = false;
                            self.drag_start = (mx, my);
                            return true;
                        }
                    }
                }
                // Barre de sorts.
                let etat_barre = self.modules.get(Module::BarreSortsObjets);
                if etat_barre.visible {
                    let (x0, y0) = etat_barre.position;
                    let cell = 30.0_f32;
                    let gap = 4.0_f32;
                    for row in 0..3usize {
                        for i in 0..12usize {
                            let arr = match row {
                                0 => &self.barre_sorts,
                                1 => &self.barre_sorts2,
                                _ => &self.barre_sorts3,
                            };
                            if arr[i].is_none() {
                                continue;
                            }
                            let cx = x0 + 8.0 + i as f32 * (cell + gap);
                            let cy =
                                y0 + etat_barre.hauteur_barre() + 6.0 + row as f32 * (cell + gap);
                            if mx >= cx && mx <= cx + cell && my >= cy && my <= cy + cell {
                                let Some(nom) = arr[i].clone() else {
                                    continue;
                                };
                                let idx = row * 12 + i;
                                self.drag_sort = Some(DragSort {
                                    source: DragSource::Barre(idx),
                                    nom,
                                    mx,
                                    my,
                                    grab_x: mx - cx,
                                    grab_y: my - cy,
                                });
                                self.sort_dragging = false;
                                self.drag_start = (mx, my);
                                return true;
                            }
                        }
                    }
                }
                // Deuxième barre de sorts.
                let etat_barre2 = self.modules.get(Module::BarreSortsObjets2);
                if etat_barre2.visible {
                    let (x0, y0) = etat_barre2.position;
                    let cell = 30.0_f32;
                    let gap = 4.0_f32;
                    for row in 0..3usize {
                        for i in 0..12usize {
                            let arr = match row {
                                0 => &self.barre_sorts4,
                                1 => &self.barre_sorts5,
                                _ => &self.barre_sorts6,
                            };
                            if arr[i].is_none() {
                                continue;
                            }
                            let cx = x0 + 8.0 + i as f32 * (cell + gap);
                            let cy =
                                y0 + etat_barre2.hauteur_barre() + 6.0 + row as f32 * (cell + gap);
                            if mx >= cx && mx <= cx + cell && my >= cy && my <= cy + cell {
                                let Some(nom) = arr[i].clone() else {
                                    continue;
                                };
                                let idx = 36 + row * 12 + i;
                                self.drag_sort = Some(DragSort {
                                    source: DragSource::Barre(idx),
                                    nom,
                                    mx,
                                    my,
                                    grab_x: mx - cx,
                                    grab_y: my - cy,
                                });
                                self.sort_dragging = false;
                                self.drag_start = (mx, my);
                                return true;
                            }
                        }
                    }
                }
            }
            // Clic sur une case de la barre de sorts : sélectionne/déselectionne le sort.
            if matches!(button, winit::event::MouseButton::Left)
                && self.sim.mode == Mode::Combat
                && !self.sim.partie.combat_termine
                && self.sim.partie.placement_termine
            {
                let etat_barre = self.modules.get(Module::BarreSortsObjets);
                if etat_barre.visible {
                    let (x0, y0) = etat_barre.position;
                    let cell = 30.0_f32;
                    let gap = 4.0_f32;
                    for row in 0..3usize {
                        for i in 0..12usize {
                            let arr = match row {
                                0 => &self.barre_sorts,
                                1 => &self.barre_sorts2,
                                _ => &self.barre_sorts3,
                            };
                            let s = match &arr[i] {
                                Some(n) => n.clone(),
                                None => continue,
                            };
                            let cx = x0 + 8.0 + i as f32 * (cell + gap);
                            let cy =
                                y0 + etat_barre.hauteur_barre() + 6.0 + row as f32 * (cell + gap);
                            if mx >= cx && mx <= cx + cell && my >= cy && my <= cy + cell {
                                // Sort non lançable : grisé et non sélectionnable.
                                let lancable = self
                                    .sim
                                    .partie
                                    .sorts
                                    .iter()
                                    .find(|x| x.nom == s)
                                    .map(|so| self.sim.partie.sort_lancable(so))
                                    .unwrap_or(false);
                                if !lancable {
                                    self.mettre_a_jour_titre();
                                    return true;
                                }
                                if let Some(sort) =
                                    self.sim.partie.sorts.iter().find(|x| x.nom == s)
                                {
                                    self.sim.partie.sort = sort.clone();
                                    self.sim.partie.carac_lanceur = self
                                        .sim
                                        .heros
                                        .stats()
                                        .caracteristiques
                                        .get(self.sim.partie.sort.caracteristique);
                                }
                                self.sort_selectionne = true;
                                self.mettre_a_jour_titre();
                                return true;
                            }
                        } // for i
                    } // for row
                } // etat_barre.visible
                let etat_barre2 = self.modules.get(Module::BarreSortsObjets2);
                if etat_barre2.visible {
                    let (x0, y0) = etat_barre2.position;
                    let cell = 30.0_f32;
                    let gap = 4.0_f32;
                    for row in 0..3usize {
                        for i in 0..12usize {
                            let arr = match row {
                                0 => &self.barre_sorts4,
                                1 => &self.barre_sorts5,
                                _ => &self.barre_sorts6,
                            };
                            let s = match &arr[i] {
                                Some(n) => n.clone(),
                                None => continue,
                            };
                            let cx = x0 + 8.0 + i as f32 * (cell + gap);
                            let cy =
                                y0 + etat_barre2.hauteur_barre() + 6.0 + row as f32 * (cell + gap);
                            if mx >= cx && mx <= cx + cell && my >= cy && my <= cy + cell {
                                let lancable = self
                                    .sim
                                    .partie
                                    .sorts
                                    .iter()
                                    .find(|x| x.nom == s)
                                    .map(|so| self.sim.partie.sort_lancable(so))
                                    .unwrap_or(false);
                                if !lancable {
                                    self.mettre_a_jour_titre();
                                    return true;
                                }
                                if let Some(sort) =
                                    self.sim.partie.sorts.iter().find(|x| x.nom == s)
                                {
                                    self.sim.partie.sort = sort.clone();
                                    self.sim.partie.carac_lanceur = self
                                        .sim
                                        .heros
                                        .stats()
                                        .caracteristiques
                                        .get(self.sim.partie.sort.caracteristique);
                                }
                                self.sort_selectionne = true;
                                self.mettre_a_jour_titre();
                                return true;
                            }
                        }
                    }
                }
            } // matches button
        }
        false
    }

    fn traiter_clic_jeu(&mut self, button: winit::event::MouseButton, mx: f32, my: f32) -> bool {
        if let Some(m) = self.moteur.as_ref() {
            // Un module du HUD bloque le deplacement du heros.
            if self.modules.sous(mx, my).is_some() {
                return true;
            }
            if let Some(pos_brut) = Self::case_sous_souris(m, mx, my) {
                let pos =
                    Position::nouveau(pos_brut.x, self.sim.carte.hauteur as i32 - 1 - pos_brut.y);
                if self.sim.carte.est_dans(&pos) {
                    if self.mode_editeur {
                        // handled by keyboard; ignore mouse
                    } else if self.sim.mode == Mode::Exploration {
                        self.traiter_clic_deplacement(button, pos);
                    } else if self.sim.mode == Mode::Combat
                        && !self.sim.partie.combat_termine
                        && !self.sim.partie.placement_termine
                    {
                        // Phase de placement : repositionnement du héros sans coût.
                        if matches!(button, winit::event::MouseButton::Left) {
                            if self.sim.partie.placer_heros(&self.sim.carte, &pos) {
                                self.sim.hero_visuel = (
                                    self.sim.partie.pos_heros.x as f32,
                                    self.sim.partie.pos_heros.y as f32,
                                );
                                self.sim
                                    .partie
                                    .set_message("Position de départ mise à jour.".to_string());
                            } else {
                                self.sim
                                    .partie
                                    .set_message("Case de placement invalide.".to_string());
                            }
                        }
                    } else if self.sim.mode == Mode::Combat
                        && !self.sim.partie.combat_termine
                        && self.sim.partie.placement_termine
                    {
                        if !self.sim.partie.etat.est_tour_joueur() {
                            self.sim
                                .partie
                                .set_message("Attends ton tour !".to_string());
                        } else if matches!(button, winit::event::MouseButton::Left) {
                            // Mode lancement de sort : clic sur une case valide lance le sort.
                            if self.sort_selectionne {
                                let valides = self.sim.partie.cases_de_sort(&self.sim.carte);
                                if valides.contains(&pos) {
                                    if self.sim.anim_en_cours {
                                        self.sim.anim_en_cours = false;
                                        self.sim.progression_anim = 0.0;
                                        self.sim.chemin_anim.clear();
                                        self.sim.hero_visuel = (
                                            self.sim.partie.pos_heros.x as f32,
                                            self.sim.partie.pos_heros.y as f32,
                                        );
                                    }
                                    self.sim.partie.lancer_sort(&self.sim.carte, &pos);
                                    // On garde la sélection pour permettre le spam du sort.
                                } else {
                                    // Clic sur une case non valide : déselectionne le sort.
                                    self.sort_selectionne = false;
                                }
                                self.mettre_a_jour_titre();
                            } else if !self.sim.carte.est_dans(&pos) {
                                self.sim
                                    .partie
                                    .set_message("Clic hors de la carte !".to_string());
                            } else {
                                // Si un déplacement est en cours, on mémorise la nouvelle cible :
                                // le changement de chemin attend l'arrivée à la prochaine case.
                                if self.sim.anim_en_cours {
                                    if self
                                        .sim
                                        .partie
                                        .cases_de_deplacement(&self.sim.carte)
                                        .contains(&pos)
                                    {
                                        self.sim.cible_en_attente = Some(pos);
                                    } else {
                                        self.sim
                                            .partie
                                            .set_message("Case inaccessible.".to_string());
                                    }
                                } else {
                                    let chemin =
                                        self.sim.partie.demander_deplacement(&self.sim.carte, &pos);
                                    let path = self.sim.partie.chemin.clone();
                                    if path.len() >= 2 {
                                        self.sim.chemin_anim = path;
                                        self.sim.etape_anim = 0;
                                        self.sim.progression_anim = 0.0;
                                        self.sim.anim_en_cours = true;
                                        self.sim.partie.set_message(format!(
                                            "Déplacement vers ({}, {}).",
                                            pos.x, pos.y
                                        ));
                                    } else if !chemin && pos != self.sim.partie.pos_heros {
                                        self.sim
                                            .partie
                                            .set_message("Case inaccessible.".to_string());
                                    }
                                }
                            }
                        }
                    } else if self.sim.mode == Mode::Multijoueur
                        && let Some(c) = self.client.as_mut()
                        && c.est_mon_tour()
                    {
                        match button {
                            winit::event::MouseButton::Left => {
                                let _ = c.envoyer(Action::Deplacer { x: pos.x, y: pos.y });
                            }
                            winit::event::MouseButton::Right => {
                                let _ = c.envoyer(Action::Sort { x: pos.x, y: pos.y });
                            }
                            _ => {}
                        }
                    }
                }
            }
        }
        false
    }

    fn traiter_clic_deplacement(&mut self, button: winit::event::MouseButton, pos: Position) {
        if matches!(button, winit::event::MouseButton::Left) {
            if !self.sim.carte.est_dans(&pos) {
                self.sim.message_jeu = "Hors de la carte.".to_string();
            } else {
                // Si un déplacement est en cours, on mémorise la nouvelle cible :
                // le changement de chemin attend l'arrivée à la prochaine case
                // pour éviter un retour visuel à la case précédente.
                if self.sim.anim_en_cours {
                    self.sim.cible_en_attente = Some(pos);
                } else {
                    let chemin = pathfinding_a_star(
                        &self.sim.carte,
                        &self.sim.pos_joueur,
                        &pos,
                        &Contexte::Exploration,
                    )
                    .unwrap_or_default();
                    if chemin.is_empty() {
                        self.sim.message_jeu = "Case inaccessible (mur/eau).".to_string();
                    } else if chemin.len() >= 2 {
                        self.sim.chemin_anim = chemin;
                        self.sim.etape_anim = 0;
                        self.sim.progression_anim = 0.0;
                        self.sim.anim_en_cours = true;
                        self.sim.message_jeu = format!("Déplacement vers ({}, {}).", pos.x, pos.y);
                    }
                }
            }
        }
    }

    fn traiter_clavier_chat(
        &mut self,
        code: winit::keyboard::KeyCode,
        text: Option<winit::keyboard::SmolStr>,
    ) -> bool {
        // Raccourci Entrée : focus l'input du chat s'il n'est pas actif.
        if code == KeyCode::Enter
            && !self.sim.chat_saisie_active
            && !self.options_ouvert
            && !self.menu_principal_ouvert
            && self.modules.get(Module::Chat).visible
        {
            self.sim.chat_saisie_active = true;
            self.mettre_a_jour_titre();
            return true;
        }
        if self.sim.chat_saisie_active
            && !self.options_ouvert
            && !self.menu_principal_ouvert
            && self.modules.get(Module::Chat).visible
        {
            if code == KeyCode::Escape {
                self.sim.chat_saisie_active = false;
                self.mettre_a_jour_titre();
                return true;
            }
            if code == KeyCode::Backspace {
                self.sim.chat_texte_saisi.pop();
                self.mettre_a_jour_titre();
                return true;
            }
            if code == KeyCode::Enter {
                let texte = self.sim.chat_texte_saisi.trim().to_string();
                if !texte.is_empty() {
                    // Détermine le canal d'envoi : le premier canal actif, sinon Global.
                    let canal_idx = self
                        .sim
                        .chat_canaux_actifs
                        .iter()
                        .position(|&a| a)
                        .unwrap_or(0);
                    let canal = CANAUX_CHAT[canal_idx];
                    // En multijoueur, diffuse Global/Map via le réseau.
                    if self.sim.mode == Mode::Multijoueur
                        && (canal == CanalChat::Global || canal == CanalChat::Map)
                    {
                        if let Some(c) = self.client.as_mut() {
                            let _ = c.envoyer_chat(canal.nom(), &texte);
                        }
                    } else {
                        // Message local.
                        self.sim.chat_seq_counter += 1;
                        self.sim.chat_messages.push(MessageChat {
                            canal,
                            expediteur: self.sim.heros.nom.clone(),
                            texte: texte.clone(),
                            seq: self.sim.chat_seq_counter,
                        });
                        let i = canal_idx;
                        if !self.sim.chat_canaux_actifs[i] {
                            self.sim.chat_notif[i] += 1;
                        }
                    }
                    self.sim.chat_texte_saisi.clear();
                }
                // Le focus est conservé après l'envoi ; l'envoi est bloqué si le message est vide.
                self.mettre_a_jour_titre();
                return true;
            }
            if let Some(t) = text {
                for ch in t.chars() {
                    if !ch.is_control() {
                        self.sim.chat_texte_saisi.push(ch);
                    }
                }
                self.mettre_a_jour_titre();
                return true;
            }
            return true;
        }
        false
    }

    fn traiter_clavier_raccourci(
        &mut self,
        code: winit::keyboard::KeyCode,
        text: Option<winit::keyboard::SmolStr>,
    ) -> bool {
        if self.options_ouvert && self.options_raccourci_actif.is_some() {
            if code == KeyCode::Escape {
                self.options_raccourci_actif = None;
                self.options_texte_raccourci.clear();
                self.options_raccourci_nouveau = false;
                self.mettre_a_jour_titre();
                return true;
            }
            if code == KeyCode::Backspace {
                self.options_texte_raccourci.clear();
                self.options_raccourci_nouveau = false;
                self.mettre_a_jour_titre();
                return true;
            }
            if code == KeyCode::Enter {
                self.valider_raccourci_actif();
                self.mettre_a_jour_titre();
                return true;
            }
            // Une pression de touche remplit directement le champ (pas de saisie de mot).
            let touche = match code {
                KeyCode::Space => Some("Espace".to_string()),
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
                _ => text
                    .and_then(|t| t.chars().next())
                    .filter(|c| !c.is_control())
                    .map(|c| c.to_uppercase().to_string()),
            };
            if let Some(t) = touche {
                self.options_texte_raccourci = t;
                self.options_raccourci_nouveau = false;
                self.mettre_a_jour_titre();
                return true;
            }
            return true;
        }
        false
    }

    fn traiter_clavier_jeu_dispatcher(
        &mut self,
        code: winit::keyboard::KeyCode,
        text: Option<winit::keyboard::SmolStr>,
    ) {
        if self.traiter_clavier_modules(code, text.as_deref()) {
            return;
        }
        self.traiter_clavier_jeu(code, text);
    }

    fn traiter_clavier_modules(
        &mut self,
        code: winit::keyboard::KeyCode,
        text: Option<&str>,
    ) -> bool {
        // Track ctrl via key too
        if code == KeyCode::ControlLeft || code == KeyCode::ControlRight {
            self.ctrl_down = true;
            if self.modules.en_glissement() {
                self.modules.annuler_apercu();
            }
        }
        if code == KeyCode::ShiftLeft || code == KeyCode::ShiftRight {
            self.shift_down = true;
        }
        if code == KeyCode::AltLeft || code == KeyCode::AltRight {
            self.alt_down = true;
        }

        if code == KeyCode::Escape {
            if self.mode_editeur {
                // keep editor but maybe exit? keep
            }
            if self.menu_principal_ouvert {
                self.menu_principal_ouvert = false;
                self.mettre_a_jour_titre();
                return true;
            }
            if self.options_ouvert {
                self.valider_raccourci_actif();
                self.options_ouvert = false;
                self.mettre_a_jour_titre();
                return true;
            }
            if self.panneau_ouvert() {
                self.fermer_panneaux();
                return true;
            }
            if self.sim.mode == Mode::Multijoueur {
                if let Some(c) = self.client.as_mut() {
                    c.quitter();
                }
                self.client = None;
                self.sim.mode = Mode::Exploration;
                self.sim.message_jeu = "Multijoueur quitté.".to_string();
                self.mettre_a_jour_titre();
                return true;
            }
        }
        if code == KeyCode::ControlLeft || code == KeyCode::ControlRight { /* handled */ }

        // Editor toggle
        if code == KeyCode::KeyE && !self.ctrl_down {
            self.mode_editeur = !self.mode_editeur;
            self.mettre_a_jour_titre();
            return true;
        }

        // Panneaux
        if !self.mode_editeur && self.sim.mode == Mode::Exploration {
            if self.est_raccourci_cfg(code, text, &self.options_raccourci_fiche_carac) {
                self.basculer_panneau(Module::FicheHeros);
                return true;
            }
            if code == KeyCode::KeyS {
                self.basculer_panneau(Module::Sorts);
                return true;
            }
            if self.est_raccourci_cfg(code, text, &self.options_raccourci_ouvrir_inventaire) {
                self.basculer_panneau(Module::Inventaire);
                return true;
            }
        }

        let panneau_ouvert = self.panneau_ouvert();

        // Contenu panneaux
        if panneau_ouvert
            && !self.mode_editeur
            && self.sim.mode == Mode::Exploration
            && self.modules.get(Module::FicheHeros).visible
        {
            // Saisie dans le champ de quantite selectionne.
            if self.champ_carac.is_some() {
                // Chiffres saisis selon le texte produit par le clavier
                // (toutes dispositions et pavé numérique).
                if let Some(t) = text.as_ref() {
                    let mut modifie = false;
                    for ch in t.chars() {
                        if ch.is_ascii_digit() {
                            if self.champ_nouveau {
                                self.texte_champ.clear();
                                self.champ_nouveau = false;
                            }
                            if self.texte_champ.len() >= 4 {
                                continue;
                            }
                            self.texte_champ.push(ch);
                            modifie = true;
                        }
                    }
                    if modifie {
                        self.mettre_a_jour_titre();
                        return true;
                    }
                }
                if code == KeyCode::Backspace {
                    self.texte_champ.pop();
                    self.champ_nouveau = false;
                    self.mettre_a_jour_titre();
                    return true;
                }
                if code == KeyCode::Enter {
                    let Some(i) = self.champ_carac else {
                        self.mettre_a_jour_titre();
                        return true;
                    };
                    if let Ok(v) = self.texte_champ.parse::<i32>() {
                        let spent = [
                            self.sim.heros.points_repartis.force as i32,
                            self.sim.heros.points_repartis.agilite as i32,
                            self.sim.heros.points_repartis.intelligence as i32,
                            self.sim.heros.points_repartis.chance as i32,
                            self.sim.heros.points_repartis.vitalite as i32,
                            self.sim.heros.points_repartis.sagesse as i32,
                        ];
                        let total_dispo =
                            self.sim.heros.points_carac as i32 + spent.iter().sum::<i32>();
                        let total_other: i32 = self
                            .modif_carac
                            .iter()
                            .enumerate()
                            .filter(|(j, _)| *j != i)
                            .map(|(_, v)| *v)
                            .sum();
                        let max_for_i = (total_dispo - total_other).max(0);
                        self.modif_carac[i] = v.clamp(0, max_for_i);
                    }
                    self.texte_champ = self.modif_carac[i].to_string();
                    self.champ_carac = None;
                    self.champ_nouveau = false;
                    self.mettre_a_jour_titre();
                    return true;
                }
            }
        }
        false
    }

    fn traiter_clavier_jeu(
        &mut self,
        code: winit::keyboard::KeyCode,
        text: Option<winit::keyboard::SmolStr>,
    ) {
        // Raccourcis de zoom (clavier).
        let modif = self.ctrl_down || self.shift_down || self.alt_down;
        if !modif {
            if self.est_raccourci_cfg(code, text.as_deref(), &self.options_raccourci_zoom_avant) {
                self.zoomer_camera(-120.0);
                if let Some(m) = self.moteur.as_mut() {
                    let px = self.sim.hero_visuel.0;
                    let pz = (self.sim.carte.hauteur as f32 - 1.0) - self.sim.hero_visuel.1;
                    m.camera.target = Vec3::new(px, 0.0, pz);
                    let d = 8.0 * self.zoom_camera;
                    m.camera.position = Vec3::new(px, d, pz + d);
                }
                self.mettre_a_jour_titre();
                return;
            }
            if self.est_raccourci_cfg(code, text.as_deref(), &self.options_raccourci_zoom_arriere) {
                self.zoomer_camera(120.0);
                if let Some(m) = self.moteur.as_mut() {
                    let px = self.sim.hero_visuel.0;
                    let pz = (self.sim.carte.hauteur as f32 - 1.0) - self.sim.hero_visuel.1;
                    m.camera.target = Vec3::new(px, 0.0, pz);
                    let d = 8.0 * self.zoom_camera;
                    m.camera.position = Vec3::new(px, d, pz + d);
                }
                self.mettre_a_jour_titre();
                return;
            }
        }
        let panneau_ouvert = self.panneau_ouvert();
        // Raccourci « Fin de tour » : pendant la phase de placement, valide
        // le placement (bouton « Prêt ») ; sinon passe le tour.
        if self.sim.mode == Mode::Combat
            && !self.sim.partie.combat_termine
            && self.est_raccourci_fin_de_tour(code, text.as_deref())
        {
            if !self.sim.partie.placement_termine {
                self.sim.partie.placement_termine = true;
                self.sim
                    .partie
                    .set_message("Prêt ! Le combat commence.".to_string());
                self.mettre_a_jour_titre();
                return;
            }
            if self.sim.partie.etat.est_tour_joueur() {
                if self.sim.anim_en_cours {
                    // On laisse le déplacement se terminer avant de passer le tour.
                    self.sim.fin_tour_demandee = true;
                } else {
                    self.sim.partie.terminer_tour_joueur();
                    self.sim.monstre_attente = 0.0;
                }
                self.mettre_a_jour_titre();
                return;
            }
        }

        // En combat, les raccourcis restent actifs même si un panneau est ouvert.
        if !panneau_ouvert || self.sim.mode == Mode::Combat {
            // Éditeur
            if self.mode_editeur {
                if code == KeyCode::Digit1 {
                    self.type_selectionne = TypeCase::Herbe;
                    self.mettre_a_jour_titre();
                    return;
                }
                if code == KeyCode::Digit2 {
                    self.type_selectionne = TypeCase::Mur;
                    self.mettre_a_jour_titre();
                    return;
                }
                if code == KeyCode::Digit3 {
                    self.type_selectionne = TypeCase::Eau;
                    self.mettre_a_jour_titre();
                    return;
                }
                if code == KeyCode::Digit4 {
                    self.type_selectionne = TypeCase::Menhir;
                    self.mettre_a_jour_titre();
                    return;
                }
                let delta = match code {
                    KeyCode::ArrowUp => Some((0, -1)),
                    KeyCode::ArrowDown => Some((0, 1)),
                    KeyCode::ArrowLeft => Some((-1, 0)),
                    KeyCode::ArrowRight => Some((1, 0)),
                    _ => None,
                };
                if let Some((dx, dy)) = delta {
                    let nx = (self.cursor.x + dx).clamp(0, self.sim.carte.largeur as i32 - 1);
                    let ny = (self.cursor.y + dy).clamp(0, self.sim.carte.hauteur as i32 - 1);
                    self.cursor = Position::nouveau(nx, ny);
                    self.mettre_a_jour_titre();
                    return;
                }
                if code == KeyCode::Enter {
                    self.sim.carte.set_case(&self.cursor, self.type_selectionne);
                    self.mettre_a_jour_titre();
                    return;
                }
                if code == KeyCode::KeyS && self.ctrl_down {
                    match sauvegarder_map(&self.sim.carte, "ma_map.json") {
                        Ok(_) => self.sim.message_jeu = "Map sauvegardée : ma_map.json".to_string(),
                        Err(e) => self.sim.message_jeu = format!("Erreur : {}", e),
                    }
                    self.mettre_a_jour_titre();
                    return;
                }
                if code == KeyCode::KeyL && self.ctrl_down {
                    match charger_map("ma_map.json") {
                        Ok(nc) => {
                            self.sim.carte = nc;
                            self.sim.message_jeu = "Map chargée : ma_map.json".to_string();
                        }
                        Err(e) => self.sim.message_jeu = format!("Erreur : {}", e),
                    }
                    self.mettre_a_jour_titre();
                    return;
                }
                return;
            }

            // Combat
            if self.sim.mode == Mode::Combat
                && !self.sim.partie.combat_termine
                && self.sim.partie.placement_termine
            {
                // Raccourcis configurés des emplacements de la barre rapide.
                let touche = if let Some(t) = text {
                    t.chars().next().map(|c| c.to_string().to_uppercase())
                } else {
                    None
                };
                let touche = touche.or_else(|| match code {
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
                let mut slot_raccourci: Option<usize> = None; // 0..11 ligne 1, 100..111 ligne 2, 200..211 ligne 3
                if let Some(ref t) = touche {
                    let canon_t = match t.as_str() {
                        "ESPACE" | "SPACE" | "SPACEBAR" | " " => "SPACE".to_string(),
                        s => s.to_string(),
                    };
                    for (i, r) in self.options_raccourcis.iter().enumerate() {
                        let rc = r.trim();
                        if !rc.is_empty() {
                            let canon_r = match rc.to_uppercase().as_str() {
                                "ESPACE" | "SPACE" | "SPACEBAR" | " " => "SPACE".to_string(),
                                s => s.to_string(),
                            };
                            if canon_r == canon_t {
                                slot_raccourci = Some(i);
                                break;
                            }
                        }
                    }
                    if slot_raccourci.is_none() {
                        for (i, r) in self.options_raccourcis2.iter().enumerate() {
                            let rc = r.trim();
                            if !rc.is_empty() {
                                let canon_r = match rc.to_uppercase().as_str() {
                                    "ESPACE" | "SPACE" | "SPACEBAR" | " " => "SPACE".to_string(),
                                    s => s.to_string(),
                                };
                                if canon_r == canon_t {
                                    slot_raccourci = Some(100 + i);
                                    break;
                                }
                            }
                        }
                    }
                    if slot_raccourci.is_none() {
                        for (i, r) in self.options_raccourcis3.iter().enumerate() {
                            let rc = r.trim();
                            if !rc.is_empty() {
                                let canon_r = match rc.to_uppercase().as_str() {
                                    "ESPACE" | "SPACE" | "SPACEBAR" | " " => "SPACE".to_string(),
                                    s => s.to_string(),
                                };
                                if canon_r == canon_t {
                                    slot_raccourci = Some(200 + i);
                                    break;
                                }
                            }
                        }
                    }
                    if slot_raccourci.is_none() {
                        for (i, r) in self.options_raccourcis4.iter().enumerate() {
                            let rc = r.trim();
                            if !rc.is_empty() {
                                let canon_r = match rc.to_uppercase().as_str() {
                                    "ESPACE" | "SPACE" | "SPACEBAR" | " " => "SPACE".to_string(),
                                    s => s.to_string(),
                                };
                                if canon_r == canon_t {
                                    slot_raccourci = Some(300 + i);
                                    break;
                                }
                            }
                        }
                    }
                    if slot_raccourci.is_none() {
                        for (i, r) in self.options_raccourcis5.iter().enumerate() {
                            let rc = r.trim();
                            if !rc.is_empty() {
                                let canon_r = match rc.to_uppercase().as_str() {
                                    "ESPACE" | "SPACE" | "SPACEBAR" | " " => "SPACE".to_string(),
                                    s => s.to_string(),
                                };
                                if canon_r == canon_t {
                                    slot_raccourci = Some(400 + i);
                                    break;
                                }
                            }
                        }
                    }
                    if slot_raccourci.is_none() {
                        for (i, r) in self.options_raccourcis6.iter().enumerate() {
                            let rc = r.trim();
                            if !rc.is_empty() {
                                let canon_r = match rc.to_uppercase().as_str() {
                                    "ESPACE" | "SPACE" | "SPACEBAR" | " " => "SPACE".to_string(),
                                    s => s.to_string(),
                                };
                                if canon_r == canon_t {
                                    slot_raccourci = Some(500 + i);
                                    break;
                                }
                            }
                        }
                    }
                }
                // Coup de poing : sélectionne le sort comme les autres sorts.
                let modificateur = self.ctrl_down || self.shift_down || self.alt_down;
                if !modificateur && let Some(ref t) = touche {
                    let canon_t = match t.as_str() {
                        "ESPACE" | "SPACE" | "SPACEBAR" | " " => "SPACE".to_string(),
                        s => s.to_string(),
                    };
                    let rc = self.options_raccourci_corps_a_corps.trim();
                    let canon_r = if rc.is_empty() {
                        String::new()
                    } else {
                        match rc.to_uppercase().as_str() {
                            "ESPACE" | "SPACE" | "SPACEBAR" | " " => "SPACE".to_string(),
                            s => s.to_string(),
                        }
                    };
                    if !rc.is_empty() && canon_r == canon_t {
                        let so = self
                            .sim
                            .partie
                            .sorts
                            .iter()
                            .find(|x| x.nom == "Coup de Poing")
                            .cloned()
                            .or_else(|| {
                                mon_jeu_dragon::donnees::charger_sorts()
                                    .into_iter()
                                    .find(|x| x.nom == "Coup de Poing")
                            });
                        if let Some(so) = so
                            && self.sim.partie.sort_lancable(&so)
                        {
                            self.sim.partie.sort = so.clone();
                            self.sim.partie.carac_lanceur = self
                                .sim
                                .heros
                                .stats()
                                .caracteristiques
                                .get(self.sim.partie.sort.caracteristique);
                            self.sort_selectionne = true;
                        }
                        self.mettre_a_jour_titre();
                        return;
                    }
                }

                if !modificateur && let Some(i) = slot_raccourci {
                    // i < 12 : ligne 1 ; i < 200 : ligne 2 ; sinon ligne 3.
                    let nom_sort = if i < 12 {
                        self.barre_sorts[i].clone()
                    } else if i < 200 {
                        self.barre_sorts2[i - 100].clone()
                    } else if i < 300 {
                        self.barre_sorts3[i - 200].clone()
                    } else if i < 400 {
                        self.barre_sorts4[i - 300].clone()
                    } else if i < 500 {
                        self.barre_sorts5[i - 400].clone()
                    } else {
                        self.barre_sorts6[i - 500].clone()
                    };
                    if let Some(nom) = nom_sort
                        && let Some(so) = self.sim.partie.sorts.iter().find(|x| x.nom == nom)
                        && self.sim.partie.sort_lancable(so)
                    {
                        self.sim.partie.sort = so.clone();
                        self.sim.partie.carac_lanceur = self
                            .sim
                            .heros
                            .stats()
                            .caracteristiques
                            .get(self.sim.partie.sort.caracteristique);
                        self.sort_selectionne = true;
                    }
                    self.mettre_a_jour_titre();
                    return;
                }

                let i_sort = match code {
                    KeyCode::Digit1 => Some(0usize),
                    KeyCode::Digit2 => Some(1),
                    KeyCode::Digit3 => Some(2),
                    KeyCode::Digit4 => Some(3),
                    KeyCode::Digit5 => Some(4),
                    KeyCode::Digit6 => Some(5),
                    KeyCode::Digit7 => Some(6),
                    KeyCode::Digit8 => Some(7),
                    KeyCode::Digit9 => Some(8),
                    _ => None,
                };
                if !modificateur && let Some(i) = i_sort {
                    let nom_sort = self
                        .barre_sorts
                        .get(i)
                        .and_then(|x| x.clone())
                        .or_else(|| self.sim.partie.sorts.get(i).map(|s| s.nom.clone()));
                    if let Some(nom) = nom_sort
                        && let Some(so) = self.sim.partie.sorts.iter().find(|x| x.nom == nom)
                        && self.sim.partie.sort_lancable(so)
                    {
                        self.sim.partie.sort = so.clone();
                        self.sim.partie.carac_lanceur = self
                            .sim
                            .heros
                            .stats()
                            .caracteristiques
                            .get(self.sim.partie.sort.caracteristique);
                        self.sort_selectionne = true;
                    }
                    self.mettre_a_jour_titre();
                    return;
                }
                if code == KeyCode::Space && self.sim.partie.etat.est_tour_joueur() {
                    if self.sim.anim_en_cours {
                        // On laisse le déplacement se terminer avant de passer le tour.
                        self.sim.fin_tour_demandee = true;
                    } else {
                        self.sim.cible_en_attente = None;
                        self.sim.partie.terminer_tour_joueur();
                        self.sim.monstre_attente = 0.0;
                    }
                    self.mettre_a_jour_titre();
                    return;
                }
            }

            // Multijoueur
            if self.sim.mode == Mode::Multijoueur {
                let mut perte: Option<String> = None;
                if let Some(c) = self.client.as_mut() {
                    c.mettre_a_jour();
                    if !c.connecte {
                        perte = Some(
                            c.refus
                                .clone()
                                .unwrap_or_else(|| "Connexion perdue.".to_string()),
                        );
                    } else {
                        if c.etat.as_ref().is_some_and(|e| e.termine) && code == KeyCode::KeyR {
                            let _ = c.envoyer(Action::Revanche);
                        }
                        if c.est_mon_tour() {
                            // déplacement/sort gérés par souris (voir MouseInput)
                        }
                        if code == KeyCode::Space {
                            let _ = c.envoyer(Action::FinDeTour);
                        }
                    }
                }
                if let Some(raison) = perte {
                    self.client = None;
                    self.sim.mode = Mode::Exploration;
                    self.sim.message_jeu = format!("Connexion fermée : {}", raison);
                }
                self.mettre_a_jour_titre();
                return;
            }
        }
        self.mettre_a_jour_titre();
    }
}
