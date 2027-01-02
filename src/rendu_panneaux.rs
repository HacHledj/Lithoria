use super::*;

type DonneesChat<'a> = (
    &'a [MessageChat],
    &'a [bool; 4],
    &'a [u32; 4],
    &'a str,
    bool,
    bool,
);

type DefilementChat<'a> = (
    &'a mut f32,
    &'a mut f32,
    &'a mut f32,
    &'a mut f32,
    &'a mut f32,
    &'a mut f32,
    &'a mut f32,
);

impl App {
    pub fn dessiner_panneau_fiche(
        moteur: &mut Moteur3D,
        module: &ModuleHud,
        heros: &Heros,
        modif_carac: &[i32; 6],
        champ: (Option<usize>, &str),
        message_panneau: &str,
        souris: ((f32, f32), bool),
    ) {
        let (champ_carac, texte_champ) = champ;
        let (souris, curseur_visible) = souris;
        let (x0, y0) = module.position;
        let (largeur, hauteur) = module.taille;
        let etat = module;
        let x = x0 + 24.0;
        let mut y = y0 + etat.hauteur_barre() + 12.0;
        let stats = heros.stats();
        moteur.ui_text(
            x,
            y,
            &format!("Nom : {}", heros.nom),
            22.0,
            [1.0, 1.0, 1.0, 1.0],
        );
        y += 32.0;
        moteur.ui_text(
            x,
            y,
            &format!("Classe : {}   |   Niveau {}", heros.classe, heros.niveau),
            16.0,
            [1.0, 1.0, 1.0, 1.0],
        );
        y += 32.0;
        moteur.ui_text(
            x,
            y,
            &format!(
                "Expérience : {} / {}",
                heros.experience,
                Heros::experience_requise(heros.niveau)
            ),
            16.0,
            [1.0, 1.0, 1.0, 1.0],
        );
        y += 32.0;
        // Jauge d'experience.
        let req_xp = Heros::experience_requise(heros.niveau).max(1);
        let ratio_xp = (heros.experience as f32 / req_xp as f32).clamp(0.0, 1.0);
        let bar_w = largeur - 48.0;
        let bar_h = 12.0;
        let xp_bar_y = y;
        moteur.ui_rect(x, y, bar_w, bar_h, [0.15, 0.15, 0.2, 0.95]);
        moteur.ui_rect(
            x,
            y,
            bar_w * ratio_xp,
            bar_h,
            [0.7059, 0.3373, 0.9216, 0.95],
        );
        // Infobulle au survol de la barre d'expérience.
        if souris.0 >= x
            && souris.0 <= x + bar_w
            && souris.1 >= xp_bar_y
            && souris.1 <= xp_bar_y + bar_h
        {
            Self::dessiner_infobulle_survol(
                moteur,
                souris.0,
                souris.1,
                &format!("Expérience : {} / {}", heros.experience, req_xp),
            );
        }
        for i in 1..=20 {
            let pct = i as f32 * 0.05;
            let tx = x + bar_w * pct;
            let tick_h = if i % 2 == 0 { bar_h } else { bar_h * 0.5 };
            moteur.ui_rect(tx - 1.0, y, 2.0, tick_h, [0.9, 0.9, 0.9, 0.9]);
        }
        y += bar_h + 8.0;
        let spent = [
            heros.points_repartis.vitalite as i32,
            heros.points_repartis.force as i32,
            heros.points_repartis.intelligence as i32,
            heros.points_repartis.chance as i32,
            heros.points_repartis.agilite as i32,
            heros.points_repartis.sagesse as i32,
        ];
        moteur.ui_text(
            x,
            y,
            &format!(
                "PV {}   PA {}   PM {}   PO {}",
                stats.pv_max, stats.pa, stats.pm, stats.po
            ),
            16.0,
            [1.0, 1.0, 1.0, 1.0],
        );
        y += 32.0;
        // Une ligne par caracteristique : MIN  -1  quantite  +1  MAX.
        let c = &stats.caracteristiques;
        let noms = [
            "Vitalité",
            "Force",
            "Intelligence",
            "Chance",
            "Agilité",
            "Sagesse",
        ];
        let vals = [
            c.vitalite,
            c.force,
            c.intelligence,
            c.chance,
            c.agilite,
            c.sagesse,
        ];
        let mut info_bouton: Option<&'static str> = None;
        for i in 0..6 {
            let by = y + i as f32 * 40.0;
            let val_affiche = (vals[i] as i32 - spent[i] + modif_carac[i]).max(0) as u32;
            moteur.ui_text(
                x,
                by + 6.0,
                &format!("{} : {}", noms[i], val_affiche),
                16.0,
                [1.0, 1.0, 1.0, 1.0],
            );
            let dans_ligne = souris.1 >= by && souris.1 <= by + 28.0;
            let sur_bouton =
                |bx: f32, bw: f32| dans_ligne && souris.0 >= x + bx && souris.0 <= x + bx + bw;
            let survol_min = sur_bouton(150.0, 50.0);
            let survol_moins = sur_bouton(210.0, 40.0);
            let survol_champ = sur_bouton(260.0, 60.0);
            let survol_plus = sur_bouton(330.0, 40.0);
            let survol_max = sur_bouton(380.0, 50.0);
            // MIN
            let fond_min = if survol_min {
                [0.45, 0.25, 0.25, 0.98]
            } else {
                [0.3, 0.15, 0.15, 0.9]
            };
            moteur.ui_rect(x + 150.0, by, 50.0, 28.0, fond_min);
            moteur.ui_text(x + 160.0, by + 6.0, "MIN", 14.0, [1.0, 1.0, 1.0, 1.0]);
            // -1
            let fond_moins = if survol_moins {
                [0.45, 0.25, 0.25, 0.98]
            } else {
                [0.3, 0.15, 0.15, 0.9]
            };
            moteur.ui_rect(x + 210.0, by, 40.0, 28.0, fond_moins);
            moteur.ui_text(x + 222.0, by + 6.0, "-1", 14.0, [1.0, 1.0, 1.0, 1.0]);
            // Champ quantite.
            let field_color = if champ_carac == Some(i) {
                [0.05, 0.05, 0.12, 0.95]
            } else if survol_champ {
                [0.18, 0.18, 0.34, 0.98]
            } else {
                [0.1, 0.1, 0.2, 0.95]
            };
            if champ_carac == Some(i) {
                moteur.ui_rect(x + 258.0, by - 2.0, 64.0, 32.0, [0.18, 0.18, 0.34, 0.98]);
            }
            moteur.ui_rect(x + 260.0, by, 60.0, 28.0, field_color);
            let texte = if champ_carac == Some(i) {
                texte_champ
            } else {
                ""
            };
            let mut affiche = if texte.is_empty() {
                modif_carac[i].to_string()
            } else {
                texte.to_string()
            };
            if champ_carac == Some(i) && curseur_visible {
                affiche.push('|');
            }
            moteur.ui_text(x + 268.0, by + 6.0, &affiche, 14.0, [1.0, 1.0, 1.0, 1.0]);
            // +1
            let fond_plus = if survol_plus {
                [0.25, 0.45, 0.25, 0.98]
            } else {
                [0.15, 0.3, 0.15, 0.9]
            };
            moteur.ui_rect(x + 330.0, by, 40.0, 28.0, fond_plus);
            moteur.ui_text(x + 342.0, by + 6.0, "+1", 14.0, [1.0, 1.0, 1.0, 1.0]);
            // MAX
            let fond_max = if survol_max {
                [0.25, 0.45, 0.25, 0.98]
            } else {
                [0.15, 0.3, 0.15, 0.9]
            };
            moteur.ui_rect(x + 380.0, by, 50.0, 28.0, fond_max);
            moteur.ui_text(x + 390.0, by + 6.0, "MAX", 14.0, [1.0, 1.0, 1.0, 1.0]);
            if survol_min {
                info_bouton = Some("Mettre la caractéristique au minimum");
            } else if survol_moins {
                info_bouton = Some("Diminuer la caractéristique de 1");
            } else if survol_plus {
                info_bouton = Some("Augmenter la caractéristique de 1");
            } else if survol_max {
                info_bouton = Some("Mettre la caractéristique au maximum");
            }
        }
        if let Some(t) = info_bouton {
            Self::dessiner_infobulle_survol(moteur, souris.0, souris.1, t);
        }
        y += 6.0 * 40.0 + 10.0;
        let spent2 = [
            heros.points_repartis.force as i32,
            heros.points_repartis.agilite as i32,
            heros.points_repartis.intelligence as i32,
            heros.points_repartis.chance as i32,
            heros.points_repartis.vitalite as i32,
            heros.points_repartis.sagesse as i32,
        ];
        let total_dispo2 = heros.points_carac as i32 + spent2.iter().sum::<i32>();
        let restants2 = (total_dispo2 - modif_carac.iter().sum::<i32>()).max(0);
        // Compteur a gauche du bouton Valider.
        moteur.ui_text(
            x,
            y + 9.0,
            &format!("Points à répartir : {} / {}", restants2, total_dispo2),
            13.0,
            [0.83, 0.83, 0.83, 1.0],
        );
        let survol_reinit = souris.0 >= x + 272.0
            && souris.0 <= x + 272.0 + 32.0
            && souris.1 >= y
            && souris.1 <= y + 32.0;
        let survol_valider = souris.0 >= x + 310.0
            && souris.0 <= x + 310.0 + 120.0
            && souris.1 >= y
            && souris.1 <= y + 32.0;
        // Bouton réinitialiser : carré avec une flèche circulaire.
        let fond_reinit = if survol_reinit {
            [0.45, 0.25, 0.25, 0.98]
        } else {
            [0.3, 0.15, 0.15, 0.95]
        };
        moteur.ui_rect(x + 272.0, y, 32.0, 32.0, fond_reinit);
        Self::dessiner_fleche_circulaire(
            moteur,
            x + 288.0,
            y + 16.0,
            9.0,
            2.5,
            [1.0, 1.0, 1.0, 1.0],
        );
        // Bouton Valider.
        let fond_valider = if survol_valider {
            [0.25, 0.45, 0.75, 0.98]
        } else {
            [0.15, 0.3, 0.5, 0.95]
        };
        moteur.ui_rect(x + 310.0, y, 120.0, 32.0, fond_valider);
        let valider_w = moteur.ui_text_largeur("Valider", 16.0);
        moteur.ui_text(
            x + 310.0 + (120.0 - valider_w) / 2.0,
            y + 8.0,
            "Valider",
            16.0,
            [1.0, 1.0, 1.0, 1.0],
        );
        // Infobule discrète au survol des deux boutons.
        if survol_reinit {
            Self::dessiner_infobulle_survol(
                moteur,
                souris.0,
                souris.1,
                "Annuler les modifications en attente",
            );
        } else if survol_valider {
            Self::dessiner_infobulle_survol(
                moteur,
                souris.0,
                souris.1,
                "Appliquer les points répartis",
            );
        }
        if !message_panneau.is_empty() {
            // Le message ancré en bas ne fait pas partie du contenu mesuré.
            moteur.ui_mesure_pause();
            moteur.ui_text(
                x,
                y0 + hauteur - 56.0,
                message_panneau,
                18.0,
                [1.0, 0.65, 0.0, 1.0],
            );
            moteur.ui_mesure_reprendre();
        }
    }

