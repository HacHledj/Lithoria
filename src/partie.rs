//! Lithoria — règles d'une partie de combat (héros contre un monstre).
//!
//! Ce module ne fait AUCUN rendu : il ne connaît ni macroquad, ni la souris,
//! ni le temps de frame. Il répond à des questions de règles :
//! - « ce sort est-il lançable ici ? »,
//! - « quels PV restent après ce coup ? »,
//! - « que fait le monstre à son tour ? ».
//!
//! `main.rs` se contente de lui transmettre les clics et d'afficher l'état.

use crate::combat::{Camp, EtatCombat};
use crate::ia::calculer_tour_ia;
use crate::pathfinding::{cases_atteignables_avec_obstacles, pathfinding_a_star_avec_obstacles};
use crate::personnage::Heros;
use crate::sort::{Sort, calculer_degats, cases_dans_zone};
use crate::{Contexte, Grille, Position};

/// Temps d'attente de l'affichage pendant le tour du monstre (en secondes).
pub const DELAI_TOUR_MONSTRE: f32 = 1.5;
/// Message par défaut en mode jeu.
pub const MESSAGE_JEU: &str = "Mode JEU : Clic G = bouger | Clic D = sort | ESPACE = fin de tour";

/// L'état complet d'un combat : positions, PV, budget de tour, sort du héros.
#[derive(Debug, Clone)]
pub struct Partie {
    /// Sort du héros.
    pub sort: Sort,
    /// Tous les sorts accordés par la classe du héros.
    pub sorts: Vec<Sort>,
    /// Budget de PA/PM et camp actif du camp actuellement à jouer.
    pub etat: EtatCombat,
    /// État de combat du héros (budget PA/PM propre au camp joueur).
    pub etat_joueur: EtatCombat,
    /// État de combat du monstre (budget PA/PM propre au camp monstre).
    pub etat_monstre: EtatCombat,
    pub pos_heros: Position,
    pub pos_monstre: Position,
    pub nom_heros: String,
    pub nom_monstre: String,
    pub pv_heros: i32,
    pub pv_monstre: i32,
    /// Résistance du monstre (en %), issue des données.
    pub resistance_monstre: u32,
    /// Dégâts du coup de poing du monstre, issus des données.
    pub degats_monstre: u32,
    /// Budget PM du monstre, issu des données.
    pub pm_monstre: u32,
    /// PV maximum du héros, issus des données.
    pub pv_heros_max: i32,
    /// PV maximum du monstre, issus des données.
    pub pv_monstre_max: i32,
    /// Caractéristique du lanceur (ex. Intelligence), issue de la classe.
    pub carac_lanceur: u32,
    /// Niveau du lanceur, issu de la classe.
    pub niveau_lanceur: u32,
    /// Bonus de portée des sorts (+PO), issu de la classe.
    pub po_bonus: u32,
    /// Dernier sort lancé pendant ce combat (numéro, case visée), pour
    /// orienter le héros.
    pub dernier_sort: Option<(u32, Position)>,
    /// Chemin courant du héros (affiché et parcouru pas à pas).
    pub chemin: Vec<Position>,
    /// Cases touchées par le dernier sort lancé.
    pub zone_sort: Vec<Position>,
    /// Message à afficher sous le HUD.
    pub message: String,
    /// Compteur incrémenté à chaque nouveau message (pour le chat).
    pub message_seq: u64,
    /// Vrai dès qu'un camp est mort.
    pub combat_termine: bool,
    /// Vrai quand le monstre a déjà joué son tour.
    pub monstre_a_joue: bool,
    /// Position de départ du héros lors de l'entrée en combat (phase de placement).
    pub pos_heros_depart: Position,
    /// Position de départ du monstre lors de l'entrée en combat (phase de placement).
    pub pos_monstre_depart: Position,
    /// Cases de placement tirées aléatoirement pour l'équipe alliée (bleues).
    pub cases_placement_heros: Vec<Position>,
    /// Cases de placement tirées aléatoirement pour l'équipe ennemie (rouges).
    pub cases_placement_monstre: Vec<Position>,
    /// Vrai une fois la phase de placement terminée (bouton « Prêt »).
    pub placement_termine: bool,
}

impl Partie {
    /// Met à jour le message courant et incrémente le compteur de messages.
    pub fn set_message(&mut self, msg: String) {
        self.message = msg;
        self.message_seq += 1;
    }

    /// Un combat neuf avec le héros de départ (fiche par défaut).
    pub fn nouvelle() -> Self {
        Self::avec_heros(&Heros::par_defaut())
    }

