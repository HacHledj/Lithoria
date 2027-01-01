//! Lithoria — multijoueur : protocole réseau et règles du salon.
//!
//! Le serveur fait autorité : les clients envoient seulement des actions
//! (`Action`), le serveur les valide avec les règles du jeu (déplacement,
//! portée, dégâts, tour) puis diffuse l'état complet (`EtatPartie`).
//!
//! Les messages circulent en TCP, un objet JSON par ligne.

use crate::donnees::{charger_sorts, classe_par_defaut};
use crate::pathfinding::pathfinding_a_star;
use crate::personnage::Caracteristiques;
use crate::sim::Commande;
use crate::sort::{Sort, calculer_degats, cases_dans_zone};
use crate::{Contexte, Grille, Position, TypeCase};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use std::io::{BufRead, Write};

/// Nombre de joueurs pour lancer un combat.
pub const JOUEURS_REQUIS: usize = 2;

// ============================================================
//  PROTOCOLE
// ============================================================

/// Ce qu'un joueur demande au serveur.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Action {
    /// Se déplacer vers la case (x, y).
    Deplacer { x: i32, y: i32 },
    /// Lancer le sort du joueur sur la case (x, y).
    Sort { x: i32, y: i32 },
    /// Terminer son tour.
    FinDeTour,
    /// Demander une revanche après la fin du combat.
    Revanche,
}

impl Action {
    /// Convertit l'action réseau en commande partagée du cœur (`Commande`).
    /// La revanche n'est pas une commande de simulation : elle renvoie `None`.
    pub fn vers_commande(&self) -> Option<Commande> {
        match self {
            Action::Deplacer { x, y } => Some(Commande::Deplacer(Position::nouveau(*x, *y))),
            Action::Sort { x, y } => Some(Commande::LancerSort(Position::nouveau(*x, *y))),
            Action::FinDeTour => Some(Commande::FinDeTour),
            Action::Revanche => None,
        }
    }
}

/// Message envoyé par un client au serveur.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum MessageClient {
    /// Entrer dans le salon.
    Rejoindre { nom: String },
    /// Demander une action en combat.
    Action(Action),
    /// Envoyer un message de chat sur un canal (Global ou Map).
    Chat { canal: String, texte: String },
}

/// Message envoyé par le serveur à un client.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum MessageServeur {
    /// Confirmation d'entrée dans le salon, avec l'identifiant du joueur.
    Bienvenue { id: u32 },
    /// Action refusée par le serveur (l'état ne change pas).
    Refus { raison: String },
    /// État complet et autoritaire du combat.
    Etat(EtatPartie),
    /// Message de chat diffusé à tous les clients.
    Chat {
        canal: String,
        expediteur: String,
        texte: String,
        seq: u64,
    },
}

/// Un combattant tel que le serveur le montre à tous.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Combattant {
    pub id: u32,
    pub nom: String,
    pub x: i32,
    pub y: i32,
    pub pv: i32,
    pub pv_max: i32,
    pub pa: u32,
    pub pm: u32,
}

/// État public d'un combat, identique pour tous les clients.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EtatPartie {
    pub tour: u32,
    pub id_actif: Option<u32>,
    pub combattants: Vec<Combattant>,
    pub termine: bool,
    pub gagnant: Option<u32>,
    pub message: String,
    /// Vrai tant qu'il manque un adversaire.
    pub en_attente: bool,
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
//  SALON (RÈGLES AUTORITAIRES)
// ============================================================

/// Règles communes aux joueurs, issues des données de la classe.
struct Regles {
    pa_max: u32,
    pm_max: u32,
    pv_max: i32,
    caracteristiques: Caracteristiques,
    niveau: u32,
    po: u32,
    sort: Sort,
}

impl Regles {
    fn depuis_donnees() -> Regles {
        let classe = classe_par_defaut();
        let sorts = charger_sorts();
        let sort = classe
            .sorts
            .iter()
            .find_map(|nom| sorts.iter().find(|s| &s.nom == nom).cloned())
            .unwrap_or_else(|| sorts.into_iter().next().unwrap_or_else(Sort::boule_de_feu));
        Regles {
            pa_max: classe.pa,
            pm_max: classe.pm,
            pv_max: classe.pv_max,
            caracteristiques: Caracteristiques {
                force: classe.force,
                agilite: classe.agilite,
                intelligence: classe.intelligence,
                chance: classe.chance,
                vitalite: classe.vitalite,
                sagesse: classe.sagesse,
            },
            niveau: classe.niveau,
            po: classe.po,
            sort,
        }
    }
}