    pub fn dessiner_panneau_sorts(
        moteur: &mut Moteur3D,
        module: &ModuleHud,
        heros: &Heros,
        onglet_actif: usize,
        message_panneau: &str,
        souris: (f32, f32),
    ) {
        let (x0, y0) = module.position;
        let etat = module;
        let hauteur = module.taille.1;
        // Marges uniformes de 24 px à gauche et à droite, comme les autres panneaux.
        let x = x0 + 24.0;
        let y = y0 + etat.hauteur_barre() + 12.0;
        // Onglets.
        let tab_y = y + 4.0;
        let tab_h = 28.0_f32;
        let tab_w = (etat.taille.0 - 48.0 - 4.0) / 2.0;
        let nom_classe = heros.classe.to_uppercase();
        let onglets = [nom_classe.as_str(), "COMMUNS"];
        for (k, label) in onglets.iter().enumerate() {
            let tx = x + k as f32 * (tab_w + 4.0);
            let actif = k == onglet_actif;
            let survole = souris.0 >= tx
                && souris.0 <= tx + tab_w
                && souris.1 >= tab_y
                && souris.1 <= tab_y + tab_h;
            let col = if actif {
                if survole {
                    [0.32, 0.44, 0.68, 0.98]
                } else {
                    [0.25, 0.35, 0.55, 0.95]
                }
            } else if survole {
                [0.24, 0.26, 0.36, 0.95]
            } else {
                [0.15, 0.15, 0.2, 0.9]
            };
            moteur.ui_rect(tx, tab_y, tab_w, tab_h, col);
            let tw = moteur.ui_text_largeur(label, 12.0);
            moteur.ui_text(
                tx + (tab_w - tw) / 2.0,
                tab_y + moteur.ui_decalage_vertical(12.0, tab_h),
                label,
                12.0,
                [1.0, 1.0, 1.0, 1.0],
            );
        }
        // Liste active selon l'onglet.
        let liste: Vec<String> = if onglet_actif == 0 {
            heros
                .sorts
                .iter()
                .filter(|n| !mon_jeu_dragon::donnees::est_sort_commun(n))
                .cloned()
                .collect()
        } else {
            heros
                .sorts
                .iter()
                .filter(|n| mon_jeu_dragon::donnees::est_sort_commun(n))
                .cloned()
                .collect()
        };
        if liste.is_empty() {
            moteur.ui_text(
                x + 16.0,
                y + 40.0,
                "(aucun sort)",
                18.0,
                [0.83, 0.83, 0.83, 1.0],
            );
        } else {
            let icon = 30.0;
            let entry_w = 120.0;
            let entry_h = 34.0;
            let gap = 4.0;
            let cols = 3usize;
            for (i, sort) in liste.iter().enumerate() {
                let col = i % cols;
                let row = i / cols;
                let cx = x + col as f32 * (entry_w + gap);
                let cy = y + 40.0 + row as f32 * (entry_h + gap);
                let survole = souris.0 >= cx
                    && souris.0 <= cx + entry_w
                    && souris.1 >= cy
                    && souris.1 <= cy + entry_h;
                let fond_entree = if survole {
                    [0.18, 0.22, 0.38, 0.75]
                } else {
                    [0.1, 0.1, 0.18, 0.35]
                };
                moteur.ui_rect(cx, cy, entry_w, entry_h, fond_entree);
                moteur.ui_rect(
                    cx,
                    cy,
                    icon,
                    icon,
                    if survole {
                        [0.22, 0.22, 0.38, 0.9]
                    } else {
                        [0.12, 0.12, 0.22, 0.8]
                    },
                );
                moteur.ui_text(
                    cx + icon + 6.0,
                    cy + moteur.ui_decalage_vertical(11.0, icon),
                    sort,
                    11.0,
                    [1.0, 1.0, 1.0, 1.0],
                );
            }
        }
        if !message_panneau.is_empty() {
            moteur.ui_text(
                x,
                y0 + hauteur - 56.0,
                message_panneau,
                18.0,
                [1.0, 0.65, 0.0, 1.0],
            );
        }
    }