    /// Un combat neuf avec la fiche du héros : PV, PA, PM, PO, caractéristique
    /// de dégâts, niveau et sorts viennent du héros (classe, niveau, points
    /// de caractéristiques, équipement).
    pub fn avec_heros(heros: &Heros) -> Self {
        // Contenu piloté par les fichiers de données (avec repli embarqué).
        let monstre = crate::donnees::monstre_par_defaut();
        let stats = heros.stats();
        let sorts_disponibles = crate::donnees::charger_sorts();
        // Sorts accordés par la fiche du héros (résolus depuis les données).
        let sorts: Vec<Sort> = heros
            .sorts
            .iter()
            .filter_map(|nom| sorts_disponibles.iter().find(|s| &s.nom == nom).cloned())
            .collect();
        let sort = sorts
            .first()
            .cloned()
            .unwrap_or_else(crate::sort::Sort::boule_de_feu);
        let mut etat_joueur = EtatCombat::nouveau();
        etat_joueur.pa_restants = stats.pa;
        etat_joueur.pm_restants = stats.pm;
        etat_joueur.pa_max = stats.pa;
        etat_joueur.pm_max = stats.pm;
        // État de combat propre au camp monstre (budget PA/PM du monstre).
        let mut etat_monstre = EtatCombat::nouveau();
        etat_monstre.camp_actif = Camp::Monstre;
        etat_monstre.pa_restants = monstre.pa;
        etat_monstre.pm_restants = monstre.pm;
        etat_monstre.pa_max = monstre.pa;
        etat_monstre.pm_max = monstre.pm;
        Partie {
            sort: sort.clone(),
            sorts,
            etat: etat_joueur.clone(),
            etat_joueur,
            etat_monstre,
            pos_heros: Position::nouveau(0, 0),
            pos_monstre: Position::nouveau(3, 3),
            pos_heros_depart: Position::nouveau(0, 0),
            pos_monstre_depart: Position::nouveau(3, 3),
            cases_placement_heros: Vec::new(),
            cases_placement_monstre: Vec::new(),
            nom_heros: heros.nom.clone(),
            nom_monstre: monstre.nom.clone(),
            pv_heros: stats.pv_max,
            pv_monstre: monstre.pv_max,
            resistance_monstre: monstre.resistance,
            degats_monstre: monstre.degats_coup_de_poing,
            pm_monstre: monstre.pm,
            pv_heros_max: stats.pv_max,
            pv_monstre_max: monstre.pv_max,
            carac_lanceur: stats.caracteristiques.get(sort.caracteristique),
            niveau_lanceur: heros.niveau,
            po_bonus: stats.po,
            dernier_sort: None,
            chemin: Vec::new(),
            zone_sort: Vec::new(),
            message: MESSAGE_JEU.to_string(),
            message_seq: 0,
            combat_termine: false,
            monstre_a_joue: false,
            placement_termine: false,
        }
    }

    /// Portée maximale effective du sort courant : portée du sort + bonus PO.
    pub fn portee_max_effective(&self) -> u32 {
        self.sort.portee_max + self.po_bonus
    }

    /// État de combat du joueur à afficher/lire : l'état actif pendant son tour,
    /// sinon la sauvegarde `etat_joueur`. À utiliser pour que le module Vie se
    /// mette à jour après toute modification (déplacement, sort, dégât, débuff).
    pub fn etat_joueur_actif(&self) -> &EtatCombat {
        if self.etat.est_tour_joueur() {
            &self.etat
        } else {
            &self.etat_joueur
        }
    }

    /// Accès mutable à l'état de combat du joueur actif (pour les débuffs).
    /// Pendant le tour du joueur, modifie `etat` ; sinon modifie `etat_joueur`.
    pub fn etat_joueur_mut(&mut self) -> &mut EtatCombat {
        if self.etat.est_tour_joueur() {
            &mut self.etat
        } else {
            &mut self.etat_joueur
        }
    }

    /// Applique un débuff qui retire des PM au joueur (saturé à 0).
    pub fn debuff_pm_joueur(&mut self, montant: u32) {
        let e = self.etat_joueur_mut();
        e.pm_restants = e.pm_restants.saturating_sub(montant);
    }

    /// Applique un débuff qui retire des PA au joueur (saturé à 0).
    pub fn debuff_pa_joueur(&mut self, montant: u32) {
        let e = self.etat_joueur_mut();
        e.pa_restants = e.pa_restants.saturating_sub(montant);
    }

    /// Applique un débuff qui retire de la PO au joueur (saturé à 0).
    pub fn debuff_po_joueur(&mut self, montant: u32) {
        self.po_bonus = self.po_bonus.saturating_sub(montant);
    }

    /// Applique un débuff qui retire des PV au joueur (saturé à 0).
    pub fn debuff_pv_joueur(&mut self, montant: i32) {
        self.pv_heros = (self.pv_heros - montant).max(0);
        if self.pv_heros == 0 {
            self.combat_termine = true;
            self.set_message("TU AS ÉTÉ VAINCU...".to_string());
        }
    }

    /// Texte de portée affiché dans le bandeau, ex. « 1 à 5 PO ».
    pub fn texte_portee(&self) -> String {
        format!(
            "{} à {} PO",
            self.sort.portee_min,
            self.portee_max_effective()
        )
    }

