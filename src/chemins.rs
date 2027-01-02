//! Répertoire de données utilisateur de Lithoria et chemins des fichiers
//! persistants (préférences, options, raccourcis, fenêtre, comptes).
//!
//! Le répertoire dépend du système :
//! - Windows : `%APPDATA%\Lithoria`
//! - Linux : `$XDG_DATA_HOME/lithoria` ou `~/.local/share/lithoria`
//! - macOS : `~/Library/Application Support/Lithoria`
//!
//! La variable d'environnement `LITHORIA_DATA_DIR` force ce répertoire (tests
//! isolés). Un ancien fichier présent dans le répertoire courant est migré
//! automatiquement vers le nouveau répertoire s'il n'y existe pas encore.

use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};

/// Variable d'environnement qui force le répertoire de données.
pub const VARIABLE_REPERTOIRE: &str = "LITHORIA_DATA_DIR";

/// Système cible pour la résolution des variables d'environnement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Systeme {
    Windows,
    MacOs,
    Autre,
}

fn non_vide(valeur: OsString) -> Option<OsString> {
    if valeur.is_empty() {
        None
    } else {
        Some(valeur)
    }
}

/// Calcule le répertoire de données utilisateur à partir de la surcharge et
/// des variables d'environnement fournies.
pub fn choisir_repertoire(
    surcharge: Option<OsString>,
    env: &dyn Fn(&str) -> Option<OsString>,
    systeme: Systeme,
) -> Option<PathBuf> {
    if let Some(dir) = surcharge.and_then(non_vide) {
        return Some(PathBuf::from(dir));
    }
    match systeme {
        Systeme::Windows => env("APPDATA")
            .and_then(non_vide)
            .map(|p| PathBuf::from(p).join("Lithoria")),
        Systeme::MacOs => env("HOME").and_then(non_vide).map(|h| {
            PathBuf::from(h)
                .join("Library")
                .join("Application Support")
                .join("Lithoria")
        }),
        Systeme::Autre => match env("XDG_DATA_HOME")
            .and_then(non_vide)
            .map(PathBuf::from)
            .filter(|p| p.is_absolute() || p.to_string_lossy().starts_with('/'))
        {
            Some(xdg) => Some(xdg.join("lithoria")),
            None => env("HOME").and_then(non_vide).map(|h| {
                PathBuf::from(h)
                    .join(".local")
                    .join("share")
                    .join("lithoria")
            }),
        },
    }
}

/// Système d'exploitation courant.
pub fn systeme_courant() -> Systeme {
    if cfg!(target_os = "windows") {
        Systeme::Windows
    } else if cfg!(target_os = "macos") {
        Systeme::MacOs
    } else {
        Systeme::Autre
    }
}

/// Répertoire de données utilisateur, sans créer de dossier.
pub fn repertoire_donnees_option() -> Option<PathBuf> {
    let surcharge = std::env::var_os(VARIABLE_REPERTOIRE);
    choisir_repertoire(surcharge, &|nom| std::env::var_os(nom), systeme_courant())
}

/// Répertoire de données utilisateur (repli sur le dossier courant si aucune
/// variable d'environnement n'est disponible).
pub fn repertoire_donnees() -> PathBuf {
    repertoire_donnees_option().unwrap_or_else(|| PathBuf::from("."))
}

fn copier_dossier(source: &Path, cible: &Path) -> std::io::Result<()> {
    fs::create_dir_all(cible)?;
    for entree in fs::read_dir(source)? {
        let entree = entree?;
        let destination = cible.join(entree.file_name());
        if entree.file_type()?.is_dir() {
            copier_dossier(&entree.path(), &destination)?;
        } else {
            fs::copy(entree.path(), &destination)?;
        }
    }
    Ok(())
}

/// Migre un ancien fichier (ou dossier) vers le nouveau chemin s'il n'y a rien
/// à la cible. Retourne vrai si la migration a eu lieu.
pub fn migrer(ancien: &Path, nouveau: &Path) -> bool {
    if nouveau.exists() || !ancien.exists() {
        return false;
    }
    if let Some(parent) = nouveau.parent()
        && fs::create_dir_all(parent).is_err()
    {
        return false;
    }
    if fs::rename(ancien, nouveau).is_ok() {
        return true;
    }
    // Repli si le renommage échoue (volumes différents) : copie puis
    // suppression de l'ancien emplacement.
    if ancien.is_dir() {
        if copier_dossier(ancien, nouveau).is_err() {
            return false;
        }
        let _ = fs::remove_dir_all(ancien);
    } else {
        if fs::copy(ancien, nouveau).is_err() {
            return false;
        }
        let _ = fs::remove_file(ancien);
    }
    true
}

/// Chemin d'un élément dans un répertoire donné : crée le dossier et migre
/// l'ancien élément du répertoire courant s'il existe et que la cible manque.
pub fn chemin_dans(dossier: &Path, nom: &str) -> PathBuf {
    let _ = fs::create_dir_all(dossier);
    let nouveau = dossier.join(nom);
    migrer(Path::new(nom), &nouveau);
    nouveau
}

/// Chemin d'un élément du répertoire de données utilisateur (le dossier est
/// créé au besoin et l'ancien élément du répertoire courant est migré).
pub fn chemin(nom: &str) -> PathBuf {
    chemin_dans(&repertoire_donnees(), nom)
}

/// Lit un fichier du répertoire de données utilisateur. En cas d'échec de la
/// migration, relit l'ancien fichier du répertoire courant en repli.
pub fn lire_texte(nom: &str) -> Option<String> {
    let nouveau = chemin(nom);
    match fs::read_to_string(&nouveau) {
        Ok(contenu) => Some(contenu),
        Err(_) => fs::read_to_string(nom).ok(),
    }
}

