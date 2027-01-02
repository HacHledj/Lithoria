//! Lithoria — comptes des joueurs (côté serveur).
//!
//! Un fichier JSON par compte : pseudo, mot de passe haché (Argon2) et héros.

use crate::chemins;
use crate::personnage::{CHEMIN_SAUVEGARDE, Heros};
use crate::reseau::{
    LONGUEUR_MAX_MOT_DE_PASSE, LONGUEUR_MAX_NOM, LONGUEUR_MIN_MOT_DE_PASSE, LONGUEUR_MIN_PSEUDO,
};
use crate::sim::PersistanceHeros;
use argon2::Argon2;
use argon2::password_hash::rand_core::OsRng;
use argon2::password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Condvar, Mutex};

/// Dossier des comptes (séparé dans la version développeur).
pub const DOSSIER_COMPTES: &str = if cfg!(feature = "dev") {
    "comptes_dev"
} else {
    "comptes"
};

/// Sauvegardes antérieures aux comptes : la plus avancée est reprise par le
/// premier compte créé.
const ANCIENNES_SAUVEGARDES: [&str; 2] = [
    if cfg!(feature = "dev") {
        "sauvegarde_serveur_dev.json"
    } else {
        "sauvegarde_serveur.json"
    },
    CHEMIN_SAUVEGARDE,
];

const IDENTIFIANTS_REFUSES: &str = "Pseudo ou mot de passe incorrect.";

#[derive(Serialize, Deserialize)]
struct Compte {
    pseudo: String,
    mot_de_passe: String,
    heros: Heros,
}

pub struct Comptes {
    dossier: PathBuf,
    anciennes_sauvegardes: Vec<PathBuf>,
    /// Empêche deux inscriptions simultanées du même pseudo.
    inscription: Mutex<()>,
    hachages: Limiteur,
}

/// Chaque hachage réserve environ 19 Mo : leur nombre simultané est borné.
const HACHAGES_SIMULTANES: usize = 4;

struct Limiteur {
    libres: Mutex<usize>,
    liberation: Condvar,
}

impl Limiteur {
    fn executer<T>(&self, travail: impl FnOnce() -> T) -> T {
        let mut libres = self.libres.lock().unwrap_or_else(|e| e.into_inner());
        while *libres == 0 {
            libres = self
                .liberation
                .wait(libres)
                .unwrap_or_else(|e| e.into_inner());
        }
        *libres -= 1;
        drop(libres);
        let resultat = travail();
        *self.libres.lock().unwrap_or_else(|e| e.into_inner()) += 1;
        self.liberation.notify_one();
        resultat
    }
}

impl Comptes {
    pub fn nouveau(dossier: impl Into<PathBuf>, anciennes_sauvegardes: Vec<PathBuf>) -> Comptes {
        Comptes {
            dossier: dossier.into(),
            anciennes_sauvegardes,
            inscription: Mutex::new(()),
            hachages: Limiteur {
                libres: Mutex::new(HACHAGES_SIMULTANES),
                liberation: Condvar::new(),
            },
        }
    }

    pub fn par_defaut() -> Comptes {
        // Dossier dans le répertoire de données utilisateur ; un ancien
        // dossier `comptes/` du répertoire courant est migré.
        Comptes::nouveau(
            chemins::chemin(DOSSIER_COMPTES),
            ANCIENNES_SAUVEGARDES
                .iter()
                .map(|nom| chemins::chemin(nom))
                .collect(),
        )
    }

    /// Crée un compte et son héros.
    pub fn inscrire(&self, pseudo: &str, mot_de_passe: &str) -> Result<(), String> {
        let chemin = self.chemin(pseudo)?;
        let longueur = mot_de_passe.chars().count();
        if !(LONGUEUR_MIN_MOT_DE_PASSE..=LONGUEUR_MAX_MOT_DE_PASSE).contains(&longueur) {
            return Err(format!(
                "Le mot de passe doit faire de {} à {} caractères.",
                LONGUEUR_MIN_MOT_DE_PASSE, LONGUEUR_MAX_MOT_DE_PASSE
            ));
        }
        let pris = "Ce pseudo est déjà pris.";
        if chemin.exists() {
            return Err(pris.to_string());
        }
        let sel = SaltString::generate(&mut OsRng);
        let hache = self
            .hachages
            .executer(|| {
                Argon2::default()
                    .hash_password(mot_de_passe.as_bytes(), &sel)
                    .map(|hache| hache.to_string())
            })
            .map_err(|e| format!("Compte impossible à créer : {}", e))?;

        let _verrou = self.inscription.lock().unwrap_or_else(|e| e.into_inner());
        if chemin.exists() {
            return Err(pris.to_string());
        }
        fs::create_dir_all(&self.dossier)
            .map_err(|e| format!("Compte impossible à créer : {}", e))?;
        let mut heros = self.heros_initial();
        heros.nom = pseudo.to_string();
        ecrire(
            &chemin,
            &Compte {
                pseudo: pseudo.to_string(),
                mot_de_passe: hache,
                heros,
            },
        )
    }