    /// Vrai si le sort donne est selectionnable/lancable maintenant
    /// (tour du joueur, combat non termine, PA suffisants).
    pub fn sort_lancable(&self, sort: &crate::sort::Sort) -> bool {
        self.etat.est_tour_joueur()
            && self.placement_termine
            && !self.combat_termine
            && self.etat.peut_lancer(sort)
    }

    /// Cases atteignables par le héros avec ses PM restants (zone bleue).
    /// Pendant la phase de placement, aucune case n'est atteignable : le combat
    /// n'a pas encore commencé.
    pub fn cases_de_deplacement(&self, carte: &Grille) -> Vec<Position> {
        if !self.placement_termine {
            return Vec::new();
        }
        cases_atteignables_avec_obstacles(
            carte,
            &self.pos_heros,
            self.etat.pm_restants,
            &Contexte::Combat,
            &[self.pos_monstre],
        )
    }

    /// Cases où le héros peut se placer pendant la phase de placement : les
    /// cases tirées aléatoirement pour l'équipe alliée (bleues). Pendant la
    /// phase de placement, aucune autre case n'est disponible.
    pub fn cases_de_placement_heros(&self, carte: &Grille) -> Vec<Position> {
        if self.placement_termine {
            return Vec::new();
        }
        if !self.cases_placement_heros.is_empty() {
            return self.cases_placement_heros.clone();
        }
        // Repli (listes non encore générées) : on tire les mêmes cases que
        // lors de la génération, sans modifier l'état.
        let (bleues, _) = selectionner_placement(&candidats_placement(
            carte,
            &self.pos_heros_depart,
            &self.pos_monstre_depart,
        ));
        bleues
    }

    /// Place le héros sur `cible` pendant la phase de placement, sans coût en
    /// PM. Retourne vrai si le placement a été accepté.
    pub fn placer_heros(&mut self, carte: &Grille, cible: &Position) -> bool {
        if self.placement_termine {
            return false;
        }
        if !self.cases_de_placement_heros(carte).contains(cible) {
            return false;
        }
        self.pos_heros = *cible;
        self.chemin.clear();
        true
    }

    /// Place le héros sur une case aléatoire de sa zone de placement au début
    /// de la phase de placement. Sans effet si la phase est terminée.
    /// Génère (si nécessaire) les listes de placement aléatoires et place le
    /// héros sur une case alliée. Sans effet si la phase est terminée.
    pub fn generer_cases_placement(&mut self, carte: &Grille) {
        if self.placement_termine {
            return;
        }
        self.cases_placement_heros.clear();
        self.cases_placement_monstre.clear();
        let candidats =
            candidats_placement(carte, &self.pos_heros_depart, &self.pos_monstre_depart);
        let (bleues, rouges) = selectionner_placement(&candidats);
        self.cases_placement_heros = bleues;
        self.cases_placement_monstre = rouges;

        if !self.cases_placement_heros.is_empty() {
            let idx = indice_aleatoire(self.cases_placement_heros.len());
            self.pos_heros = self.cases_placement_heros[idx];
            self.chemin.clear();
        } else if carte
            .case(&self.pos_heros_depart)
            .map(|t| t.est_praticable_dans(&Contexte::Combat))
            .unwrap_or(false)
            && self.pos_heros_depart != self.pos_monstre
        {
            self.pos_heros = self.pos_heros_depart;
            self.chemin.clear();
        }
        if !self.cases_placement_monstre.is_empty() {
            let idx = indice_aleatoire(self.cases_placement_monstre.len());
            self.pos_monstre = self.cases_placement_monstre[idx];
        }
    }

    pub fn placer_heros_aleatoire(&mut self, carte: &Grille) {
        if self.placement_termine {
            return;
        }
        if self.cases_placement_heros.is_empty() && self.cases_placement_monstre.is_empty() {
            self.generer_cases_placement(carte);
            return;
        }
        if self.cases_placement_heros.is_empty() {
            // Repli : on garde la position de départ si elle est praticable.
            if carte
                .case(&self.pos_heros_depart)
                .map(|t| t.est_praticable_dans(&Contexte::Combat))
                .unwrap_or(false)
                && self.pos_heros_depart != self.pos_monstre
            {
                self.pos_heros = self.pos_heros_depart;
                self.chemin.clear();
            }
            return;
        }
        let idx = indice_aleatoire(self.cases_placement_heros.len());
        self.pos_heros = self.cases_placement_heros[idx];
        self.chemin.clear();
    }

    /// Place le monstre sur une case aléatoire de sa zone de placement,
    /// simulant le placement par l'IA. Sans effet si la phase est terminée.
    pub fn placer_monstre_placement(&mut self, carte: &Grille) {
        if self.placement_termine {
            return;
        }
        if self.cases_placement_heros.is_empty() && self.cases_placement_monstre.is_empty() {
            self.generer_cases_placement(carte);
            return;
        }
        if self.cases_placement_monstre.is_empty() {
            return;
        }
        let idx = indice_aleatoire(self.cases_placement_monstre.len());
        self.pos_monstre = self.cases_placement_monstre[idx];
    }

