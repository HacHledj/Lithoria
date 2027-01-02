//! Taille et agrandissement de la fenêtre, conservés d'un lancement à l'autre.

use serde::{Deserialize, Serialize};
use winit::dpi::PhysicalSize;
use winit::window::{Window, WindowAttributes};

const CHEMIN_FENETRE: &str = "fenetre.json";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct EtatFenetre {
    pub agrandie: bool,
    /// Taille intérieure choisie hors agrandissement, en pixels physiques.
    pub taille: Option<(u32, u32)>,
}

impl Default for EtatFenetre {
    fn default() -> Self {
        EtatFenetre {
            agrandie: true,
            taille: None,
        }
    }
}

impl EtatFenetre {
    pub fn charger() -> Self {
        mon_jeu_dragon::chemins::lire_texte(CHEMIN_FENETRE)
            .and_then(|contenu| serde_json::from_str(&contenu).ok())
            .unwrap_or_default()
    }

    pub fn sauvegarder(&self) {
        if let Ok(contenu) = serde_json::to_string_pretty(self) {
            let _ = mon_jeu_dragon::chemins::ecrire_texte(CHEMIN_FENETRE, &contenu);
        }
    }

    /// Retient la taille courante ; la taille d'une fenêtre agrandie ne
    /// remplace pas celle que le joueur avait choisie.
    pub fn noter(&mut self, taille: (u32, u32), agrandie: bool) {
        self.agrandie = agrandie;
        if !agrandie {
            self.taille = Some(taille);
        }
    }

    /// La fenêtre est créée cachée : elle n'est montrée qu'une fois la
    /// première image dessinée.
    pub fn attributs(&self) -> WindowAttributes {
        let attributs = Window::default_attributes()
            .with_title("Lithoria 3D")
            .with_maximized(self.agrandie)
            .with_visible(false);
        match self.taille {
            Some((w, h)) if w > 0 && h > 0 => attributs.with_inner_size(PhysicalSize::new(w, h)),
            _ => attributs,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn agrandir_conserve_la_taille_choisie() {
        let mut etat = EtatFenetre::default();
        etat.noter((3840, 1009), true);
        assert_eq!(etat.taille, None);
        etat.noter((1280, 720), false);
        etat.noter((3840, 1009), true);
        assert!(etat.agrandie);
        assert_eq!(etat.taille, Some((1280, 720)));
    }
}
