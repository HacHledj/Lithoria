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
    let grille: Grille =
        serde_json::from_str(&json).map_err(|e| format!("Erreur de désérialisation : {}", e))?;
    Ok(grille)
}

/// Crée une map vide de la taille spécifiée (tout en herbe).
pub fn creer_map_vide(largeur: usize, hauteur: usize) -> Grille {
    Grille::nouvelle(largeur, hauteur, TypeCase::Herbe)
}

/// Liste les fichiers de cartes disponibles dans le dossier `data/`.
pub fn lister_cartes() -> Vec<String> {
    let mut cartes = Vec::new();
    if let Ok(entries) = fs::read_dir("data") {
        for entry in entries.flatten() {
            let chemin = entry.path();
            if chemin.extension().and_then(|e| e.to_str()) == Some("json")
                && chemin.file_name().and_then(|n| n.to_str()).is_some()
                && charger_map(&chemin.to_string_lossy()).is_ok()
            {
                cartes.push(chemin.to_string_lossy().to_string());
            }
        }
    }
    cartes.sort();
    cartes
}

/// Charge toutes les cartes disponibles (pour la boucle exploration → combat).
pub fn charger_toutes_les_cartes() -> Vec<Grille> {
    lister_cartes()
        .into_iter()
        .filter_map(|c| charger_map(&c).ok())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Position, Sortie};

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
        assert_eq!(
            grille_chargee.case(&Position::nouveau(2, 2)),
            Some(TypeCase::Mur)
        );
        assert_eq!(
            grille_chargee.case(&Position::nouveau(0, 0)),
            Some(TypeCase::Eau)
        );

        // Nettoyage
        fs::remove_file(chemin).unwrap();
    }

    #[test]
    fn chargement_fichier_inexistant() {
        let resultat = charger_map("fichier_inexistant.json");
        assert!(resultat.is_err());
    }

    #[test]
    fn sortie_serialisation_roundtrip() {
        let mut grille = creer_map_vide(4, 4);
        grille.sorties.push(Sortie {
            x: 3,
            y: 3,
            destination: "data/map_2.json".to_string(),
            spawn_x: 0,
            spawn_y: 0,
        });
        let chemin = "test_sortie.json";
        sauvegarder_map(&grille, chemin).unwrap();
        let chargee = charger_map(chemin).unwrap();
        assert_eq!(chargee.sorties.len(), 1);
        let s = chargee.sortie_a(&Position::nouveau(3, 3)).unwrap();
        assert_eq!(s.destination, "data/map_2.json");
        assert_eq!(s.spawn_x, 0);
        assert_eq!(s.spawn_y, 0);
        fs::remove_file(chemin).unwrap();
    }

    #[test]
    fn sortie_absente_par_defaut() {
        let json = r#"{"largeur":2,"hauteur":2,"cases":["Herbe","Herbe","Herbe","Herbe"]}"#;
        let g: Grille = serde_json::from_str(json).unwrap();
        assert!(g.sorties.is_empty());
    }

    #[test]
    fn sortie_map_depart_pointe_vers_map_2() {
        let g = charger_map("data/map_depart.json").unwrap();
        let s = g.sortie_a(&Position::nouveau(27, 9)).unwrap();
        assert_eq!(s.destination, "data/map_2.json");
        // La destination se charge et possède sa propre sortie de retour.
        let dest = charger_map(&s.destination).unwrap();
        assert_eq!(dest.largeur, 8);
        assert!(dest.sortie_a(&Position::nouveau(7, 7)).is_some());
    }

    #[test]
    fn transition_sortie_depart_vers_map_2() {
        let g = charger_map("data/map_depart.json").unwrap();
        let (dest, spawn) = g.transition_sortie(&Position::nouveau(27, 9)).unwrap();
        assert_eq!(dest, "data/map_2.json");
        assert_eq!(spawn, Position::nouveau(0, 0));
        // Une case sans sortie ne déclenche rien.
        assert!(g.transition_sortie(&Position::nouveau(0, 0)).is_none());
    }

    #[test]
    fn transition_sortie_map_2_vers_depart() {
        let g = charger_map("data/map_2.json").unwrap();
        let (dest, spawn) = g.transition_sortie(&Position::nouveau(7, 7)).unwrap();
        assert_eq!(dest, "data/map_depart.json");
        assert_eq!(spawn, Position::nouveau(1, 0));
        assert!(g.transition_sortie(&Position::nouveau(0, 0)).is_none());
    }

    #[test]
    fn spawn_monstre_evite_sortie_map_2() {
        let g = charger_map("data/map_2.json").unwrap();
        let pos = g.position_spawn_monstre();
        assert!(g.sortie_a(&pos).is_none());
    }
}