    /// Retrouve un sort par son nom : sorts du héros, puis données du jeu.
    pub fn sort_par_nom(
        sorts: &[mon_jeu_dragon::sort::Sort],
        nom: &str,
    ) -> Option<mon_jeu_dragon::sort::Sort> {
        sorts.iter().find(|x| x.nom == nom).cloned().or_else(|| {
            mon_jeu_dragon::donnees::charger_sorts()
                .into_iter()
                .find(|x| x.nom == nom)
        })
    }

    /// Sorts de la classe (onglet classe) présents dans le panneau Sorts.
    pub fn sorts_panneau_classe(&self) -> Vec<String> {
        self.sim
            .heros
            .sorts
            .iter()
            .filter(|n| !mon_jeu_dragon::donnees::est_sort_commun(n))
            .cloned()
            .collect()
    }

    /// Sorts communs (onglet communs).
    pub fn sorts_panneau_communs(&self) -> Vec<String> {
        self.sim
            .heros
            .sorts
            .iter()
            .filter(|n| mon_jeu_dragon::donnees::est_sort_commun(n))
            .cloned()
            .collect()
    }

    /// Liste active selon l'onglet.
    pub fn sorts_panneau_actifs(&self) -> Vec<String> {
        if self.sorts_onglet == 0 {
            self.sorts_panneau_classe()
        } else {
            self.sorts_panneau_communs()
        }
    }

