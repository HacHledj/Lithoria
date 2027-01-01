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
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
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
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EtatSim {
    pub mode: Mode,
    pub carte: Grille,
    pub pos_joueur: Position,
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
            pos_joueur: sim.pos_joueur,
            message_jeu: sim.message_jeu.clone(),
            heros: sim.heros.clone(),
            combat,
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
        assert_eq!(etat.pos_joueur, Position::nouveau(0, 0));
        assert_eq!(etat.heros, sim.heros);
        assert!(etat.combat.is_none());

        // L'instantané traverse le JSON sans perte.
        let texte = serde_json::to_string(&MessageServeur::Etat(Box::new(etat.clone()))).unwrap();
        let relu: MessageServeur = serde_json::from_str(&texte).unwrap();
        assert_eq!(relu, MessageServeur::Etat(Box::new(etat)));
    }
}