/// Un salon de combat : deux joueurs au maximum, un seul actif à la fois.
pub struct Salon {
    carte: Grille,
    regles: Regles,
    pub combattants: Vec<Combattant>,
    /// Index du combattant dont c'est le tour.
    pub actif: usize,
    pub tour: u32,
    pub termine: bool,
    pub gagnant: Option<u32>,
    pub message: String,
    prochain_id: u32,
    /// Joueurs qui ont déjà accepté une revanche.
    revanche: Vec<u32>,
    /// Vrai si un joueur a quitté la partie (revanche impossible).
    abandon: bool,
    /// Index du joueur qui ouvre la partie (change à chaque revanche).
    premier: usize,
}

impl Salon {
    /// Salon avec la carte de départ (repli : petite carte d'herbe).
    pub fn nouvelle() -> Salon {
        let carte = crate::editeur::charger_map("data/map_depart.json")
            .unwrap_or_else(|_| Grille::nouvelle(8, 8, TypeCase::Herbe));
        Salon::avec_carte(carte)
    }

    /// Salon avec une carte donnée (utile pour les tests).
    pub fn avec_carte(carte: Grille) -> Salon {
        Salon {
            carte,
            regles: Regles::depuis_donnees(),
            combattants: Vec::new(),
            actif: 0,
            tour: 0,
            termine: false,
            gagnant: None,
            message: "En attente d'un adversaire...".to_string(),
            prochain_id: 1,
            revanche: Vec::new(),
            abandon: false,
            premier: 0,
        }
    }

    /// Vrai tant que le combat n'a pas commencé (moins de 2 joueurs).
    pub fn en_attente(&self) -> bool {
        self.combattants.len() < JOUEURS_REQUIS
    }

    /// Ajoute un joueur au salon et renvoie son identifiant.
    pub fn ajouter_joueur(&mut self, nom: String) -> Result<u32, String> {
        if self.combattants.len() >= JOUEURS_REQUIS {
            return Err("Salon complet (2 joueurs maximum).".to_string());
        }
        if self.termine {
            return Err("Le combat est terminé.".to_string());
        }
        let id = self.prochain_id;
        self.prochain_id += 1;
        // Deux joueurs peuvent demander le même nom : le serveur le rend unique.
        let nom = self.nom_unique(&nom, id);
        let index = self.combattants.len();
        let x = if index == 0 {
            0
        } else {
            4.min(self.carte.largeur as i32 - 1)
        };
        self.combattants.push(Combattant {
            id,
            nom,
            x,
            y: 0,
            pv: self.regles.pv_max,
            pv_max: self.regles.pv_max,
            pa: self.regles.pa_max,
            pm: self.regles.pm_max,
        });
        if self.combattants.len() == JOUEURS_REQUIS {
            self.premier = 0;
            self.actif = 0;
            self.tour = 1;
            self.message = format!("Combat ! Au tour de {}.", self.combattants[0].nom);
        } else {
            self.message = format!("{} attend un adversaire...", self.combattants[0].nom);
        }
        Ok(id)
    }

    /// Nom unique dans le salon : « Joueur », puis « Joueur 2 », etc.
    /// Un nom vide devient « Joueur <id> ».
    fn nom_unique(&self, nom: &str, id: u32) -> String {
        let base = match nom.trim() {
            "" => format!("Joueur {}", id),
            base => base.to_string(),
        };
        let pris = |candidat: &str| self.combattants.iter().any(|c| c.nom == candidat);
        if !pris(&base) {
            return base;
        }
        let mut numero = 2;
        loop {
            let candidat = format!("{} {}", base, numero);
            if !pris(&candidat) {
                return candidat;
            }
            numero += 1;
        }
    }