/// Écrit un fichier dans le répertoire de données utilisateur.
pub fn ecrire_texte(nom: &str, contenu: &str) -> std::io::Result<()> {
    let chemin = chemin(nom);
    if let Some(parent) = chemin.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(chemin, contenu)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn env_factice(paires: &[(&str, &str)]) -> impl Fn(&str) -> Option<OsString> {
        let map: HashMap<String, OsString> = paires
            .iter()
            .map(|(k, v)| (k.to_string(), OsString::from(v)))
            .collect();
        move |nom| map.get(nom).cloned()
    }

    fn dossier_temporaire(nom: &str) -> PathBuf {
        let dossier =
            std::env::temp_dir().join(format!("lithoria_chemins_{}_{}", nom, std::process::id()));
        let _ = fs::remove_dir_all(&dossier);
        dossier
    }

    #[test]
    fn la_variable_de_surcharge_est_prioritaire() {
        let env = env_factice(&[
            ("APPDATA", "C:\\AppData"),
            ("HOME", "/home/test"),
            ("XDG_DATA_HOME", "/tmp/xdg"),
        ]);
        let surcharge = OsString::from("/tmp/lithoria_test");
        for systeme in [Systeme::Windows, Systeme::MacOs, Systeme::Autre] {
            assert_eq!(
                choisir_repertoire(Some(surcharge.clone()), &env, systeme),
                Some(PathBuf::from("/tmp/lithoria_test"))
            );
        }
        // Une surcharge vide est ignorée.
        assert_eq!(
            choisir_repertoire(
                Some(OsString::new()),
                &env_factice(&[("APPDATA", "C:\\AppData")]),
                Systeme::Windows
            ),
            Some(PathBuf::from("C:\\AppData").join("Lithoria"))
        );
    }

    #[test]
    fn resolution_windows_appdata() {
        let env = env_factice(&[("APPDATA", "C:\\Users\\Alice\\AppData\\Roaming")]);
        assert_eq!(
            choisir_repertoire(None, &env, Systeme::Windows),
            Some(PathBuf::from("C:\\Users\\Alice\\AppData\\Roaming").join("Lithoria"))
        );
        let vide = env_factice(&[]);
        assert_eq!(choisir_repertoire(None, &vide, Systeme::Windows), None);
    }

    #[test]
    fn resolution_linux_xdg_et_repli() {
        let xdg = env_factice(&[("XDG_DATA_HOME", "/srv/xdg"), ("HOME", "/home/alice")]);
        assert_eq!(
            choisir_repertoire(None, &xdg, Systeme::Autre),
            Some(PathBuf::from("/srv/xdg").join("lithoria"))
        );
        let sans_xdg = env_factice(&[("HOME", "/home/alice")]);
        assert_eq!(
            choisir_repertoire(None, &sans_xdg, Systeme::Autre),
            Some(
                PathBuf::from("/home/alice")
                    .join(".local")
                    .join("share")
                    .join("lithoria")
            )
        );
        let rien = env_factice(&[]);
        assert_eq!(choisir_repertoire(None, &rien, Systeme::Autre), None);
    }

    #[test]
    fn resolution_macos_application_support() {
        let env = env_factice(&[("HOME", "/Users/alice")]);
        assert_eq!(
            choisir_repertoire(None, &env, Systeme::MacOs),
            Some(
                PathBuf::from("/Users/alice")
                    .join("Library")
                    .join("Application Support")
                    .join("Lithoria")
            )
        );
    }

    #[test]
    fn migration_d_un_ancien_fichier_et_lecture_sans_cwd() {
        let racine = dossier_temporaire("migration");
        let ancien_dossier = racine.join("ancien");
        let nouveau_dossier = racine.join("donnees");
        fs::create_dir_all(&ancien_dossier).unwrap();
        let ancien = ancien_dossier.join("preferences.json");
        fs::write(&ancien, "{\"contenu\":1}").unwrap();
        let nouveau = nouveau_dossier.join("preferences.json");

        assert!(migrer(&ancien, &nouveau));
        assert!(!ancien.exists());
        assert_eq!(fs::read_to_string(&nouveau).unwrap(), "{\"contenu\":1}");

        // Un second appel ne remplace pas la cible déjà présente.
        fs::write(&ancien, "{\"contenu\":2}").unwrap();
        assert!(!migrer(&ancien, &nouveau));
        assert_eq!(fs::read_to_string(&nouveau).unwrap(), "{\"contenu\":1}");
        let _ = fs::remove_dir_all(&racine);
    }

    #[test]
    fn migration_d_un_dossier_et_creation_automatique() {
        let racine = dossier_temporaire("dossier");
        let ancien = racine.join("ancien").join("comptes");
        fs::create_dir_all(&ancien).unwrap();
        fs::write(ancien.join("compte_alice.json"), "{}").unwrap();
        let nouveau = racine.join("donnees").join("sous").join("comptes");

        assert!(migrer(&ancien, &nouveau));
        assert!(nouveau.join("compte_alice.json").exists());
        assert!(!ancien.exists());
        let _ = fs::remove_dir_all(&racine);
    }

    #[test]
    fn chemin_dans_cree_le_dossier_et_ne_touche_pas_au_fichier_existant() {
        let racine = dossier_temporaire("chemin_dans");
        let dossier = racine.join("nouveau_dossier");
        let chemin = chemin_dans(&dossier, "fichier_absent_lithoria.json");
        assert!(dossier.is_dir());
        assert_eq!(chemin, dossier.join("fichier_absent_lithoria.json"));
        assert!(!chemin.exists());
        let _ = fs::remove_dir_all(&racine);
    }
}