    /// Cases de placement du monstre pendant la phase de placement : les cases
    /// tirées aléatoirement pour l'équipe ennemie (rouges).
    pub fn cases_de_placement_monstre(&self, carte: &Grille) -> Vec<Position> {
        if self.placement_termine {
            return Vec::new();
        }
        if !self.cases_placement_monstre.is_empty() {
            return self.cases_placement_monstre.clone();
        }
        let (_, rouges) = selectionner_placement(&candidats_placement(
            carte,
            &self.pos_heros_depart,
            &self.pos_monstre_depart,
        ));
        rouges
    }

    /// Cases valides pour lancer le sort courant (portée + cases praticables).
    /// La portée (PO) suit la règle de coût diagonal (diagonal = 2 PO) et
    /// contourne les obstacles qui bloquent la ligne de vue (murs, menhirs),
    /// mais passe à travers les obstacles non bloquants (eau).
    pub fn cases_de_sort(&self, carte: &Grille) -> Vec<Position> {
        self.cases_a_portee(carte, &self.pos_heros)
    }

    /// Cases valides pour lancer le sort courant, comme si le héros était à
    /// `origine` (utilisé pour la prévisualisation pendant un déplacement).
    pub fn cases_de_sort_depuis(&self, carte: &Grille, origine: &Position) -> Vec<Position> {
        self.cases_a_portee_depuis(carte, origine)
    }

    /// Calcule les cases à portée (PO) depuis la position du héros.
    fn cases_a_portee(&self, carte: &Grille, origine: &Position) -> Vec<Position> {
        self.cases_a_portee_depuis(carte, origine)
    }

    /// Calcule les cases à portée (PO) depuis `origine`.
    fn cases_a_portee_depuis(&self, carte: &Grille, origine: &Position) -> Vec<Position> {
        use std::cmp::Reverse;
        use std::collections::{BinaryHeap, HashMap};

        let min = self.sort.portee_min;
        let max = self.portee_max_effective();

        if let Some(t) = carte.case(origine) {
            if t.bloque_ligne_de_vue() {
                return Vec::new();
            }
        } else {
            return Vec::new();
        }

        let mut couts: HashMap<Position, u32> = HashMap::new();
        let mut file: BinaryHeap<Reverse<(u32, Position)>> = BinaryHeap::new();
        couts.insert(*origine, 0);
        file.push(Reverse((0, *origine)));

        while let Some(Reverse((cout_actuel, pos))) = file.pop() {
            if let Some(&meilleur) = couts.get(&pos)
                && cout_actuel > meilleur
            {
                continue;
            }
            for &(dx, dy) in &[
                (1i32, 0i32),
                (-1, 0),
                (0, 1),
                (0, -1),
                (1, 1),
                (1, -1),
                (-1, 1),
                (-1, -1),
            ] {
                let voisin = Position::nouveau(pos.x + dx, pos.y + dy);
                if let Some(cout_pas) = carte.cout_portee(&pos, &voisin) {
                    let nouveau_cout = cout_actuel + cout_pas;
                    if nouveau_cout <= max {
                        let est_meilleur = couts.get(&voisin).is_none_or(|&c| nouveau_cout < c);
                        if est_meilleur {
                            couts.insert(voisin, nouveau_cout);
                            file.push(Reverse((nouveau_cout, voisin)));
                        }
                    }
                }
            }
        }

        couts
            .into_iter()
            .filter(|(p, c)| {
                *c >= min
                    && *c <= max
                    && carte
                        .case(p)
                        .map(|t| t.est_praticable_dans(&Contexte::Combat))
                        .unwrap_or(false)
            })
            .map(|(p, _)| p)
            .collect()
    }

    /// Recalcule le chemin vers `cible`. Retourne vrai si le héros doit marcher.
    /// Refusé hors du tour du joueur.
    pub fn demander_deplacement(&mut self, carte: &Grille, cible: &Position) -> bool {
        if !self.placement_termine || !self.etat.est_tour_joueur() {
            self.chemin.clear();
            return false;
        }
        if *cible == self.pos_monstre {
            self.chemin.clear();
            return false;
        }
        // Une case hors de la zone atteignable avec les PM restants ne déclenche
        // aucun déplacement : on refuse immédiatement.
        if !self.cases_de_deplacement(carte).contains(cible) {
            self.chemin.clear();
            return false;
        }
        self.chemin = pathfinding_a_star_avec_obstacles(
            carte,
            &self.pos_heros,
            cible,
            &Contexte::Combat,
            &[self.pos_monstre],
        )
        .unwrap_or_default();
        self.chemin.len() >= 2
    }

    /// Paie le pas `depuis -> vers` et déplace le héros si les PM suffisent.
    /// Retourne faux (sans rien changer) si le pas est interdit, hors tour du
    /// joueur ou trop cher.
    pub fn avancer_sur(&mut self, carte: &Grille, depuis: &Position, vers: &Position) -> bool {
        if !self.placement_termine || !self.etat.est_tour_joueur() {
            return false;
        }
        if *vers == self.pos_monstre {
            return false;
        }
        let cout = match carte.cout_deplacement(depuis, vers, &Contexte::Combat) {
            Some(c) => c,
            None => return false,
        };
        if self.etat.consommer_pm(cout) {
            self.pos_heros = *vers;
            true
        } else {
            false
        }
    }