    /// Valide et applique une action. Refuse sans rien changer si interdit.
    pub fn appliquer(&mut self, id: u32, action: Action) -> Result<(), String> {
        if self.en_attente() {
            return Err("En attente d'un adversaire.".to_string());
        }
        let index = self
            .combattants
            .iter()
            .position(|c| c.id == id)
            .ok_or_else(|| "Joueur inconnu.".to_string())?;
        if self.termine {
            return match action {
                Action::Revanche => self.demander_revanche(id),
                _ => Err("Le combat est terminé.".to_string()),
            };
        }
        if action == Action::Revanche {
            return Err("Le combat n'est pas terminé.".to_string());
        }
        if index != self.actif {
            return Err("Ce n'est pas ton tour.".to_string());
        }
        let commande = action
            .vers_commande()
            .ok_or_else(|| "Action inconnue.".to_string())?;
        self.appliquer_commande_joueur(index, commande)
    }

    /// Valide et applique une commande partagée (`Commande`) pour un joueur.
    /// Refuse sans rien changer si l'action est interdite.
    pub fn appliquer_commande(&mut self, id: u32, commande: Commande) -> Result<(), String> {
        if self.en_attente() {
            return Err("En attente d'un adversaire.".to_string());
        }
        let index = self.position_joueur(id)?;
        if self.termine {
            return Err("Le combat est terminé.".to_string());
        }
        self.appliquer_commande_joueur(index, commande)
    }

    fn position_joueur(&self, id: u32) -> Result<usize, String> {
        self.combattants
            .iter()
            .position(|c| c.id == id)
            .ok_or_else(|| "Joueur inconnu.".to_string())
    }

    fn appliquer_commande_joueur(
        &mut self,
        index: usize,
        commande: Commande,
    ) -> Result<(), String> {
        if index != self.actif {
            return Err("Ce n'est pas ton tour.".to_string());
        }
        match commande {
            Commande::Deplacer(cible) => self.deplacer(index, cible),
            Commande::LancerSort(visee) => self.lancer_sort(index, visee),
            Commande::FinDeTour => {
                self.fin_de_tour();
                Ok(())
            }
        }
    }

    /// Un joueur accepte une revanche. La nouvelle partie démarre quand les
    /// deux joueurs sont d'accord. Mêmes joueurs, mêmes identifiants.
    fn demander_revanche(&mut self, id: u32) -> Result<(), String> {
        if self.combattants.len() < JOUEURS_REQUIS || self.abandon {
            return Err("Adversaire déconnecté : revanche impossible.".to_string());
        }
        if !self.revanche.contains(&id) {
            self.revanche.push(id);
        }
        if self.revanche.len() >= JOUEURS_REQUIS {
            self.relancer();
        } else {
            let nom = self
                .combattants
                .iter()
                .find(|c| c.id == id)
                .map(|c| c.nom.clone())
                .unwrap_or_default();
            self.message = format!("{} demande une revanche. R = accepter.", nom);
        }
        Ok(())
    }

    /// Remet le salon en état de départ pour une nouvelle partie.
    fn relancer(&mut self) {
        let largeur = self.carte.largeur as i32;
        let pv_max = self.regles.pv_max;
        let pa_max = self.regles.pa_max;
        let pm_max = self.regles.pm_max;
        for (i, c) in self.combattants.iter_mut().enumerate() {
            c.x = if i == 0 { 0 } else { 4.min(largeur - 1) };
            c.y = 0;
            c.pv = pv_max;
            c.pv_max = pv_max;
            c.pa = pa_max;
            c.pm = pm_max;
        }
        // Le premier tour change de camp à chaque revanche.
        self.premier = (self.premier + 1) % self.combattants.len().max(1);
        self.actif = self.premier;
        self.tour = 1;
        self.termine = false;
        self.gagnant = None;
        self.revanche.clear();
        self.abandon = false;
        // Le bandeau repart d'un message neuf : plus rien de l'ancien combat.
        self.message = format!(
            "Revanche ! Au tour de {}.",
            self.combattants[self.actif].nom
        );
    }

