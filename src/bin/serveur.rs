//! Lithoria — lancement du serveur multijoueur.
//!
//! Usage : serveur.exe [adresse]
//! Adresse par défaut : 127.0.0.1:7878 (réseau local uniquement).

use mon_jeu_dragon::serveur;

fn main() {
    let adresse = std::env::args()
        .nth(1)
        .unwrap_or_else(|| serveur::ADRESSE_DEFAUT.to_string());
    if let Err(e) = serveur::lancer(&adresse) {
        eprintln!("Impossible de démarrer le serveur : {}", e);
        std::process::exit(1);
    }
}