    /// Lance le sort du héros sur `vise`. Applique toutes les règles :
    /// carte, PA, portée, zone, dégâts, mort du monstre.
    pub fn lancer_sort(&mut self, carte: &Grille, vise: &Position) {
        if !self.placement_termine {
            self.set_message("Phase de placement : cliquez sur Prêt.".to_string());
            self.zone_sort.clear();
            return;
        }
        if !self.etat.est_tour_joueur() {
            self.set_message("Attends ton tour !".to_string());
            self.zone_sort.clear();
            return;
        }
        if !carte.est_dans(vise) {
            self.set_message("Clic hors de la carte !".to_string());
            return;
        }

        if !self.etat.peut_lancer(&self.sort) {
            self.set_message("Pas assez de PA pour ce sort !".to_string());
            self.zone_sort.clear();
            return;
        }

        let dist = self.pos_heros.distance_manhattan(vise) as u32;
        if dist < self.sort.portee_min || dist > self.portee_max_effective() {
            self.set_message(format!(
                "Hors portée ({} cases, max {})",
                dist,
                self.portee_max_effective()
            ));
            self.zone_sort.clear();
            return;
        }

        self.etat.consommer_pa(self.sort.cout_pa);
        let numero = self.dernier_sort.map_or(1, |(n, _)| n + 1);
        self.dernier_sort = Some((numero, *vise));
        self.zone_sort = cases_dans_zone(vise, &self.sort.forme, self.sort.taille_zone, carte);

        if self.pv_monstre <= 0 {
            self.set_message("Le monstre est déjà vaincu.".to_string());
            return;
        }

        if !self.zone_sort.contains(&self.pos_monstre) {
            self.set_message("Sort lancé, mais le monstre n'est pas dans la zone.".to_string());
            return;
        }

        let critique = self.sort.chance_critique >= 100;
        let degats = calculer_degats(
            &self.sort,
            self.carac_lanceur,
            self.niveau_lanceur,
            self.resistance_monstre,
            critique,
        );
        self.pv_monstre -= degats as i32;
        let element = self
            .sort
            .caracteristique
            .element()
            .map(|e| e.nom().to_string())
            .unwrap_or_default();
        let mut msg = format!("{} lance {}.", self.nom_heros, self.sort.nom);
        if critique {
            msg.push_str(" Coup critique !");
        }
        if element.is_empty() {
            msg.push_str(&format!("\n{} -{} PV", self.nom_monstre, degats));
        } else {
            msg.push_str(&format!(
                "\n{} -{} {} PV",
                self.nom_monstre, degats, element
            ));
        }
        self.set_message(msg);

        if self.pv_monstre <= 0 {
            self.pv_monstre = 0;
            self.set_message("MONSTRE VAINCU !".to_string());
            self.combat_termine = true;
        }
    }

    /// Attaque au corps à corps (coup de poing) du héros sur le monstre adjacent.
    pub fn attaquer_corps_a_corps(&mut self, degats: u32) {
        if !self.placement_termine {
            self.set_message("Phase de placement : cliquez sur Prêt.".to_string());
            return;
        }
        if !self.etat.est_tour_joueur() {
            self.set_message("Attends ton tour !".to_string());
            return;
        }
        if self.pv_monstre <= 0 {
            self.set_message("Le monstre est déjà vaincu.".to_string());
            return;
        }
        let distance = self.pos_heros.distance_manhattan(&self.pos_monstre);
        if distance != 1 {
            self.set_message("Pas adjacent au monstre.".to_string());
            return;
        }
        if self.etat.pa_restants < 1 {
            self.set_message("Pas assez de PA.".to_string());
            return;
        }
        self.etat.consommer_pa(1);
        self.pv_monstre -= degats as i32;
        self.set_message(format!(
            "Coup de poing ! {} dégâts ({} PA restants)",
            degats, self.etat.pa_restants
        ));
        if self.pv_monstre <= 0 {
            self.pv_monstre = 0;
            self.set_message("MONSTRE VAINCU !".to_string());
            self.combat_termine = true;
        }
    }

    /// Le joueur passe la main : le camp du monstre devient actif.
    /// Refusé pendant la phase de placement (le bouton « Prêt » doit d'abord
    /// terminer la phase de placement).
    pub fn terminer_tour_joueur(&mut self) {
        if !self.placement_termine {
            return;
        }
        // Sauvegarde l'état du joueur, puis bascule sur l'état du monstre (régénéré).
        self.etat_joueur = self.etat.clone();
        self.etat = self.etat_monstre.clone();
        self.etat.camp_actif = Camp::Monstre;
        self.etat.pa_restants = self.etat.pa_max;
        self.etat.pm_restants = self.etat.pm_max;
        self.etat.num_tour = self.etat_joueur.num_tour;
        self.set_message("Tour du monstre...".to_string());
        self.monstre_a_joue = false;
    }

