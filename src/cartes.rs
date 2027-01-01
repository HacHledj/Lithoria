//! Chargement des cartes du dossier `data/`.

use crate::Grille;
use std::fs;

/// Charge une grille depuis un fichier JSON.
pub fn charger_map(chemin: &str) -> Result<Grille, String> {
    let json = fs::read_to_string(chemin).map_err(|e| format!("Erreur de lecture : {}", e))?;
    let grille: Grille =
        serde_json::from_str(&json).map_err(|e| format!("Erreur de désérialisation : {}", e))?;
    Ok(grille)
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Position;

    #[test]
    fn chargement_fichier_inexistant() {
        assert!(charger_map("fichier_inexistant.json").is_err());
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