    fn deplacer(&mut self, index: usize, cible: Position) -> Result<(), String> {
        let tireur = self.combattants[index].clone();
        if !self.carte.est_dans(&cible) {
            return Err("Case hors de la carte.".to_string());
        }
        let depart = Position::nouveau(tireur.x, tireur.y);
        let chemin = pathfinding_a_star(&self.carte, &depart, &cible, &Contexte::Combat)
            .ok_or_else(|| "Déplacement impossible.".to_string())?;
        if chemin.len() < 2 {
            return Err("Tu es déjà sur cette case.".to_string());
        }
        let mut cout_total = 0;
        for pas in chemin.windows(2) {
            let cout = self
                .carte
                .cout_deplacement(&pas[0], &pas[1], &Contexte::Combat)
                .ok_or_else(|| "Déplacement impossible.".to_string())?;
            cout_total += cout;
        }
        if cout_total > tireur.pm {
            return Err(format!(
                "Pas assez de PM ({} requis, {} restants).",
                cout_total, tireur.pm
            ));
        }
        let c = &mut self.combattants[index];
        c.pm -= cout_total;
        c.x = cible.x;
        c.y = cible.y;
        self.message = format!("{} se déplace en ({}, {}).", c.nom, cible.x, cible.y);
        Ok(())
    }

    fn lancer_sort(&mut self, index: usize, visee: Position) -> Result<(), String> {
        let sort = self.regles.sort.clone();
        let tireur = self.combattants[index].clone();
        if !self.carte.est_dans(&visee) {
            return Err("Case hors de la carte.".to_string());
        }
        if tireur.pa < sort.cout_pa {
            return Err("Pas assez de PA pour ce sort.".to_string());
        }
        let portee_max = sort.portee_max + self.regles.po;
        let dist = Position::nouveau(tireur.x, tireur.y).distance_manhattan(&visee) as u32;
        if dist < sort.portee_min || dist > portee_max {
            return Err(format!("Hors portée ({} cases, max {}).", dist, portee_max));
        }
        self.combattants[index].pa -= sort.cout_pa;
        let zone = cases_dans_zone(&visee, &sort.forme, sort.taille_zone, &self.carte);
        let critique = sort.chance_critique >= 100;
        let degats = calculer_degats(
            &sort,
            self.regles.caracteristiques.get(sort.caracteristique),
            self.regles.niveau,
            0,
            critique,
        );
        let element = sort
            .caracteristique
            .element()
            .map(|e| e.nom().to_string())
            .unwrap_or_default();
        let mut touches = 0;
        let mut cibles_touchees: Vec<String> = Vec::new();
        for (i, c) in self.combattants.iter_mut().enumerate() {
            if i == index {
                continue;
            }
            if zone.contains(&Position::nouveau(c.x, c.y)) {
                c.pv = (c.pv - degats as i32).max(0);
                touches += 1;
                cibles_touchees.push(c.nom.clone());
            }
        }
        if touches == 0 {
            self.message = format!("{} lance {} mais ne touche personne.", tireur.nom, sort.nom);
        } else {
            let mut msg = format!("{} lance {}.", tireur.nom, sort.nom);
            if critique {
                msg.push_str(" Coup critique !");
            }
            for cible in &cibles_touchees {
                if element.is_empty() {
                    msg.push_str(&format!("\n{} -{} PV", cible, degats));
                } else {
                    msg.push_str(&format!("\n{} -{} {} PV", cible, degats, element));
                }
            }
            self.message = msg;
        }
        if self
            .combattants
            .iter()
            .any(|c| c.id != tireur.id && c.pv <= 0)
        {
            self.termine = true;
            self.gagnant = Some(tireur.id);
            self.message = format!("{} remporte le combat !", tireur.nom);
        }
        Ok(())
    }

    fn fin_de_tour(&mut self) {
        self.actif = (self.actif + 1) % self.combattants.len();
        if self.actif == 0 {
            self.tour += 1;
        }
        let pa_max = self.regles.pa_max;
        let pm_max = self.regles.pm_max;
        let c = &mut self.combattants[self.actif];
        c.pa = pa_max;
        c.pm = pm_max;
        self.message = format!("Au tour de {} (tour {}).", c.nom, self.tour);
    }