    /// Le monstre joue une fois : il se rapproche et frappe si adjacent.
    pub fn jouer_tour_monstre(&mut self, carte: &Grille) {
        let tour = calculer_tour_ia(
            carte,
            &self.pos_monstre,
            &self.pos_heros,
            self.pm_monstre,
            self.degats_monstre,
        );
        self.pos_monstre = tour.nouvelle_position;
        self.pv_heros -= tour.degats_infliges as i32;
        self.set_message(tour.message);
        self.monstre_a_joue = true;

        if self.pv_heros <= 0 {
            self.pv_heros = 0;
            self.set_message("TU AS ÉTÉ VAINCU...".to_string());
            self.combat_termine = true;
        }
    }

    /// Clôt le tour du monstre et rend la main au joueur.
    pub fn fin_tour_monstre(&mut self) {
        self.etat_monstre = self.etat.clone();
        self.etat = self.etat_joueur.clone();
        self.etat.camp_actif = Camp::Joueur;
        self.etat.pa_restants = self.etat.pa_max;
        self.etat.pm_restants = self.etat.pm_max;
        self.etat.num_tour += 1;
        self.set_message(format!("Tour {} — à toi de jouer !", self.etat.num_tour));
        self.monstre_a_joue = false;
    }

    /// Remet le combat à zéro.
    pub fn recommencer(&mut self) {
        *self = Partie::nouvelle();
        self.set_message("Nouveau combat !".to_string());
    }

    /// Après la mort du héros : sort du combat et remet l'état du combat à
    /// jour (PV du héros et du monstre au maximum, PA/PM/tour réinitialisés).
    /// Le compteur de messages est conservé pour ne pas dupliquer le chat.
    pub fn reinitialiser_apres_defaite(&mut self, heros: &Heros) {
        let seq = self.message_seq;
        *self = Self::avec_heros(heros);
        self.message_seq = seq;
    }

    /// Prépare un combat avec la fiche du héros et des positions de départ
    /// données (boucle exploration → combat).
    pub fn demarrer_combat(&mut self, heros: &Heros, pos_heros: Position, pos_monstre: Position) {
        *self = Self::avec_heros(heros);
        self.pos_heros = pos_heros;
        self.pos_monstre = pos_monstre;
        self.pos_heros_depart = pos_heros;
        self.pos_monstre_depart = pos_monstre;
        self.cases_placement_heros = Vec::new();
        self.cases_placement_monstre = Vec::new();
    }
}

/// Cases praticables en combat dans un rayon de 10 PO (Manhattan) autour des
/// deux positions de départ (intersection des deux zones), pour que les cases
/// choisies restent valides quel que soit le point de référence.
fn candidats_placement(
    carte: &Grille,
    centre_heros: &Position,
    centre_monstre: &Position,
) -> Vec<Position> {
    let mut cases = Vec::new();
    for y in 0..carte.hauteur as i32 {
        for x in 0..carte.largeur as i32 {
            let p = Position::nouveau(x, y);
            if p.distance_manhattan(centre_heros) > 10 {
                continue;
            }
            if p.distance_manhattan(centre_monstre) > 10 {
                continue;
            }
            if let Some(t) = carte.case(&p)
                && t.est_praticable_dans(&Contexte::Combat)
            {
                cases.push(p);
            }
        }
    }
    cases
}

/// Mélange une liste de positions (Fisher-Yates) avec un RNG local.
fn melanger_positions(liste: &mut [Position]) {
    if liste.len() <= 1 {
        return;
    }
    let mut seed = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0);
    for i in (1..liste.len()).rev() {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let j = (seed as usize) % (i + 1);
        liste.swap(i, j);
    }
}

/// Sélectionne aléatoirement 8 cases alliées et 8 cases ennemies disjointes
/// parmi les candidats. Si moins de 16 candidats, répartition équitable.
fn selectionner_placement(candidats: &[Position]) -> (Vec<Position>, Vec<Position>) {
    if candidats.is_empty() {
        return (Vec::new(), Vec::new());
    }
    let mut melanges = candidats.to_vec();
    melanger_positions(&mut melanges);
    let n = melanges.len();
    let (nb_b, nb_r) = if n >= 16 {
        (8usize, 8usize)
    } else {
        (n / 2, n - n / 2)
    };
    let bleues = melanges[..nb_b].to_vec();
    let rouges = melanges[nb_b..nb_b + nb_r].to_vec();
    (bleues, rouges)
}

/// Tire un indice pseudo-aléatoire dans [0, n) à partir de l'horloge système.
fn indice_aleatoire(n: usize) -> usize {
    if n == 0 {
        return 0;
    }
    let seed = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as usize)
        .unwrap_or(0);
    let mut x = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
    x ^= x >> 33;
    x = x.wrapping_mul(0xff51afd7ed558ccd);
    x ^= x >> 33;
    x % n
}

