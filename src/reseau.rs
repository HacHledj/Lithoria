//! Lithoria — protocole réseau du jeu.
//!
//! Le serveur fait autorité : il pilote un `SimState` et applique les commandes
//! (`Commande`) qu'il reçoit avec `SimState::appliquer`. Il renvoie ensuite un
//! instantané de l'état (`EtatSim`) à tous les clients.
//!
//! Les messages circulent en TCP, un objet JSON par ligne.

use crate::combat::Camp;
use crate::personnage::Heros;
use crate::sim::{Commande, SimState};
use crate::{Grille, Mode, Position};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use std::io::{BufRead, Write};

/// Adresse locale par défaut du serveur.
pub const ADRESSE_LOCALE: &str = "127.0.0.1:7878";

// ============================================================
//  PROTOCOLE
// ============================================================

/// Message envoyé par un client au serveur.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum MessageClient {
    /// Entrer sur le serveur.
    Rejoindre { nom: String },
    /// Demander une commande de jeu (le serveur décide si elle est valide).
    Commande(Commande),
    /// Envoyer un message de chat sur un canal (Global ou Map).
    Chat { canal: String, texte: String },
}

/// Message envoyé par le serveur à un client.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum MessageServeur {
    /// Confirmation d'entrée, avec l'identifiant du joueur.
    Bienvenue { id: u32 },
    /// Commande refusée par le serveur (l'état ne change pas).
    Refus { raison: String },
    /// Instantané complet et autoritaire de l'état du jeu.
    Etat(Box<EtatSim>),
    /// Message de chat diffusé à tous les clients.
    Chat {
        canal: String,
        expediteur: String,
        texte: String,
        seq: u64,
    },
}

/// État public d'un combat, tel que le serveur le montre aux clients.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EtatCombatReseau {
    pub camp_actif: Camp,
    pub tour: u32,
    pub pa: u32,
    pub pa_max: u32,
    pub pm: u32,
    pub pm_max: u32,
    pub pos_heros: Position,
    pub pos_monstre: Position,
    pub nom_heros: String,
    pub nom_monstre: String,
    pub pv_heros: i32,
    pub pv_heros_max: i32,
    pub pv_monstre: i32,
    pub pv_monstre_max: i32,
    pub placement_termine: bool,
    pub combat_termine: bool,
    pub message: String,
}

/// Instantané autoritaire du `SimState` du serveur.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EtatSim {
    pub mode: Mode,
    pub carte: Grille,
    /// Chemin de la carte courante (mis à jour sur une sortie).
    pub carte_chemin: String,
    pub pos_joueur: Position,
    /// Position visuelle interpolée du héros (suivi fluide côté client).
    pub hero_visuel: (f32, f32),
    /// Monstre en exploration (case où il se trouve).
    pub monstre_pos: Option<Position>,
    /// Position visuelle interpolée du monstre.
    pub monstre_visuel: (f32, f32),
    pub message_jeu: String,
    pub heros: Heros,
    pub combat: Option<EtatCombatReseau>,
}

impl EtatSim {
    /// Construit l'instantané réseau à partir de l'état de simulation.
    pub fn depuis(sim: &SimState) -> EtatSim {
        let combat = if sim.mode == Mode::Combat {
            let e = &sim.partie.etat;
            let p = &sim.partie;
            Some(EtatCombatReseau {
                camp_actif: e.camp_actif,
                tour: e.num_tour,
                pa: e.pa_restants,
                pa_max: e.pa_max,
                pm: e.pm_restants,
                pm_max: e.pm_max,
                pos_heros: p.pos_heros,
                pos_monstre: p.pos_monstre,
                nom_heros: p.nom_heros.clone(),
                nom_monstre: p.nom_monstre.clone(),
                pv_heros: p.pv_heros,
                pv_heros_max: p.pv_heros_max,
                pv_monstre: p.pv_monstre,
                pv_monstre_max: p.pv_monstre_max,
                placement_termine: p.placement_termine,
                combat_termine: p.combat_termine,
                message: p.message.clone(),
            })
        } else {
            None
        };
        EtatSim {
            mode: sim.mode,
            carte: sim.carte.clone(),
            carte_chemin: sim.carte_chemin.clone(),
            pos_joueur: sim.pos_joueur,
            hero_visuel: sim.hero_visuel,
            monstre_pos: sim.monstre_pos,
            monstre_visuel: sim.monstre_visuel,
            message_jeu: sim.message_jeu.clone(),
            heros: sim.heros.clone(),
            combat,
        }
    }

    /// Reporte l'état autoritaire reçu dans le `SimState` local (rendu du
    /// client connecté). L'état serveur reste la seule source de vérité :
    /// carte, chemin de carte, position, position visuelle interpolée et
    /// monstre (exploration ou combat) sont recopiés tels quels.
    pub fn appliquer_sur(&self, sim: &mut SimState) {
        if sim.carte != self.carte {
            sim.carte = self.carte.clone();
        }
        sim.carte_chemin = self.carte_chemin.clone();
        sim.pos_joueur = self.pos_joueur;
        sim.hero_visuel = self.hero_visuel;
        sim.message_jeu = self.message_jeu.clone();
        sim.heros = self.heros.clone();
        if let Some(combat) = self.combat.as_ref() {
            sim.monstre_pos = Some(combat.pos_monstre);
            sim.monstre_visuel = (combat.pos_monstre.x as f32, combat.pos_monstre.y as f32);
        } else {
            sim.monstre_pos = self.monstre_pos;
            sim.monstre_visuel = self.monstre_visuel;
        }
    }
}

