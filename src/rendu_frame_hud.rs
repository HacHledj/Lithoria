use super::*;

impl App {
    /// Affiche les écrans d'entree (titre / connexion / serveurs).
    pub(crate) fn dessiner_ecrans_entree(&mut self, curseur_visible_entree: bool) {
        if let Some(m) = self.moteur.as_mut() {
            let sw = m.size.width as f32;
            let sh = m.size.height as f32;
            m.ui_rect(0.0, 0.0, sw, sh, [0.05, 0.05, 0.1, 1.0]);
            match self.etat_ecran.ecran {
                Ecran::Titre => {
                    let e = &self.etat_ecran;
                    let [pseudo, mot_de_passe, connexion, creation] = App::zones_titre(sw, sh);
                    m.ui_rect(
                        sw / 2.0 - 40.0,
                        sh / 2.0 - 230.0,
                        80.0,
                        80.0,
                        [0.8, 0.6, 0.2, 1.0],
                    );
                    let titre = "LITHORIA";
                    let tw = m.ui_text_largeur(titre, 48.0);
                    m.ui_text(
                        (sw - tw) / 2.0,
                        sh / 2.0 - 135.0,
                        titre,
                        48.0,
                        [1.0, 0.9, 0.5, 1.0],
                    );
                    let masque = "*".repeat(e.mot_de_passe.chars().count());
                    for ([x, y, w, h], libelle, valeur, champ) in [
                        (pseudo, "Pseudo", e.pseudo.as_str(), Champ::Pseudo),
                        (
                            mot_de_passe,
                            "Mot de passe",
                            masque.as_str(),
                            Champ::MotDePasse,
                        ),
                    ] {
                        let actif = e.champ == champ;
                        m.ui_text(x, y - 20.0, libelle, 14.0, [0.8, 0.8, 0.8, 1.0]);
                        let fond = if actif {
                            [0.25, 0.35, 0.55, 1.0]
                        } else {
                            [0.18, 0.18, 0.28, 1.0]
                        };
                        m.ui_rect(x, y, w, h, fond);
                        let curseur = if actif && curseur_visible_entree {
                            "|"
                        } else {
                            ""
                        };
                        m.ui_text(
                            x + 10.0,
                            y + (h - 16.0) / 2.0,
                            &format!("{}{}", valeur, curseur),
                            16.0,
                            [1.0, 1.0, 1.0, 1.0],
                        );
                    }
                    for ([x, y, w, h], libelle, fond) in [
                        (connexion, "Se connecter", [0.2, 0.5, 0.3, 1.0]),
                        (creation, "CrÃ©er un compte", [0.2, 0.3, 0.5, 1.0]),
                    ] {
                        m.ui_rect(x, y, w, h, fond);
                        let tl = m.ui_text_largeur(libelle, 16.0);
                        m.ui_text(
                            x + (w - tl) / 2.0,
                            y + (h - 16.0) / 2.0,
                            libelle,
                            16.0,
                            [1.0, 1.0, 1.0, 1.0],
                        );
                    }
                    let (message, couleur) = if e.en_connexion {
                        ("Connexion...", [0.8, 0.8, 1.0, 1.0])
                    } else {
                        (e.erreur.as_deref().unwrap_or(""), [1.0, 0.4, 0.4, 1.0])
                    };
                    let tm = m.ui_text_largeur(message, 16.0);
                    m.ui_text((sw - tm) / 2.0, sh / 2.0 + 80.0, message, 16.0, couleur);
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
                    let bw = 200.0_f32;
                    let bh = 44.0_f32;
                    let bx = (sw - bw) / 2.0;
                    let by = sh / 2.0 + 40.0;
                    m.ui_rect(bx, by, bw, bh, [0.2, 0.5, 0.3, 1.0]);
                    let pt = "Jouer";
                    let tp = m.ui_text_largeur(pt, 18.0);
                    m.ui_text(
                        bx + (bw - tp) / 2.0,
                        by + 12.0,
                        pt,
                        18.0,
                        [1.0, 1.0, 1.0, 1.0],
                    );
                    let rbw = 200.0_f32;
                    let rbh = 36.0_f32;
                    let rbx = (sw - rbw) / 2.0;
                    let rby = sh / 2.0 + 100.0;
                    m.ui_rect(rbx, rby, rbw, rbh, [0.3, 0.2, 0.2, 1.0]);
                    let rt = "Se dÃ©connecter";
                    let tr = m.ui_text_largeur(rt, 16.0);
                    m.ui_text(
                        rbx + (rbw - tr) / 2.0,
                        rby + 10.0,
                        rt,
                        16.0,
                        [1.0, 1.0, 1.0, 1.0],
                    );
                    if self.etat_ecran.en_connexion {
                        let message = "Connexion...";
                        let tm = m.ui_text_largeur(message, 16.0);
                        m.ui_text(
                            (sw - tm) / 2.0,
                            sh / 2.0 + 150.0,
                            message,
                            16.0,
                            [0.8, 0.8, 1.0, 1.0],
                        );
                    }
                }
                Ecran::EnJeu => {}
            }
        }
    }
}