    /// Un joueur quitte la partie : il perd par abandon (ou libère sa place).
    pub fn abandonner(&mut self, id: u32) {
        let Some(index) = self.combattants.iter().position(|c| c.id == id) else {
            return;
        };
        if self.en_attente() {
            self.combattants.remove(index);
            self.revanche.retain(|r| *r != id);
            self.message = "En attente d'un adversaire...".to_string();
            return;
        }
        self.revanche.retain(|r| *r != id);
        self.abandon = true;
        if !self.termine {
            let autre = self.combattants.iter().find(|c| c.id != id).map(|c| c.id);
            self.termine = true;
            self.gagnant = autre;
            self.message = "Un joueur s'est déconnecté.".to_string();
        }
    }

    /// État public à diffuser à tous les clients.
    pub fn etat(&self) -> EtatPartie {
        let id_actif = if self.en_attente() {
            None
        } else {
            self.combattants.get(self.actif).map(|c| c.id)
        };
        EtatPartie {
            tour: self.tour,
            id_actif,
            combattants: self.combattants.clone(),
            termine: self.termine,
            gagnant: self.gagnant,
            message: self.message.clone(),
            en_attente: self.en_attente(),
        }
    }
}

// ============================================================
//  TESTS UNITAIRES
// ============================================================
#[cfg(test)]
mod tests {
    use super::*;

    fn salon_test() -> Salon {
        Salon::avec_carte(Grille::nouvelle(6, 6, TypeCase::Herbe))
    }

    #[test]
    fn protocol_aller_retour_json() {
        let msg = MessageClient::Action(Action::Deplacer { x: 2, y: 3 });
        let texte = serde_json::to_string(&msg).unwrap();
        let relu: MessageClient = serde_json::from_str(&texte).unwrap();
        assert_eq!(msg, relu);
    }

    #[test]
    fn salon_attend_deux_joueurs() {
        let mut s = salon_test();
        assert!(s.en_attente());
        let id1 = s.ajouter_joueur("Alice".to_string()).unwrap();
        assert!(s.en_attente());
        let id2 = s.ajouter_joueur("Bob".to_string()).unwrap();
        assert!(!s.en_attente());
        assert_ne!(id1, id2);
        assert_eq!(s.etat().id_actif, Some(id1));
        assert!(s.ajouter_joueur("Carla".to_string()).is_err());
        // Action refusée avant le début du combat.
        let mut seul = salon_test();
        seul.ajouter_joueur("Alice".to_string()).unwrap();
        assert!(seul.appliquer(1, Action::FinDeTour).is_err());
    }

    #[test]
    fn salon_refuse_action_hors_tour() {
        let mut s = salon_test();
        s.ajouter_joueur("Alice".to_string()).unwrap();
        s.ajouter_joueur("Bob".to_string()).unwrap();
        let avant = s.etat();
        let err = s.appliquer(2, Action::Deplacer { x: 5, y: 0 }).unwrap_err();
        assert_eq!(err, "Ce n'est pas ton tour.");
        assert_eq!(s.etat(), avant);
    }

    #[test]
    fn salon_deplacement_consomme_les_pm() {
        let mut s = salon_test();
        s.ajouter_joueur("Alice".to_string()).unwrap();
        s.ajouter_joueur("Bob".to_string()).unwrap();
        let pm_max = s.combattants[0].pm;
        s.appliquer(1, Action::Deplacer { x: 1, y: 0 }).unwrap();
        assert_eq!((s.combattants[0].x, s.combattants[0].y), (1, 0));
        assert_eq!(s.combattants[0].pm, pm_max - 1);
    }

    #[test]
    fn salon_deplacement_trop_loin_refuse() {
        let mut s = salon_test();
        s.ajouter_joueur("Alice".to_string()).unwrap();
        s.ajouter_joueur("Bob".to_string()).unwrap();
        let avant = s.etat();
        let err = s.appliquer(1, Action::Deplacer { x: 5, y: 5 }).unwrap_err();
        assert!(err.starts_with("Pas assez de PM"));
        assert_eq!(s.etat(), avant);
    }