    /// Vérifie le mot de passe d'un compte existant.
    pub fn verifier(&self, pseudo: &str, mot_de_passe: &str) -> Result<(), String> {
        let chemin = self
            .chemin(pseudo)
            .map_err(|_| IDENTIFIANTS_REFUSES.to_string())?;
        if !chemin.exists() || mot_de_passe.chars().count() > LONGUEUR_MAX_MOT_DE_PASSE {
            return Err(IDENTIFIANTS_REFUSES.to_string());
        }
        let compte = lire(&chemin)?;
        let hache = PasswordHash::new(&compte.mot_de_passe)
            .map_err(|_| "Compte illisible sur le serveur.".to_string())?;
        self.hachages
            .executer(|| Argon2::default().verify_password(mot_de_passe.as_bytes(), &hache))
            .map_err(|_| IDENTIFIANTS_REFUSES.to_string())
    }

    /// Charge le héros d'un compte et l'adaptateur qui le sauvegarde.
    pub fn charger(&self, pseudo: &str) -> Result<(Heros, PersistanceCompte), String> {
        let chemin = self.chemin(pseudo)?;
        let compte = lire(&chemin)?;
        let mut heros = compte.heros;
        heros.migrer();
        // Le héros porte toujours le pseudo du compte : la migration des vieux
        // noms ne doit pas le changer.
        heros.nom = compte.pseudo.clone();
        Ok((
            heros,
            PersistanceCompte {
                chemin,
                pseudo: compte.pseudo,
                mot_de_passe: compte.mot_de_passe,
            },
        ))
    }

    fn chemin(&self, pseudo: &str) -> Result<PathBuf, String> {
        let longueur = pseudo.chars().count();
        if !(LONGUEUR_MIN_PSEUDO..=LONGUEUR_MAX_NOM).contains(&longueur)
            || !pseudo
                .chars()
                .all(|c| c.is_alphanumeric() || c == '-' || c == '_')
        {
            return Err(format!(
                "Le pseudo doit faire de {} à {} lettres, chiffres, « - » ou « _ ».",
                LONGUEUR_MIN_PSEUDO, LONGUEUR_MAX_NOM
            ));
        }
        // Le préfixe évite les noms réservés de Windows (CON, NUL...).
        Ok(self
            .dossier
            .join(format!("compte_{}.json", pseudo.to_lowercase())))
    }

    /// Héros d'un nouveau compte : le premier compte reprend la progression
    /// des anciennes sauvegardes, qui ne sont pas modifiées.
    fn heros_initial(&self) -> Heros {
        let premier = fs::read_dir(&self.dossier)
            .map(|mut fichiers| {
                !fichiers.any(|f| {
                    f.is_ok_and(|f| f.file_name().to_string_lossy().starts_with("compte_"))
                })
            })
            .unwrap_or(false);
        let ancien = self
            .anciennes_sauvegardes
            .iter()
            .filter(|_| premier)
            .filter(|chemin| chemin.exists())
            .filter_map(|chemin| {
                Heros::charger(&chemin.to_string_lossy())
                    .inspect_err(|e| eprintln!("{} ignorée : {}", chemin.display(), e))
                    .ok()
            })
            .max_by_key(|h| {
                (
                    h.niveau,
                    h.experience,
                    h.inventaire.len() + h.equipement.liste().len(),
                )
            });
        ancien.unwrap_or_else(Heros::nouveau_joueur)
    }
}

fn lire(chemin: &Path) -> Result<Compte, String> {
    fs::read_to_string(chemin)
        .map_err(|e| e.to_string())
        .and_then(|json| serde_json::from_str(&json).map_err(|e| e.to_string()))
        .map_err(|e| {
            eprintln!("{} illisible : {}", chemin.display(), e);
            "Compte illisible sur le serveur.".to_string()
        })
}

/// Écrit d'abord un fichier temporaire : une coupure ne laisse pas un compte
/// à moitié écrit.
fn ecrire(chemin: &Path, compte: &Compte) -> Result<(), String> {
    let json = serde_json::to_string_pretty(compte)
        .map_err(|e| format!("Erreur de sérialisation : {}", e))?;
    let temporaire = chemin.with_extension("tmp");
    fs::write(&temporaire, json)
        .and_then(|_| fs::rename(&temporaire, chemin))
        .map_err(|e| format!("Erreur d'écriture : {}", e))
}