// ============================================================
//  TESTS UNITAIRES
// ============================================================
#[cfg(test)]
mod tests {
    use super::*;
    use crate::TypeCase;

    fn carte_6x6() -> Grille {
        Grille::nouvelle(6, 6, TypeCase::Herbe)
    }

    #[test]
    fn etat_initial() {
        let p = Partie::nouvelle();
        assert_eq!(p.pv_heros, p.pv_heros_max);
        assert_eq!(p.pv_monstre, p.pv_monstre_max);
        assert!(!p.combat_termine);
    }

    #[test]
    fn avancer_sur_consomme_les_pm() {
        let carte = carte_6x6();
        let mut p = Partie::nouvelle();
        p.placement_termine = true;
        let pm_avant = p.etat.pm_restants;
        assert!(p.avancer_sur(&carte, &Position::nouveau(0, 0), &Position::nouveau(1, 0)));
        assert_eq!(p.pos_heros, Position::nouveau(1, 0));
        assert_eq!(p.etat.pm_restants, pm_avant - 1);
    }

    #[test]
    fn avancer_sur_refuse_sans_pm() {
        let carte = carte_6x6();
        let mut p = Partie::nouvelle();
        p.placement_termine = true;
        p.etat.pm_restants = 1;
        // Une diagonale coûte 2 PM : refusée après paiement.
        assert!(!p.avancer_sur(&carte, &Position::nouveau(0, 0), &Position::nouveau(1, 1)));
        assert_eq!(p.pos_heros, Position::nouveau(0, 0));
        assert_eq!(p.etat.pm_restants, 1);
    }

    #[test]
    fn sort_hors_carte_ne_coute_rien() {
        let carte = carte_6x6();
        let mut p = Partie::nouvelle();
        p.placement_termine = true;
        let pa_avant = p.etat.pa_restants;
        p.lancer_sort(&carte, &Position::nouveau(9, 9));
        assert_eq!(p.message, "Clic hors de la carte !");
        assert_eq!(p.etat.pa_restants, pa_avant);
    }

    #[test]
    fn sort_lance_memorise_la_cible() {
        let carte = carte_6x6();
        let mut p = Partie::nouvelle();
        p.placement_termine = true;
        p.po_bonus = 0;
        let cible = Position::nouveau(2, 2);
        p.lancer_sort(&carte, &cible);
        assert_eq!(p.dernier_sort, Some((1, cible)));
        // Un sort refusé ne fait pas tourner le héros.
        p.lancer_sort(&carte, &Position::nouveau(5, 5));
        assert_eq!(p.dernier_sort, Some((1, cible)));
    }

    #[test]
    fn sort_sans_pa_refuse() {
        let carte = carte_6x6();
        let mut p = Partie::nouvelle();
        p.placement_termine = true;
        p.etat.pa_restants = 2; // le sort coûte 3 PA
        p.lancer_sort(&carte, &Position::nouveau(3, 3));
        assert_eq!(p.message, "Pas assez de PA pour ce sort !");
    }

    #[test]
    fn sort_hors_portee_refuse_sans_payer() {
        let carte = carte_6x6();
        let mut p = Partie::nouvelle();
        p.placement_termine = true;
        p.po_bonus = 0;
        let pa_avant = p.etat.pa_restants;
        p.lancer_sort(&carte, &Position::nouveau(5, 5)); // distance 5, max 4
        assert!(p.message.starts_with("Hors portée"));
        assert_eq!(p.etat.pa_restants, pa_avant);
    }

    #[test]
    fn bonus_po_augmente_la_portee_max() {
        let carte = carte_6x6();
        let mut p = Partie::nouvelle();
        p.placement_termine = true;
        p.po_bonus = 1;
        p.pos_monstre = Position::nouveau(3, 2);
        // Distance 5 (Manhattan) : hors portée sans bonus, atteignable avec +1 PO.
        p.lancer_sort(&carte, &Position::nouveau(3, 2));
        // 5 + 3 + 0 (niveau 1) = 8 bruts, 25 % de résistance -> 6.
        assert_eq!(p.pv_monstre, p.pv_monstre_max - 4);
        assert_eq!(p.etat.pa_restants, 3);
    }

    #[test]
    fn texte_portee_avec_et_sans_bonus() {
        let mut p = Partie::nouvelle();
        p.placement_termine = true;
        p.po_bonus = 0;
        assert_eq!(p.texte_portee(), "1 à 4 PO");
        p.po_bonus = 2;
        assert_eq!(p.texte_portee(), "1 à 6 PO");
    }

    #[test]
    fn sort_sur_le_monstre_inflige_des_degats() {
        let carte = carte_6x6();
        let mut p = Partie::nouvelle();
        p.placement_termine = true;
        p.pos_monstre = Position::nouveau(2, 2);
        p.lancer_sort(&carte, &Position::nouveau(2, 2));
        // 5 + 3 + 0 = 8 bruts, 25 % de résistance -> 6.
        assert_eq!(p.pv_monstre, p.pv_monstre_max - 4);
        assert_eq!(p.etat.pa_restants, 3);
        assert!(!p.combat_termine);
    }

