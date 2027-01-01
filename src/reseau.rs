//! Lithoria — protocole réseau du jeu.
//!
//! Le serveur fait autorité : il pilote un `SimState` et applique les commandes
//! (`Commande`) qu'il reçoit avec `SimState::appliquer`. Il renvoie ensuite un
//! instantané de l'état (`EtatSim`) à tous les clients.
//!
//! Les messages circulent en TCP, un objet JSON par ligne.

use crate::combat::Camp;
use crate::partie::Partie;
use crate::personnage::Heros;
use crate::sim::{Commande, SimState};
use crate::{Grille, Mode, Position};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use std::io::{BufRead, Read, Write};

/// Adresse locale par défaut du serveur.
pub const ADRESSE_LOCALE: &str = "127.0.0.1:7878";

// ============================================================
//  PROTOCOLE
// ============================================================

/// Message envoyé par un client au serveur.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum MessageClient {
    /// S'identifier avec un compte existant.
    Connexion {
        pseudo: String,
        mot_de_passe: String,
    },
    /// Créer un compte et s'identifier avec.
    Inscription {
        pseudo: String,
        mot_de_passe: String,
    },
    /// Entrer dans le monde, une fois identifié.
    Entrer,
    /// Demander une commande de jeu (le serveur décide si elle est valide).
    Commande(Commande),
    /// Envoyer un message de chat sur un canal (Global ou Map).
    Chat { canal: String, texte: String },
}

/// Message envoyé par le serveur à un client.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum MessageServeur {
    /// Le compte est vérifié : le client peut demander à entrer.
    Authentifie,
    /// Confirmation d'entrée, avec l'identifiant du joueur.
    Bienvenue { id: u32 },
    /// Commande refusée par le serveur (l'état ne change pas).
    Refus { raison: String },
    /// Instantané complet et autoritaire de l'état du jeu.
    Etat(Box<EtatSim>),
    /// Autres joueurs visibles sur la carte (envoyé quand la liste change).
    Joueurs(Vec<JoueurVisible>),
    /// Message de chat diffusé à tous les clients.
    Chat {
        canal: String,
        expediteur: String,
        texte: String,
        seq: u64,
    },
}