/// Sauvegarde du héros dans le fichier de son compte.
pub struct PersistanceCompte {
    chemin: PathBuf,
    pseudo: String,
    mot_de_passe: String,
}

impl PersistanceHeros for PersistanceCompte {
    fn sauvegarder(&self, heros: &Heros) -> Result<(), String> {
        ecrire(
            &self.chemin,
            &Compte {
                pseudo: self.pseudo.clone(),
                mot_de_passe: self.mot_de_passe.clone(),
                heros: heros.clone(),
            },
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dossier_temporaire(nom: &str) -> PathBuf {
        let dossier = std::env::temp_dir().join(format!("lithoria_{}_{}", nom, std::process::id()));
        let _ = fs::remove_dir_all(&dossier);
        dossier
    }

    #[test]
    fn sauvegarde_et_rechargement_carte_et_position() {
        let dossier = dossier_temporaire("carte_pos");
        let comptes = Comptes::nouveau(&dossier, Vec::new());
        comptes.inscrire("Alice", "secret1").unwrap();
        let (mut heros, persistance) = comptes.charger("Alice").unwrap();
        heros.carte_chemin = "data/map_2.json".to_string();
        heros.pos_joueur = crate::Position::nouveau(2, 3);
        persistance.sauvegarder(&heros).unwrap();
        let (relu, _) = comptes.charger("Alice").unwrap();
        assert_eq!(relu.carte_chemin, "data/map_2.json");
        assert_eq!(relu.pos_joueur, crate::Position::nouveau(2, 3));
        let _ = fs::remove_dir_all(&dossier);
    }

    #[test]
    fn inscription_connexion_et_sauvegarde() {
        let dossier = dossier_temporaire("comptes");
        let comptes = Comptes::nouveau(&dossier, Vec::new());
        assert!(comptes.inscrire("ab", "secret1").is_err());
        assert!(comptes.inscrire("../intrus", "secret1").is_err());
        assert!(comptes.inscrire("Alice", "court").is_err());
        comptes.inscrire("Alice", "secret1").unwrap();
        assert!(comptes.inscrire("alice", "autre123").is_err());
        assert!(comptes.verifier("ALICE", "secret1").is_ok());
        assert!(comptes.verifier("Alice", "secret2").is_err());
        assert!(comptes.verifier("Bob", "secret1").is_err());

        let (mut heros, persistance) = comptes.charger("alice").unwrap();
        assert_eq!(heros.nom, "Alice");
        heros.gagner_experience(40);
        persistance.sauvegarder(&heros).unwrap();
        assert_eq!(comptes.charger("Alice").unwrap().0, heros);
        assert!(comptes.verifier("Alice", "secret1").is_ok());

        let fichier = fs::read_to_string(dossier.join("compte_alice.json")).unwrap();
        assert!(!fichier.contains("secret1"));
        let _ = fs::remove_dir_all(&dossier);
    }

    #[test]
    fn un_ancien_nom_reste_le_pseudo_du_compte() {
        let dossier = dossier_temporaire("ancien_nom");
        let comptes = Comptes::nouveau(&dossier, Vec::new());
        comptes.inscrire("Héro", "secret1").unwrap();
        assert_eq!(comptes.charger("Héro").unwrap().0.nom, "Héro");
        let _ = fs::remove_dir_all(&dossier);
    }

    #[test]
    fn le_premier_compte_reprend_l_ancienne_sauvegarde_la_plus_avancee() {
        let dossier = dossier_temporaire("migration");
        fs::create_dir_all(&dossier).unwrap();
        let faible = dossier.join("serveur.json");
        let avancee = dossier.join("solo.json");
        let mut heros = Heros::par_defaut();
        heros.sauvegarder(&faible.to_string_lossy()).unwrap();
        heros.gagner_experience(160);
        heros.sauvegarder(&avancee.to_string_lossy()).unwrap();

        let comptes = Comptes::nouveau(dossier.join("comptes"), vec![faible, avancee]);
        comptes.inscrire("Premier", "secret1").unwrap();
        comptes.inscrire("Second", "secret1").unwrap();
        assert_eq!(comptes.charger("Premier").unwrap().0.niveau, heros.niveau);
        assert_eq!(comptes.charger("Second").unwrap().0.niveau, 1);
        let _ = fs::remove_dir_all(&dossier);
    }
}