    #[test]
    fn sort_hors_zone_consomme_les_pa_quand_meme() {
        let carte = carte_6x6();
        let mut p = Partie::nouvelle();
        p.placement_termine = true;
        p.lancer_sort(&carte, &Position::nouveau(1, 1)); // loin du monstre
        assert_eq!(
            p.message,
            "Sort lancé, mais le monstre n'est pas dans la zone."
        );
        assert_eq!(p.pv_monstre, p.pv_monstre_max);
        assert_eq!(p.etat.pa_restants, 3);
    }

    #[test]
    fn monstre_tue_termine_le_combat() {
        let carte = carte_6x6();
        let mut p = Partie::nouvelle();
        p.placement_termine = true;
        p.pv_monstre = 1;
        p.pos_monstre = Position::nouveau(2, 2);
        p.lancer_sort(&carte, &Position::nouveau(2, 2));
        assert_eq!(p.pv_monstre, 0);
        assert_eq!(p.message, "MONSTRE VAINCU !");
        assert!(p.combat_termine);
    }

    #[test]
    fn tour_monstre_adjacent_blesse_le_heros() {
        let carte = carte_6x6();
        let mut p = Partie::nouvelle();
        p.placement_termine = true;
        p.pos_monstre = Position::nouveau(1, 0);
        p.terminer_tour_joueur();
        p.jouer_tour_monstre(&carte);
        assert_eq!(p.pv_heros, p.pv_heros_max - 8);
        assert!(p.monstre_a_joue);
    }

    #[test]
    fn mort_du_heros_termine_le_combat() {
        let carte = carte_6x6();
        let mut p = Partie::nouvelle();
        p.placement_termine = true;
        p.pos_monstre = Position::nouveau(1, 0);
        p.pv_heros = 5;
        p.terminer_tour_joueur();
        p.jouer_tour_monstre(&carte);
        assert_eq!(p.pv_heros, 0);
        assert!(p.combat_termine);
        assert_eq!(p.message, "TU AS ÉTÉ VAINCU...");
    }

    #[test]
    fn deplacement_refuse_pendant_le_tour_du_monstre() {
        let carte = carte_6x6();
        let mut p = Partie::nouvelle();
        p.placement_termine = true;
        p.terminer_tour_joueur();
        let pm_avant = p.etat.pm_restants;
        assert!(!p.demander_deplacement(&carte, &Position::nouveau(1, 0)));
        assert!(p.chemin.is_empty());
        assert!(!p.avancer_sur(&carte, &Position::nouveau(0, 0), &Position::nouveau(1, 0)));
        assert_eq!(p.pos_heros, Position::nouveau(0, 0));
        assert_eq!(p.etat.pm_restants, pm_avant);
    }

    #[test]
    fn sort_refuse_pendant_le_tour_du_monstre() {
        let carte = carte_6x6();
        let mut p = Partie::nouvelle();
        p.placement_termine = true;
        p.terminer_tour_joueur();
        let pa_avant = p.etat.pa_restants;
        let pv_avant = p.pv_monstre;
        p.lancer_sort(&carte, &Position::nouveau(3, 3));
        assert_eq!(p.message, "Attends ton tour !");
        assert_eq!(p.etat.pa_restants, pa_avant);
        assert_eq!(p.pv_monstre, pv_avant);
    }

    #[test]
    fn fin_tour_monstre_rend_la_main() {
        let mut p = Partie::nouvelle();
        p.placement_termine = true;
        p.terminer_tour_joueur();
        p.fin_tour_monstre();
        assert!(p.etat.est_tour_joueur());
        assert_eq!(p.etat.num_tour, 2);
        assert!(!p.monstre_a_joue);
    }

    #[test]
    fn recommencer_remet_tout_a_zero() {
        let mut p = Partie::nouvelle();
        p.placement_termine = true;
        p.pv_heros = 3;
        p.pv_monstre = 2;
        p.combat_termine = true;
        p.recommencer();
        assert_eq!(p.pv_heros, p.pv_heros_max);
        assert_eq!(p.pv_monstre, p.pv_monstre_max);
        assert!(!p.combat_termine);
        assert_eq!(p.etat.num_tour, 1);
        assert_eq!(p.message, "Nouveau combat !");
    }

    #[test]
    fn reinitialiser_apres_defaite_remet_les_pv_au_max() {
        let mut p = Partie::nouvelle();
        p.placement_termine = true;
        p.pv_heros = 0;
        p.pv_monstre = 4;
        p.combat_termine = true;
        let seq = p.message_seq;
        p.reinitialiser_apres_defaite(&Heros::par_defaut());
        assert_eq!(p.pv_heros, p.pv_heros_max);
        assert_eq!(p.pv_monstre, p.pv_monstre_max);
        assert!(!p.combat_termine);
        assert_eq!(p.etat.num_tour, 1);
        assert!(p.etat.est_tour_joueur());
        assert_eq!(p.message_seq, seq);
    }
}