    pub fn dessiner_panneau_inventaire(
        moteur: &mut Moteur3D,
        module: &ModuleHud,
        heros: &Heros,
        message_panneau: &str,
        souris: (f32, f32),
    ) {
        let (x0, y0) = module.position;
        let etat = module;
        let hauteur = module.taille.1;

        // Partie gauche : equipement porte.
        let left_x = x0 + 24.0;
        moteur.ui_text(
            left_x,
            y0 + etat.hauteur_barre() + 12.0,
            "Équipement",
            20.0,
            [1.0, 0.84, 0.0, 1.0],
        );
        let slot_size = 45.0;
        for (empl, sx, sy) in App::positions_slots_equipement(x0, y0) {
            let survole = souris.0 >= sx
                && souris.0 <= sx + slot_size
                && souris.1 >= sy
                && souris.1 <= sy + slot_size;
            let fond = if survole {
                [0.2, 0.22, 0.38, 0.9]
            } else {
                [0.12, 0.12, 0.22, 0.8]
            };
            moteur.ui_rect(sx, sy, slot_size, slot_size, fond);
            moteur.ui_text(sx, sy - 14.0, empl.nom(), 10.0, [0.83, 0.83, 0.83, 1.0]);
            if let Some(obj) = heros.equipement.lire(empl) {
                moteur.ui_text(sx + 3.0, sy + 6.0, &obj.nom, 9.0, [1.0, 1.0, 1.0, 1.0]);
            } else {
                moteur.ui_text(sx + 12.0, sy + 16.0, "vide", 10.0, [0.5, 0.5, 0.5, 1.0]);
            }
        }

        // Partie droite : sac en grille.
        let grid_x = x0 + 360.0;
        moteur.ui_text(
            grid_x,
            y0 + etat.hauteur_barre() + 12.0,
            &format!("Sac ({} objet(s))", heros.inventaire.len()),
            20.0,
            [1.0, 0.84, 0.0, 1.0],
        );
        let cell = 45.0;
        let gap = 4.0;
        let cols = 5usize;
        if heros.inventaire.is_empty() {
            moteur.ui_text(
                grid_x + 16.0,
                y0 + 70.0,
                "(vide — gagne des combats pour du butin)",
                16.0,
                [0.83, 0.83, 0.83, 1.0],
            );
        }
        for (i, objet) in heros.inventaire.iter().enumerate() {
            let col = i % cols;
            let row = i / cols;
            let cx = grid_x + col as f32 * (cell + gap);
            let cy = y0 + 70.0 + row as f32 * (cell + gap);
            let survole =
                souris.0 >= cx && souris.0 <= cx + cell && souris.1 >= cy && souris.1 <= cy + cell;
            let fond = if survole {
                [0.2, 0.22, 0.38, 0.9]
            } else {
                [0.12, 0.12, 0.22, 0.8]
            };
            moteur.ui_rect(cx, cy, cell, cell, fond);
            moteur.ui_text(cx + 2.0, cy + 2.0, &objet.nom, 10.0, [1.0, 1.0, 1.0, 1.0]);
            moteur.ui_text(
                cx + 2.0,
                cy + 22.0,
                objet.emplacement.nom(),
                9.0,
                [0.83, 0.83, 0.83, 1.0],
            );
        }

        if !message_panneau.is_empty() {
            moteur.ui_text(
                left_x,
                y0 + hauteur - 30.0,
                message_panneau,
                16.0,
                [1.0, 0.65, 0.0, 1.0],
            );
        }
    }

