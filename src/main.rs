//! Lithoria — point d'entrée. Démo du pathfinding A*.

use mon_jeu_dragon::pathfinding::pathfinding_a_star;
use mon_jeu_dragon::{Contexte, Grille, Position, TypeCase};

fn main() {
    println!("=== LITHORIA — démo du pathfinding A* ===\n");

    // Carte 6x6, un mur en diagonale qui force un détour.
    let mut carte = Grille::nouvelle(6, 6, TypeCase::Herbe);
    carte.set_case(&Position::nouveau(2, 0), TypeCase::Mur);
    carte.set_case(&Position::nouveau(2, 1), TypeCase::Mur);
    carte.set_case(&Position::nouveau(2, 2), TypeCase::Mur);
    carte.set_case(&Position::nouveau(2, 3), TypeCase::Mur);
    carte.set_case(&Position::nouveau(2, 4), TypeCase::Mur);
    carte.set_case(&Position::nouveau(5, 5), TypeCase::Menhir);

    // Affichage texte de la carte.
    println!("Carte (H=Herbe, M=Mur, T=Menhir) :");
    for y in 0..6i32 {
        let mut ligne = String::new();
        for x in 0..6i32 {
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

    // On cherche le chemin de (0,0) vers (4,4) en COMBAT.
    let depart = Position::nouveau(0, 0);
    let arrivee = Position::nouveau(4, 4);
    let chemin = pathfinding_a_star(&carte, &depart, &arrivee, &Contexte::Combat);

    match chemin {
        Some(c) => {
            let cout: u32 = c
                .windows(2)
                .map(|w| carte.cout_deplacement(&w[0], &w[1], &Contexte::Combat).unwrap())
                .sum();
            println!("Chemin trouvé ({} cases, coût total = {} PM) :", c.len(), cout);
            for p in &c {
                println!("  -> ({}, {})", p.x, p.y);
            }
        }
        None => println!("Aucun chemin possible."),
    }
}