    #[test]
    fn salon_sort_blesse_l_adversaire() {
        let mut s = salon_test();
        s.ajouter_joueur("Alice".to_string()).unwrap();
        s.ajouter_joueur("Bob".to_string()).unwrap();
        // Bob est en (4,0) : portée 4, max 4 + 0 PO = 4.
        let pa_avant = s.combattants[0].pa;
        s.appliquer(1, Action::Sort { x: 4, y: 0 }).unwrap();
        assert_eq!(s.combattants[1].pv, s.combattants[1].pv_max - 9);
        assert_eq!(s.combattants[0].pa, pa_avant - 3);
    }

    #[test]
    fn salon_sort_hors_portee_refuse() {
        let mut s = Salon::avec_carte(Grille::nouvelle(8, 8, TypeCase::Herbe));
        s.ajouter_joueur("Alice".to_string()).unwrap();
        s.ajouter_joueur("Bob".to_string()).unwrap();
        let avant = s.etat();
        // Distance 6 : max 4 + 0 PO = 4.
        let err = s.appliquer(1, Action::Sort { x: 6, y: 6 }).unwrap_err();
        assert!(err.starts_with("Hors portée"));
        assert_eq!(s.etat(), avant);
    }

    #[test]
    fn salon_tours_synchronises_et_budgets_regeneres() {
        let mut s = salon_test();
        s.ajouter_joueur("Alice".to_string()).unwrap();
        s.ajouter_joueur("Bob".to_string()).unwrap();
        s.appliquer(1, Action::Sort { x: 4, y: 0 }).unwrap();
        s.appliquer(1, Action::FinDeTour).unwrap();
        assert_eq!(s.etat().id_actif, Some(2));
        assert_eq!(s.tour, 1);
        assert_eq!(s.combattants[1].pa, s.regles.pa_max);
        assert_eq!(s.combattants[1].pm, s.regles.pm_max);
        // Alice ne peut plus jouer pendant le tour de Bob.
        assert!(s.appliquer(1, Action::FinDeTour).is_err());
        s.appliquer(2, Action::FinDeTour).unwrap();
        assert_eq!(s.etat().id_actif, Some(1));
        assert_eq!(s.tour, 2);
        assert_eq!(s.combattants[0].pa, s.regles.pa_max);
        assert_eq!(s.combattants[0].pm, s.regles.pm_max);
    }

    #[test]
    fn salon_combat_termine_refuse_les_actions() {
        let mut s = salon_test();
        s.ajouter_joueur("Alice".to_string()).unwrap();
        s.ajouter_joueur("Bob".to_string()).unwrap();
        s.combattants[1].pv = 5;
        s.appliquer(1, Action::Sort { x: 4, y: 0 }).unwrap();
        assert_eq!(s.combattants[1].pv, 0);
        assert!(s.termine);
        assert_eq!(s.gagnant, Some(1));
        assert_eq!(s.message, "Alice remporte le combat !");
        assert!(s.appliquer(1, Action::FinDeTour).is_err());
    }

    #[test]
    fn salon_abandon_donne_la_victoire_a_l_autre() {
        let mut s = salon_test();
        s.ajouter_joueur("Alice".to_string()).unwrap();
        s.ajouter_joueur("Bob".to_string()).unwrap();
        s.abandonner(1);
        assert!(s.termine);
        assert_eq!(s.gagnant, Some(2));
    }

    /// Termine un combat en un coup (Bob n'a plus que 5 PV).
    fn salon_termine() -> Salon {
        let mut s = salon_test();
        s.ajouter_joueur("Alice".to_string()).unwrap();
        s.ajouter_joueur("Bob".to_string()).unwrap();
        s.combattants[1].pv = 5;
        s.appliquer(1, Action::Sort { x: 4, y: 0 }).unwrap();
        assert!(s.termine);
        s
    }

