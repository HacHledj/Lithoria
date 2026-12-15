//! Lithoria — point d'entrée.
//! Pour l'instant, on affiche une petite démo du cœur du moteur.
//! (La fenêtre graphique arrivera à l'étape 3.)

use mon_jeu_dragon::{Contexte, Grille, Position, TypeCase};

fn main() {
    println!("=== LITHORIA — démo du cœur du moteur ===\n");

    // On construit une carte 4x4 en herbe, avec un mur et un menhir.
    let mut carte = Grille::nouvelle(4, 4, TypeCase::Herbe);
    carte.set_case(&Position::nouveau(2, 1), TypeCase::Mur);
    carte.set_case(&Position::nouveau(0, 3), TypeCase::Menhir);

    // On affiche la carte sous forme de texte.
    println!("Carte (H=Herbe, M=Mur, E=Eau, T=Menhir) :");
    for y in 0..4i32 {
        let mut ligne = String::new();
        for x in 0..4i32 {
            let symbole = match carte.case(&Position::nouveau(x, y)) {
                Some(TypeCase::Herbe) => 'H',
                Some(TypeCase::Mur) => 'M',
                Some(TypeCase::Eau) => 'E',
                Some(TypeCase::Menhir) => 'T',
                None => '?',
            };
            ligne.push(symbole);
            ligne.push(' ');
        }
        println!("  {}", ligne);
    }
    println!();

    // On démontre les règles de coût du GDD.
    let depart = Position::nouveau(0, 0);
    let cible_ortho = Position::nouveau(1, 0);
    let cible_diag = Position::nouveau(1, 1);

    let cout_ortho_combat = carte.cout_deplacement(&depart, &cible_ortho, &Contexte::Combat);
    let cout_diag_combat = carte.cout_deplacement(&depart, &cible_diag, &Contexte::Combat);
    let cout_diag_rp = carte.cout_deplacement(&depart, &cible_diag, &Contexte::Exploration);

    println!("Règles du GDD vérifiées :");
    println!(
        "  Orthogonal en COMBAT      = {:?} PM (attendu Some(1))",
        cout_ortho_combat
    );
    println!(
        "  Diagonal   en COMBAT      = {:?} PM (attendu Some(2))",
        cout_diag_combat
    );
    println!(
        "  Diagonal   en EXPLORATION = {:?}    (attendu Some(1))",
        cout_diag_rp
    );
}