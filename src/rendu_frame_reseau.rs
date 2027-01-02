use super::*;

impl App {
    /// Reçoit les messages du serveur et gère refus et déconnexion.
    pub(crate) fn traiter_reseau(&mut self) {
        let Some(c) = self.client.as_mut() else {
            return;
        };
        c.mettre_a_jour();
        let recus = std::mem::take(&mut c.chat_recus);
        let connecte = c.connecte;
        let authentifie = c.authentifie;
        // Avant le jeu, un refus met fin à la tentative d'identification.
        let refus = c.refus.clone();
        for (canal_nom, expediteur, texte, _seq) in recus {
            if let Some(canal) = CanalChat::depuis_nom(&canal_nom) {
                self.sim.ajouter_message_chat(canal, expediteur, texte);
            }
        }
        if self.etat_ecran.ecran == Ecran::EnJeu {
            if !connecte {
                self.quitter_serveur();
                self.etat_ecran
                    .deconnexion("Connexion au serveur perdue.".to_string());
            }
        } else if refus.is_some() || !connecte {
            self.quitter_serveur();
            self.etat_ecran
                .connexion_echouee(refus.unwrap_or_else(|| "Connexion perdue.".to_string()));
        } else if authentifie && self.etat_ecran.ecran == Ecran::Titre {
            self.etat_ecran.authentification_reussie();
        }
    }
}