    #[test]
    fn salon_revanche_demande_les_deux_joueurs() {
        let mut s = salon_termine();
        // Seul Alice a accepté : le combat reste terminé.
        s.appliquer(1, Action::Revanche).unwrap();
        assert!(s.termine);
        assert_eq!(s.message, "Alice demande une revanche. R = accepter.");
        assert!(s.appliquer(1, Action::FinDeTour).is_err());
        // Bob accepte : nouvelle partie, mêmes joueurs, tout est remis à zéro.
        // Le bandeau ne garde rien de l'ancien combat.
        s.appliquer(2, Action::Revanche).unwrap();
        assert!(!s.termine);
        assert_eq!(s.gagnant, None);
        assert_eq!(s.tour, 1);
        assert_eq!(s.message, "Revanche ! Au tour de Bob.");
        assert!(!s.message.contains("remporte") && !s.message.contains("dégâts"));
        // Le premier tour change de camp : c'est Bob qui ouvre la revanche.
        assert_eq!(s.etat().id_actif, Some(2));
        assert_eq!((s.combattants[0].x, s.combattants[0].y), (0, 0));
        assert_eq!((s.combattants[1].x, s.combattants[1].y), (4, 0));
        assert_eq!(s.combattants[1].pv, s.combattants[1].pv_max);
        assert_eq!(s.combattants[0].pa, s.regles.pa_max);
        assert_eq!(s.combattants[0].pm, s.regles.pm_max);
        assert_eq!(s.combattants[0].id, 1);
        assert_eq!(s.combattants[1].id, 2);
        // Le combat reprend normalement, au tour de Bob.
        assert!(s.appliquer(1, Action::Sort { x: 4, y: 0 }).is_err());
        s.appliquer(2, Action::Sort { x: 0, y: 0 }).unwrap();
        assert_eq!(s.combattants[0].pv, s.regles.pv_max - 9);
    }

    #[test]
    fn salon_noms_uniques_et_premier_tour_alterne() {
        let mut s = salon_test();
        let id1 = s.ajouter_joueur("Joueur".to_string()).unwrap();
        let id2 = s.ajouter_joueur("Joueur".to_string()).unwrap();
        // Deux fois « Joueur » : le second reçoit un nom distinct.
        assert_eq!(s.combattants[0].nom, "Joueur");
        assert_eq!(s.combattants[1].nom, "Joueur 2");
        assert_eq!(s.message, "Combat ! Au tour de Joueur.");

        // Première partie : Alice gagne.
        s.combattants[1].pv = 5;
        s.appliquer(id1, Action::Sort { x: 4, y: 0 }).unwrap();
        assert_eq!(s.message, "Joueur remporte le combat !");
        s.appliquer(id1, Action::Revanche).unwrap();
        assert_eq!(s.message, "Joueur demande une revanche. R = accepter.");
        s.appliquer(id2, Action::Revanche).unwrap();
        // Seconde partie : le perdant ouvre.
        assert_eq!(s.etat().id_actif, Some(id2));
        assert_eq!(s.message, "Revanche ! Au tour de Joueur 2.");

        // Seconde partie : Bob gagne, et la troisième revient à Alice.
        s.combattants[0].pv = 5;
        s.appliquer(id2, Action::Sort { x: 0, y: 0 }).unwrap();
        s.appliquer(id1, Action::Revanche).unwrap();
        s.appliquer(id2, Action::Revanche).unwrap();
        assert_eq!(s.etat().id_actif, Some(id1));
        assert_eq!(s.message, "Revanche ! Au tour de Joueur.");
    }

    #[test]
    fn salon_revanche_refusee_hors_fin_de_combat() {
        let mut s = salon_test();
        s.ajouter_joueur("Alice".to_string()).unwrap();
        s.ajouter_joueur("Bob".to_string()).unwrap();
        let err = s.appliquer(1, Action::Revanche).unwrap_err();
        assert_eq!(err, "Le combat n'est pas terminé.");
    }

    #[test]
    fn salon_nom_vide_devient_numero() {
        let mut s = salon_test();
        let id = s.ajouter_joueur("   ".to_string()).unwrap();
        assert_eq!(s.combattants[0].nom, format!("Joueur {}", id));
    }

    #[test]
    fn salon_revanche_refusee_si_adversaire_parti() {
        let s = salon_termine();
        let mut s = s;
        s.abandonner(2);
        let err = s.appliquer(1, Action::Revanche).unwrap_err();
        assert!(err.starts_with("Adversaire déconnecté"));
        assert!(s.termine);
    }
}
