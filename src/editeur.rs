//! Lithoria — éditeur de maps : sauvegarde et chargement en JSON.
//!
//! Ce module permet de sérialiser une `Grille` en JSON et de la désérialiser,
//! pour créer, sauvegarder et recharger des maps de jeu.

use crate::{Grille, TypeCase};
use std::fs;

/// Sauvegarde une grille dans un fichier JSON.
pub fn sauvegarder_map(grille: &Grille, chemin: &str) -> Result<(), String> {
    let json = serde_json::to_string_pretty(grille)
        .map_err(|e| format!("Erreur de sérialisation : {}", e))?;
    fs::write(chemin, json).map_err(|e| format!("Erreur d'écriture : {}", e))?;
    Ok(())
}

/// Charge une grille depuis un fichier JSON.
pub fn charger_map(chemin: &str) -> Result<Grille, String> {
    let json = fs::read_to_string(chemin).map_err(|e| format!("Erreur de lecture : {}", e))?;
    let grille: Grille = serde_json::from_str(&json)
        .map_err(|e| format!("Erreur de désérialisation : {}", e))?;
    Ok(grille)
}

/// Crée une map vide de la taille spécifiée (tout en herbe).
pub fn creer_map_vide(largeur: usize, hauteur: usize) -> Grille {
    Grille::nouvelle(largeur, hauteur, TypeCase::Herbe)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Position;

    #[test]
    fn sauvegarde_et_chargement() {
        let mut grille = creer_map_vide(5, 5);
        grille.set_case(&Position::nouveau(2, 2), TypeCase::Mur);
        grille.set_case(&Position::nouveau(0, 0), TypeCase::Eau);

        let chemin = "test_map.json";
        sauvegarder_map(&grille, chemin).unwrap();

        let grille_chargee = charger_map(chemin).unwrap();
        assert_eq!(grille_chargee.largeur, 5);
        assert_eq!(grille_chargee.hauteur, 5);
        assert_eq!(grille_chargee.case(&Position::nouveau(2, 2)), Some(TypeCase::Mur));
        assert_eq!(grille_chargee.case(&Position::nouveau(0, 0)), Some(TypeCase::Eau));

        // Nettoyage
        fs::remove_file(chemin).unwrap();
    }

    #[test]
    fn chargement_fichier_inexistant() {
        let resultat = charger_map("fichier_inexistant.json");
        assert!(resultat.is_err());
    }
}