    pub fn positions_slots_equipement(x0: f32, y0: f32) -> Vec<(Emplacement, f32, f32)> {
        let mut v = Vec::new();
        let gauche = [
            Emplacement::Tete,
            Emplacement::EpauleG,
            Emplacement::Torse,
            Emplacement::PoignetG,
            Emplacement::MainsG,
            Emplacement::ArmeG,
            Emplacement::Jambe,
            Emplacement::PiedG,
            Emplacement::DoigtG,
        ];
        let droite = [
            Emplacement::Cou,
            Emplacement::EpauleD,
            Emplacement::Cape,
            Emplacement::PoignetD,
            Emplacement::MainsD,
            Emplacement::ArmeD,
            Emplacement::Ceinture,
            Emplacement::PiedD,
            Emplacement::DoigtD,
        ];
        // Espacement vertical de 60 px : 45 px pour l'emplacement et 15 px
        // pour son libelle, sans chevaucher l'emplacement precedent.
        for (i, e) in gauche.iter().enumerate() {
            v.push((*e, x0 + 22.5, y0 + 82.0 + i as f32 * 60.0));
        }
        for (i, e) in droite.iter().enumerate() {
            v.push((*e, x0 + 282.5, y0 + 82.0 + i as f32 * 60.0));
        }
        let pierres = [
            Emplacement::Pierre1,
            Emplacement::Pierre2,
            Emplacement::Pierre3,
            Emplacement::Pierre4,
            Emplacement::Pierre5,
            Emplacement::Pierre6,
        ];
        for (i, e) in pierres.iter().enumerate() {
            v.push((*e, x0 + 22.5 + i as f32 * 52.0, y0 + 632.0));
        }
        v
    }