/// Écrit un message JSON suivi d'un saut de ligne.
pub fn ecrire_message<W: Write, T: Serialize>(sortie: &mut W, message: &T) -> std::io::Result<()> {
    let mut ligne = serde_json::to_string(message)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
    ligne.push('\n');
    sortie.write_all(ligne.as_bytes())?;
    sortie.flush()
}

/// Lit un message JSON (une ligne). `Ok(None)` si la connexion est fermée.
pub fn lire_message<R: BufRead, T: DeserializeOwned>(entree: &mut R) -> std::io::Result<Option<T>> {
    loop {
        let mut ligne = String::new();
        let lus = entree.read_line(&mut ligne)?;
        if lus == 0 {
            return Ok(None);
        }
        let ligne = ligne.trim();
        if ligne.is_empty() {
            continue;
        }
        let message = serde_json::from_str(ligne)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
        return Ok(Some(message));
    }
}

// ============================================================
//  TESTS UNITAIRES
// ============================================================
#[cfg(test)]
mod tests {
    use super::*;
    use crate::TypeCase;
    use crate::sim::PersistanceMemoire;

    #[test]
    fn protocole_aller_retour_json() {
        let msg = MessageClient::Commande(Commande::Deplacer(Position::nouveau(2, 3)));
        let texte = serde_json::to_string(&msg).unwrap();
        let relu: MessageClient = serde_json::from_str(&texte).unwrap();
        assert_eq!(msg, relu);
    }

    #[test]
    fn etat_sim_contient_le_heros_et_la_carte() {
        let carte = Grille::nouvelle(6, 6, TypeCase::Herbe);
        let sim = SimState::nouveau(
            Heros::par_defaut(),
            carte.clone(),
            Box::new(PersistanceMemoire::nouvelle()),
        );
        let etat = EtatSim::depuis(&sim);
        assert_eq!(etat.mode, Mode::Exploration);
        assert_eq!(etat.carte, carte);
        assert_eq!(etat.carte_chemin, "");
        assert_eq!(etat.pos_joueur, Position::nouveau(0, 0));
        assert_eq!(etat.hero_visuel, (0.0, 0.0));
        assert!(etat.monstre_pos.is_some());
        assert_eq!(etat.monstre_pos, sim.monstre_pos);
        assert_eq!(etat.heros, sim.heros);
        assert!(etat.combat.is_none());

        // L'instantané traverse le JSON sans perte.
        let texte = serde_json::to_string(&MessageServeur::Etat(Box::new(etat.clone()))).unwrap();
        let relu: MessageServeur = serde_json::from_str(&texte).unwrap();
        assert_eq!(relu, MessageServeur::Etat(Box::new(etat)));
    }

    #[test]
    fn etat_sim_applique_monstre_carte_et_interpolation_au_sim_local() {
        let mut carte = Grille::nouvelle(6, 6, TypeCase::Herbe);
        carte.sorties.push(crate::Sortie {
            x: 5,
            y: 5,
            destination: "data/map_2.json".to_string(),
            spawn_x: 0,
            spawn_y: 0,
        });
        let mut serveur = SimState::nouveau(
            Heros::par_defaut(),
            carte.clone(),
            Box::new(PersistanceMemoire::nouvelle()),
        );
        serveur.monstre_pos = None;
        serveur
            .appliquer(Commande::Deplacer(Position::nouveau(2, 0)))
            .unwrap();
        serveur.tick(0.05);
        assert!(serveur.hero_visuel.0 > 0.0 && serveur.hero_visuel.0 < 2.0);
        serveur.monstre_pos = Some(Position::nouveau(4, 2));
        serveur.monstre_visuel = (4.0, 2.0);
        let etat = EtatSim::depuis(&serveur);
        assert_eq!(etat.hero_visuel, serveur.hero_visuel);
        assert_eq!(etat.monstre_pos, Some(Position::nouveau(4, 2)));

        // Le SimState local du client reçoit la carte, le chemin, la position
        // visuelle interpolée et le monstre sans autorité locale.
        let mut local = SimState::nouveau(
            Heros::par_defaut(),
            Grille::nouvelle(2, 2, TypeCase::Herbe),
            Box::new(PersistanceMemoire::nouvelle()),
        );
        local.mode = Mode::Multijoueur;
        etat.appliquer_sur(&mut local);
        assert_eq!(local.carte, carte);
        assert_eq!(local.pos_joueur, serveur.pos_joueur);
        assert_eq!(local.hero_visuel, serveur.hero_visuel);
        assert_eq!(local.monstre_pos, Some(Position::nouveau(4, 2)));
        assert_eq!(local.monstre_visuel, (4.0, 2.0));
        assert_eq!(local.mode, Mode::Multijoueur);
    }
}