/// Un autre joueur présent sur la même carte.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct JoueurVisible {
    pub id: u32,
    pub pseudo: String,
    /// Position visuelle interpolée.
    pub visuel: (f32, f32),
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
    /// Budget PA/PM sauvegardé du héros (pour l'affichage pendant le tour du monstre).
    pub pa_joueur: u32,
    pub pa_joueur_max: u32,
    pub pm_joueur: u32,
    pub pm_joueur_max: u32,
    pub pos_heros: Position,
    pub pos_monstre: Position,
    pub pos_heros_depart: Position,
    pub pos_monstre_depart: Position,
    pub cases_placement_heros: Vec<Position>,
    pub cases_placement_monstre: Vec<Position>,
    pub nom_heros: String,
    pub nom_monstre: String,
    pub pv_heros: i32,
    pub pv_heros_max: i32,
    pub pv_monstre: i32,
    pub pv_monstre_max: i32,
    pub placement_termine: bool,
    pub combat_termine: bool,
    pub message: String,
    /// Compteur de messages de combat (pour la synchro du chat côté client).
    pub message_seq: u64,
    /// Vrai quand le monstre a déjà joué son tour (évite la réexécution locale).
    pub monstre_a_joue: bool,
    /// Bonus de portée (+PO) courant du héros.
    pub po_bonus: u32,
    /// Nom du sort actuellement sélectionné côté serveur.
    pub sort_courant: String,
    /// Dernier sort lancé (numéro, case visée), pour orienter le héros.
    pub dernier_sort: Option<(u32, Position)>,
    /// Secondes restantes de la phase de placement.
    pub placement_restant: u32,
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
            let ej = &sim.partie.etat_joueur;
            Some(EtatCombatReseau {
                camp_actif: e.camp_actif,
                tour: e.num_tour,
                pa: e.pa_restants,
                pa_max: e.pa_max,
                pm: e.pm_restants,
                pm_max: e.pm_max,
                pa_joueur: ej.pa_restants,
                pa_joueur_max: ej.pa_max,
                pm_joueur: ej.pm_restants,
                pm_joueur_max: ej.pm_max,
                pos_heros: p.pos_heros,
                pos_monstre: p.pos_monstre,
                pos_heros_depart: p.pos_heros_depart,
                pos_monstre_depart: p.pos_monstre_depart,
                cases_placement_heros: p.cases_placement_heros.clone(),
                cases_placement_monstre: p.cases_placement_monstre.clone(),
                nom_heros: p.nom_heros.clone(),
                nom_monstre: p.nom_monstre.clone(),
                pv_heros: p.pv_heros,
                pv_heros_max: p.pv_heros_max,
                pv_monstre: p.pv_monstre,
                pv_monstre_max: p.pv_monstre_max,
                placement_termine: p.placement_termine,
                combat_termine: p.combat_termine,
                message: p.message.clone(),
                message_seq: p.message_seq,
                monstre_a_joue: p.monstre_a_joue,
                po_bonus: p.po_bonus,
                sort_courant: p.sort.nom.clone(),
                dernier_sort: p.dernier_sort,
                placement_restant: sim.placement_timer.max(0.0).ceil() as u32,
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
        sim.mode = self.mode;
        if sim.carte != self.carte {
            sim.carte = self.carte.clone();
        }
        sim.carte_chemin = self.carte_chemin.clone();
        sim.pos_joueur = self.pos_joueur;
        sim.hero_visuel = self.hero_visuel;
        sim.message_jeu = self.message_jeu.clone();
        sim.heros = self.heros.clone();
        if let Some(combat) = self.combat.as_ref() {
            // Reconstruit la `Partie` à partir du héros synchronisé pour
            // conserver sorts, sort courant et métadonnées, puis projette
            // l'état de combat autoritaire reçu du serveur.
            let mut partie = Partie::avec_heros(&sim.heros);
            partie.etat.camp_actif = combat.camp_actif;
            partie.etat.num_tour = combat.tour;
            partie.etat.pa_restants = combat.pa;
            partie.etat.pa_max = combat.pa_max;
            partie.etat.pm_restants = combat.pm;
            partie.etat.pm_max = combat.pm_max;
            partie.etat_joueur.camp_actif = crate::combat::Camp::Joueur;
            partie.etat_joueur.num_tour = combat.tour;
            partie.etat_joueur.pa_restants = combat.pa_joueur;
            partie.etat_joueur.pa_max = combat.pa_joueur_max;
            partie.etat_joueur.pm_restants = combat.pm_joueur;
            partie.etat_joueur.pm_max = combat.pm_joueur_max;
            partie.pos_heros = combat.pos_heros;
            partie.pos_monstre = combat.pos_monstre;
            partie.pos_heros_depart = combat.pos_heros_depart;
            partie.pos_monstre_depart = combat.pos_monstre_depart;
            partie.cases_placement_heros = combat.cases_placement_heros.clone();
            partie.cases_placement_monstre = combat.cases_placement_monstre.clone();
            partie.nom_heros = combat.nom_heros.clone();
            partie.nom_monstre = combat.nom_monstre.clone();
            partie.pv_heros = combat.pv_heros;
            partie.pv_heros_max = combat.pv_heros_max;
            partie.pv_monstre = combat.pv_monstre;
            partie.pv_monstre_max = combat.pv_monstre_max;
            partie.placement_termine = combat.placement_termine;
            partie.combat_termine = combat.combat_termine;
            partie.message = combat.message.clone();
            partie.message_seq = combat.message_seq;
            partie.monstre_a_joue = combat.monstre_a_joue;
            partie.po_bonus = combat.po_bonus;
            partie.dernier_sort = combat.dernier_sort;
            if let Some(sort) = partie
                .sorts
                .iter()
                .find(|s| s.nom == combat.sort_courant)
                .cloned()
            {
                partie.sort = sort;
                partie.carac_lanceur = sim
                    .heros
                    .stats()
                    .caracteristiques
                    .get(partie.sort.caracteristique);
            }
            sim.partie = partie;
            sim.placement_timer = combat.placement_restant as f32;
            sim.monstre_pos = Some(combat.pos_monstre);
            sim.monstre_visuel = self.monstre_visuel;
            // Évite qu'une animation d'exploration résiduelle ne fasse
            // glisser le héros hors de sa case de placement.
            sim.anim_en_cours = false;
            sim.chemin_anim.clear();
            sim.etape_anim = 0;
            sim.progression_anim = 0.0;
            sim.cible_en_attente = None;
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

/// Longueur maximale d'un message de chat (caractères).
pub const LONGUEUR_MAX_CHAT: usize = 200;
/// Longueurs autorisées d'un pseudo (caractères).
pub const LONGUEUR_MIN_PSEUDO: usize = 3;
pub const LONGUEUR_MAX_NOM: usize = 20;
/// Longueurs autorisées d'un mot de passe (caractères).
pub const LONGUEUR_MIN_MOT_DE_PASSE: usize = 6;
pub const LONGUEUR_MAX_MOT_DE_PASSE: usize = 64;
/// Taille maximale d'une ligne envoyée par un client au serveur.
pub const TAILLE_MAX_MESSAGE_CLIENT: u64 = 4 * 1024;
/// Taille maximale d'une ligne envoyée par le serveur (la carte en fait partie).
const TAILLE_MAX_MESSAGE_SERVEUR: u64 = 16 * 1024 * 1024;

/// Retire les caractères de contrôle et tronque à `max` caractères.
pub fn assainir_texte(texte: &str, max: usize) -> String {
    texte
        .chars()
        .filter(|c| !c.is_control())
        .take(max)
        .collect::<String>()
        .trim()
        .to_string()
}

/// Lit un message JSON (une ligne). `Ok(None)` si la connexion est fermée.
pub fn lire_message<R: BufRead, T: DeserializeOwned>(entree: &mut R) -> std::io::Result<Option<T>> {
    lire_message_borne(entree, TAILLE_MAX_MESSAGE_SERVEUR)
}

/// Comme `lire_message`, avec une taille de ligne limitée à `taille_max`
/// octets (protège le serveur contre un client qui saturerait sa mémoire).
pub fn lire_message_borne<R: BufRead, T: DeserializeOwned>(
    entree: &mut R,
    taille_max: u64,
) -> std::io::Result<Option<T>> {
    loop {
        let mut ligne = String::new();
        let lus = (&mut *entree).take(taille_max).read_line(&mut ligne)?;
        if lus == 0 {
            return Ok(None);
        }
        if lus as u64 == taille_max && !ligne.ends_with('\n') {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "Message trop long.",
            ));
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
    fn message_trop_long_refuse_et_texte_assaini() {
        let mut entree = std::io::Cursor::new(b"\"abcdefghij\"\n".to_vec());
        assert!(lire_message_borne::<_, String>(&mut entree, 8).is_err());
        let mut entree = std::io::Cursor::new(b"\"abc\"\n".to_vec());
        assert_eq!(
            lire_message_borne::<_, String>(&mut entree, 8).unwrap(),
            Some("abc".to_string())
        );
        assert_eq!(assainir_texte(" a\r\nbcdef ", 4), "abc");
    }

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
        local.mode = Mode::Exploration;
        etat.appliquer_sur(&mut local);
        assert_eq!(local.carte, carte);
        assert_eq!(local.pos_joueur, serveur.pos_joueur);
        assert_eq!(local.hero_visuel, serveur.hero_visuel);
        assert_eq!(local.monstre_pos, Some(Position::nouveau(4, 2)));
        assert_eq!(local.monstre_visuel, (4.0, 2.0));
        assert_eq!(local.mode, Mode::Exploration);
    }

    #[test]
    fn etat_sim_depuis_combat_projette_etat_combat() {
        use crate::combat::Camp;
        let heros = Heros::par_defaut();
        let mut sim = SimState::nouveau(
            heros.clone(),
            Grille::nouvelle(6, 6, TypeCase::Herbe),
            Box::new(PersistanceMemoire::nouvelle()),
        );
        sim.mode = Mode::Combat;
        sim.partie.placement_termine = true;
        sim.partie.pos_heros = Position::nouveau(1, 2);
        sim.partie.pos_monstre = Position::nouveau(3, 4);
        sim.partie.pv_heros = 10;
        sim.partie.pv_monstre = 5;
        sim.partie.po_bonus = 2;
        sim.partie.set_message("msg combat".to_string());
        sim.partie.etat.camp_actif = Camp::Joueur;
        sim.partie.etat.num_tour = 3;
        sim.partie.etat.pa_restants = 4;
        sim.partie.etat.pa_max = 6;
        sim.partie.etat.pm_restants = 2;
        sim.partie.etat.pm_max = 3;

        let etat = EtatSim::depuis(&sim);
        assert_eq!(etat.mode, Mode::Combat);
        let c = etat.combat.expect("combat present");
        assert_eq!(c.camp_actif, Camp::Joueur);
        assert_eq!(c.tour, 3);
        assert_eq!(c.pa, 4);
        assert_eq!(c.pa_max, 6);
        assert_eq!(c.pm, 2);
        assert_eq!(c.pm_max, 3);
        assert_eq!(c.pos_heros, Position::nouveau(1, 2));
        assert_eq!(c.pos_monstre, Position::nouveau(3, 4));
        assert_eq!(c.pv_heros, 10);
        assert_eq!(c.pv_monstre, 5);
        assert!(c.placement_termine);
        assert_eq!(c.po_bonus, 2);
        assert_eq!(c.message, "msg combat");
    }

    #[test]
    fn etat_sim_appliquer_sur_projette_combat_en_multijoueur() {
        use crate::combat::Camp;
        let heros = Heros::par_defaut();
        let mut serveur = SimState::nouveau(
            heros.clone(),
            Grille::nouvelle(6, 6, TypeCase::Herbe),
            Box::new(PersistanceMemoire::nouvelle()),
        );
        serveur.mode = Mode::Combat;
        serveur.partie.placement_termine = true;
        serveur.partie.pos_heros = Position::nouveau(2, 3);
        serveur.partie.pos_monstre = Position::nouveau(4, 5);
        serveur.partie.pv_heros = 7;
        serveur.partie.pv_monstre = 9;
        serveur.partie.po_bonus = 1;
        serveur.partie.dernier_sort = Some((2, Position::nouveau(4, 5)));
        serveur.partie.set_message("combat".to_string());
        serveur.partie.etat.camp_actif = Camp::Monstre;
        serveur.partie.etat.num_tour = 2;
        serveur.partie.etat.pa_restants = 1;
        serveur.partie.etat.pa_max = 6;
        serveur.partie.etat.pm_restants = 0;
        serveur.partie.etat.pm_max = 3;

        let etat = EtatSim::depuis(&serveur);

        let mut local = SimState::nouveau(
            heros,
            Grille::nouvelle(2, 2, TypeCase::Herbe),
            Box::new(PersistanceMemoire::nouvelle()),
        );
        local.mode = Mode::Exploration;
        etat.appliquer_sur(&mut local);

        assert_eq!(local.mode, Mode::Combat);
        assert_eq!(local.partie.pos_heros, Position::nouveau(2, 3));
        assert_eq!(local.partie.pos_monstre, Position::nouveau(4, 5));
        assert_eq!(local.partie.pv_heros, 7);
        assert_eq!(local.partie.pv_monstre, 9);
        assert_eq!(local.partie.po_bonus, 1);
        assert_eq!(
            local.partie.dernier_sort,
            Some((2, Position::nouveau(4, 5)))
        );
        assert_eq!(local.partie.message, "combat");
        assert_eq!(local.partie.etat.camp_actif, Camp::Monstre);
        assert_eq!(local.partie.etat.num_tour, 2);
        assert_eq!(local.partie.etat.pa_restants, 1);
        assert_eq!(local.monstre_pos, Some(Position::nouveau(4, 5)));
    }

    #[test]
    fn etat_sim_appliquer_sur_preserve_monstre_visuel_interpole() {
        let heros = Heros::par_defaut();
        let mut serveur = SimState::nouveau(
            heros.clone(),
            Grille::nouvelle(6, 6, TypeCase::Herbe),
            Box::new(PersistanceMemoire::nouvelle()),
        );
        serveur.mode = Mode::Combat;
        serveur.partie.placement_termine = true;
        serveur.partie.pos_heros = Position::nouveau(2, 3);
        serveur.partie.pos_monstre = Position::nouveau(4, 5);
        serveur.monstre_visuel = (4.5, 5.25);
        let etat = EtatSim::depuis(&serveur);
        assert_eq!(etat.monstre_visuel, (4.5, 5.25));

        let mut local = SimState::nouveau(
            heros,
            Grille::nouvelle(2, 2, TypeCase::Herbe),
            Box::new(PersistanceMemoire::nouvelle()),
        );
        local.mode = Mode::Exploration;
        local.monstre_visuel = (0.0, 0.0);
        etat.appliquer_sur(&mut local);
        assert_eq!(local.monstre_visuel, (4.5, 5.25));
        assert_eq!(local.monstre_pos, Some(Position::nouveau(4, 5)));
    }

    #[test]
    fn etat_sim_appliquer_sur_conserve_deplacement_exploration_au_dela_de_3_cases() {
        use crate::TypeCase;
        let mut serveur = SimState::nouveau(
            Heros::par_defaut(),
            Grille::nouvelle(8, 8, TypeCase::Herbe),
            Box::new(PersistanceMemoire::nouvelle()),
        );
        serveur.mode = Mode::Exploration;
        serveur.monstre_pos = None;
        assert!(
            serveur
                .appliquer(Commande::Deplacer(Position::nouveau(6, 0)))
                .is_ok()
        );
        for _ in 0..1000 {
            serveur.tick(0.016);
            if !serveur.anim_en_cours {
                break;
            }
        }
        assert!(!serveur.anim_en_cours);
        assert_eq!(serveur.pos_joueur, Position::nouveau(6, 0));
        let etat = EtatSim::depuis(&serveur);

        let mut local = SimState::nouveau(
            Heros::par_defaut(),
            Grille::nouvelle(2, 2, TypeCase::Herbe),
            Box::new(PersistanceMemoire::nouvelle()),
        );
        local.mode = Mode::Exploration;
        etat.appliquer_sur(&mut local);
        assert_eq!(local.pos_joueur, Position::nouveau(6, 0));
        assert_eq!(local.hero_visuel, (6.0, 0.0));
        for _ in 0..10 {
            local.tick(0.016);
        }
        assert_eq!(local.pos_joueur, Position::nouveau(6, 0));
    }

    #[test]
    fn etat_sim_sans_combat_retour_exploration() {
        let heros = Heros::par_defaut();
        let mut serveur = SimState::nouveau(
            heros.clone(),
            Grille::nouvelle(6, 6, TypeCase::Herbe),
            Box::new(PersistanceMemoire::nouvelle()),
        );
        serveur.mode = Mode::Exploration;
        serveur.monstre_pos = None;
        let etat = EtatSim::depuis(&serveur);
        assert!(etat.combat.is_none());

        let mut local = SimState::nouveau(
            heros,
            Grille::nouvelle(2, 2, TypeCase::Herbe),
            Box::new(PersistanceMemoire::nouvelle()),
        );
        local.mode = Mode::Exploration;
        etat.appliquer_sur(&mut local);
        assert!(local.monstre_pos.is_none());
        assert_eq!(local.mode, Mode::Exploration);
    }
}