    /// Module Chat : rendu dedie (canaux, messages, saisie).
    pub fn dessiner_module_chat(
        m: &mut Moteur3D,
        etat: &mut ModuleHud,
        donnees: DonneesChat<'_>,
        defilement: DefilementChat<'_>,
        souris: (f32, f32),
        curseur_visible: bool,
    ) {
        let (
            chat_messages,
            chat_canaux_actifs,
            chat_notif,
            chat_texte_saisi,
            chat_saisie_active,
            chat_auto_scroll,
        ) = donnees;
        let (
            chat_scroll,
            chat_msg_top,
            chat_msg_h,
            chat_max_scroll,
            chat_track_x,
            chat_track_y,
            chat_track_h,
        ) = defilement;
        let (x0, y0) = etat.position;
        let w = etat.taille.0;
        let h = etat.taille.1;
        // Boutons cochables des canaux (en haut du module).
        let nb_canaux = CANAUX_CHAT.len();
        let btn_gap = 4.0f32;
        let btn_h = 20.0f32;
        let btn_w = (w - 12.0 - btn_gap * (nb_canaux as f32 - 1.0)) / nb_canaux as f32;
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
        let mut visibles: Vec<&MessageChat> = chat_messages
            .iter()
            .filter(|msg| {
                CANAUX_CHAT
                    .iter()
                    .enumerate()
                    .any(|(i, c)| *c == msg.canal && chat_canaux_actifs[i])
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
                                if !chunk.is_empty() && m.ui_text_largeur(&cand, text_size) > max_w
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
        if chat_auto_scroll {
            *chat_scroll = (total_h - visible_h).max(0.0);
        }
        let max_scroll = (total_h - visible_h).max(0.0);
        // Ancrage en bas : si le contenu est plus court que la zone,
        // les lignes commencent par le bas et montent.
        let bottom_anchor = (visible_h - total_h).max(0.0);
        if *chat_scroll < 0.0 {
            *chat_scroll = 0.0;
        }
        if *chat_scroll > max_scroll {
            *chat_scroll = max_scroll;
        }
        // Métriques pour la molette et la barre.
        *chat_msg_top = msg_top;
        *chat_msg_h = visible_h;
        *chat_max_scroll = max_scroll;
        let track_x = x0 + w - 14.0;
        let track_y = msg_top;
        let track_h = visible_h;
        *chat_track_x = track_x;
        *chat_track_y = track_y;
        *chat_track_h = track_h;
        // Dessin des lignes visibles selon le défilement.
        // Le texte est découpé (scissor) à la zone grise des messages :
        // il ne déborde jamais et disparaît progressivement en défilant.
        let top = *chat_scroll;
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
            m.ui_rect(track_x, track_y, 6.0, track_h, [0.15, 0.15, 0.22, 0.9]);
            let ratio = visible_h / total_h;
            let bar_h = (visible_h * ratio).max(20.0);
            let bar_y = track_y
                + if max_scroll > 0.0 {
                    (*chat_scroll / max_scroll) * (track_h - bar_h)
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
                let actif = chat_canaux_actifs[i];
                let (mx, my) = souris;
                let survole = mx >= bx && mx <= bx + btn_w && my >= by && my <= by + btn_h;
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
                let notif = chat_notif[i];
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
            let (mx, my) = souris;
            let mut bx2 = x0 + 6.0;
            for canal in CANAUX_CHAT.iter() {
                if mx >= bx2 && mx <= bx2 + btn_w && my >= by && my <= by + btn_h {
                    Self::dessiner_infobulle_survol(m, mx, my, &format!("Canal {}", canal.nom()));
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
        let (mx, my) = souris;
        let survol_saisie =
            mx >= x0 + 6.0 && mx <= x0 + w - 6.0 && my >= y0 + h - 30.0 && my <= y0 + h - 6.0;
        let fond_saisie = if chat_saisie_active {
            [0.05, 0.05, 0.12, 0.95]
        } else if survol_saisie {
            [0.18, 0.18, 0.34, 0.98]
        } else {
            [0.12, 0.12, 0.22, 0.9]
        };
        if chat_saisie_active {
            m.ui_rect(
                x0 + 4.0,
                y0 + h - 32.0,
                w - 8.0,
                28.0,
                [0.18, 0.18, 0.34, 0.98],
            );
        }
        m.ui_rect(x0 + 6.0, y0 + h - 30.0, w - 12.0, 24.0, fond_saisie);
        if chat_saisie_active {
            let aff = if curseur_visible {
                if chat_texte_saisi.is_empty() {
                    "|".to_string()
                } else {
                    format!("{}|", chat_texte_saisi)
                }
            } else {
                chat_texte_saisi.to_string()
            };
            m.ui_text(x0 + 10.0, y0 + h - 26.0, &aff, 11.0, [1.0, 1.0, 1.0, 1.0]);
        } else if chat_texte_saisi.is_empty() {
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
                chat_texte_saisi,
                11.0,
                [0.9, 0.9, 0.9, 1.0],
            );
        }
        etat.enregistrer_min_contenu(220.0, 110.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn positions_slots_equipement_nombre_et_premier() {
        let v = App::positions_slots_equipement(100.0, 200.0);
        // 9 gauche + 9 droite + 6 pierres = 24.
        assert_eq!(v.len(), 24);
        assert_eq!(v[0].0, Emplacement::Tete);
        assert_eq!(v[0].1, 122.5);
        assert_eq!(v[0].2, 282.0);
        // Dernier slot de pierre.
        assert_eq!(v[23].0, Emplacement::Pierre6);
    }

    #[test]
    fn positions_slots_equipement_espacement_vertical() {
        let v = App::positions_slots_equipement(0.0, 0.0);
        // Deuxième slot gauche à +60 px.
        assert_eq!(v[1].2, 82.0 + 60.0);
        // Premier slot droit.
        assert_eq!(v[9].1, 282.5);
    }
}
