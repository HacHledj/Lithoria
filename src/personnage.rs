//! Lithoria — fiche du héros : expérience, niveaux, caractéristiques,
//! inventaire et équipement.
//!
//! Ce module ne fait AUCUN rendu : il ne connaît ni macroquad, ni la souris.
//! Il répond à des questions de règles : « quel niveau après cette
//! expérience ? », « quels PV avec cet équipement ? », « que donne ce
//! monstre ? ». `main.rs` affiche la fiche et l'inventaire.

use crate::donnees::{
    Bonus, CLASSE_DEV, Classe, Emplacement, Objet, charger_classes, charger_sorts,
    classe_par_defaut, sorts_communs,
};
use crate::sort::Caracteristique;
use serde::{Deserialize, Serialize};
use std::fs;

/// Points de caractéristiques gagnés à chaque niveau.
pub const POINTS_PAR_NIVEAU: u32 = 5;
/// PV gagnés à chaque niveau (en plus de la Vitalité).
pub const PV_PAR_NIVEAU: i32 = 10;
/// PV gagnés par point de Vitalité au-dessus de la base de la classe.
pub const PV_PAR_VITALITE: i32 = 1;
/// Fichier de sauvegarde de la fiche (dans le dossier courant).
pub const CHEMIN_SAUVEGARDE: &str = if cfg!(feature = "dev") {
    "sauvegarde_dev.json"
} else {
    "sauvegarde.json"
};

/// Les 6 caractéristiques (valeurs positives).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Caracteristiques {
    #[serde(default)]
    pub force: u32,
    #[serde(default)]
    pub agilite: u32,
    #[serde(default)]
    pub intelligence: u32,
    #[serde(default)]
    pub chance: u32,
    #[serde(default)]
    pub vitalite: u32,
    #[serde(default)]
    pub sagesse: u32,
}

impl Caracteristiques {
    /// Les 6 caractéristiques à la même valeur de base.
    pub fn nouvelle(base: u32) -> Self {
        Caracteristiques {
            force: base,
            agilite: base,
            intelligence: base,
            chance: base,
            vitalite: base,
            sagesse: base,
        }
    }

    /// Lit une caractéristique précise.
    pub fn get(&self, c: Caracteristique) -> u32 {
        match c {
            Caracteristique::Force => self.force,
            Caracteristique::Agilite => self.agilite,
            Caracteristique::Intelligence => self.intelligence,
            Caracteristique::Chance => self.chance,
            Caracteristique::Vitalite => self.vitalite,
            Caracteristique::Sagesse => self.sagesse,
        }
    }

    /// Ajoute `n` à une caractéristique précise.
    pub fn ajouter(&mut self, c: Caracteristique, n: u32) {
        match c {
            Caracteristique::Force => self.force += n,
            Caracteristique::Agilite => self.agilite += n,
            Caracteristique::Intelligence => self.intelligence += n,
            Caracteristique::Chance => self.chance += n,
            Caracteristique::Vitalite => self.vitalite += n,
            Caracteristique::Sagesse => self.sagesse += n,
        }
    }
}

/// Valeur entière ramenée à zéro minimum (un bonus négatif ne descend pas sous 0).
fn avec_signe(valeur: u32, delta: i32) -> u32 {
    (valeur as i64 + delta as i64).max(0) as u32
}

/// Équipement porté : un objet au maximum par emplacement.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Equipement {
    #[serde(default)]
    pub tete: Option<Objet>,
    #[serde(default)]
    pub cou: Option<Objet>,
    #[serde(default)]
    pub epaule_g: Option<Objet>,
    #[serde(default)]
    pub epaule_d: Option<Objet>,
    #[serde(default)]
    pub torse: Option<Objet>,
    #[serde(default)]
    pub cape: Option<Objet>,
    #[serde(default)]
    pub poignet_g: Option<Objet>,
    #[serde(default)]
    pub poignet_d: Option<Objet>,
    #[serde(default)]
    pub mains_g: Option<Objet>,
    #[serde(default)]
    pub mains_d: Option<Objet>,
    #[serde(default)]
    pub arme_g: Option<Objet>,
    #[serde(default)]
    pub arme_d: Option<Objet>,
    #[serde(default)]
    pub ceinture: Option<Objet>,
    #[serde(default)]
    pub jambe: Option<Objet>,
    #[serde(default)]
    pub pied_g: Option<Objet>,
    #[serde(default)]
    pub pied_d: Option<Objet>,
    #[serde(default)]
    pub doigt_g: Option<Objet>,
    #[serde(default)]
    pub doigt_d: Option<Objet>,
    #[serde(default)]
    pub pierre1: Option<Objet>,
    #[serde(default)]
    pub pierre2: Option<Objet>,
    #[serde(default)]
    pub pierre3: Option<Objet>,
    #[serde(default)]
    pub pierre4: Option<Objet>,
    #[serde(default)]
    pub pierre5: Option<Objet>,
    #[serde(default)]
    pub pierre6: Option<Objet>,
}

impl Equipement {
    /// Accès modifiable au créneau d'un emplacement.
    pub fn creneau(&mut self, e: Emplacement) -> &mut Option<Objet> {
        match e {
            Emplacement::Tete => &mut self.tete,
            Emplacement::Cou => &mut self.cou,
            Emplacement::EpauleG => &mut self.epaule_g,
            Emplacement::EpauleD => &mut self.epaule_d,
            Emplacement::Torse => &mut self.torse,
            Emplacement::Cape => &mut self.cape,
            Emplacement::PoignetG => &mut self.poignet_g,
            Emplacement::PoignetD => &mut self.poignet_d,
            Emplacement::MainsG => &mut self.mains_g,
            Emplacement::MainsD => &mut self.mains_d,
            Emplacement::ArmeG => &mut self.arme_g,
            Emplacement::ArmeD => &mut self.arme_d,
            Emplacement::Ceinture => &mut self.ceinture,
            Emplacement::Jambe => &mut self.jambe,
            Emplacement::PiedG => &mut self.pied_g,
            Emplacement::PiedD => &mut self.pied_d,
            Emplacement::DoigtG => &mut self.doigt_g,
            Emplacement::DoigtD => &mut self.doigt_d,
            Emplacement::Pierre1 => &mut self.pierre1,
            Emplacement::Pierre2 => &mut self.pierre2,
            Emplacement::Pierre3 => &mut self.pierre3,
            Emplacement::Pierre4 => &mut self.pierre4,
            Emplacement::Pierre5 => &mut self.pierre5,
            Emplacement::Pierre6 => &mut self.pierre6,
        }
    }

    /// Lit l'objet porté à un emplacement.
    pub fn lire(&self, e: Emplacement) -> Option<&Objet> {
        match e {
            Emplacement::Tete => self.tete.as_ref(),
            Emplacement::Cou => self.cou.as_ref(),
            Emplacement::EpauleG => self.epaule_g.as_ref(),
            Emplacement::EpauleD => self.epaule_d.as_ref(),
            Emplacement::Torse => self.torse.as_ref(),
            Emplacement::Cape => self.cape.as_ref(),
            Emplacement::PoignetG => self.poignet_g.as_ref(),
            Emplacement::PoignetD => self.poignet_d.as_ref(),
            Emplacement::MainsG => self.mains_g.as_ref(),
            Emplacement::MainsD => self.mains_d.as_ref(),
            Emplacement::ArmeG => self.arme_g.as_ref(),
            Emplacement::ArmeD => self.arme_d.as_ref(),
            Emplacement::Ceinture => self.ceinture.as_ref(),
            Emplacement::Jambe => self.jambe.as_ref(),
            Emplacement::PiedG => self.pied_g.as_ref(),
            Emplacement::PiedD => self.pied_d.as_ref(),
            Emplacement::DoigtG => self.doigt_g.as_ref(),
            Emplacement::DoigtD => self.doigt_d.as_ref(),
            Emplacement::Pierre1 => self.pierre1.as_ref(),
            Emplacement::Pierre2 => self.pierre2.as_ref(),
            Emplacement::Pierre3 => self.pierre3.as_ref(),
            Emplacement::Pierre4 => self.pierre4.as_ref(),
            Emplacement::Pierre5 => self.pierre5.as_ref(),
            Emplacement::Pierre6 => self.pierre6.as_ref(),
        }
    }

    /// Tous les objets portés.
    pub fn liste(&self) -> Vec<&Objet> {
        [
            self.tete.as_ref(),
            self.cou.as_ref(),
            self.epaule_g.as_ref(),
            self.epaule_d.as_ref(),
            self.torse.as_ref(),
            self.cape.as_ref(),
            self.poignet_g.as_ref(),
            self.poignet_d.as_ref(),
            self.mains_g.as_ref(),
            self.mains_d.as_ref(),
            self.arme_g.as_ref(),
            self.arme_d.as_ref(),
            self.ceinture.as_ref(),
            self.jambe.as_ref(),
            self.pied_g.as_ref(),
            self.pied_d.as_ref(),
            self.doigt_g.as_ref(),
            self.doigt_d.as_ref(),
            self.pierre1.as_ref(),
            self.pierre2.as_ref(),
            self.pierre3.as_ref(),
            self.pierre4.as_ref(),
            self.pierre5.as_ref(),
            self.pierre6.as_ref(),
        ]
        .into_iter()
        .flatten()
        .collect()
    }
}

/// Statistiques de combat calculées depuis la fiche du héros.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stats {
    pub pv_max: i32,
    pub pa: u32,
    pub pm: u32,
    pub po: u32,
    /// Points d'initiative (1 par défaut).
    pub pi: u32,
    /// Caractéristiques totales : base de la classe + points répartis + équipement.
    pub caracteristiques: Caracteristiques,
}

/// Fiche complète du héros (c'est elle qui est sauvegardée).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Heros {
    pub nom: String,
    /// Nom de la classe (voir `data/classes.json`).
    pub classe: String,
    pub niveau: u32,
    /// Expérience accumulée vers le niveau suivant.
    pub experience: u32,
    /// Points de caractéristiques pas encore dépensés.
    #[serde(default)]
    pub points_carac: u32,
    /// Sorts accordés au héros (noms, voir `data/sorts.json`).
    #[serde(default)]
    pub sorts: Vec<String>,
    /// Points ajoutés par le joueur à chaque caractéristique.
    #[serde(default)]
    pub points_repartis: Caracteristiques,
    /// Objets non équipés.
    #[serde(default)]
    pub inventaire: Vec<Objet>,
    #[serde(default)]
    pub equipement: Equipement,
    /// Chemin de la carte actuelle du héros côté serveur (optionnel pour la
    /// compatibilité avec les anciennes sauvegardes).
    #[serde(default)]
    pub carte_chemin: String,
    /// Dernière position sauvegardée du héros sur sa carte (optionnel).
    #[serde(default)]
    pub pos_joueur: crate::Position,
}

impl Heros {
    /// Héros de départ : niveau 1, sans point dépensé, sans objet.
    pub fn par_defaut() -> Heros {
        Self::avec_classe(&classe_par_defaut().nom)
    }

    /// Héros d'une nouvelle partie : classe « Dev » dans la version
    /// développeur, classe par défaut pour les joueurs.
    pub fn nouveau_joueur() -> Heros {
        if cfg!(feature = "dev") {
            Self::avec_classe(CLASSE_DEV)
        } else {
            Self::par_defaut()
        }
    }

    /// Héros de départ pour une classe donnée (par nom). Si la classe est
    /// introuvable, on utilise la classe par défaut.
    pub fn avec_classe(nom: &str) -> Heros {
        let classe = charger_classes()
            .into_iter()
            .find(|c| c.nom == nom)
            .unwrap_or_else(classe_par_defaut);
        let mut heros = Heros {
            nom: "Héros".to_string(),
            classe: classe.nom,
            niveau: 1,
            experience: 0,
            points_carac: 0,
            sorts: Vec::new(),
            points_repartis: Caracteristiques::default(),
            inventaire: Vec::new(),
            equipement: Equipement::default(),
            carte_chemin: String::new(),
            pos_joueur: crate::Position::default(),
        };
        heros.completer_sorts();
        heros
    }

    /// Ajoute les sorts de la classe et les sorts communs manquants. La classe
    /// « Dev » reçoit tous les sorts du jeu.
    fn completer_sorts(&mut self) {
        let mut attendus = if self.classe == CLASSE_DEV {
            charger_sorts().into_iter().map(|s| s.nom).collect()
        } else {
            self.classe_donnees().sorts
        };
        attendus.extend(sorts_communs());
        for s in attendus {
            if !self.sorts.contains(&s) {
                self.sorts.push(s);
            }
        }
    }

    /// Données de la classe du héros (repli : classe par défaut).
    pub fn classe_donnees(&self) -> Classe {
        charger_classes()
            .into_iter()
            .find(|c| c.nom == self.classe)
            .unwrap_or_else(classe_par_defaut)
    }

    /// Expérience nécessaire pour passer au niveau suivant.
    pub fn experience_requise(niveau: u32) -> u32 {
        100 * niveau.max(1)
    }

    /// Calcule les statistiques de combat du héros.
    pub fn stats(&self) -> Stats {
        let classe = self.classe_donnees();
        let mut bonus = Bonus::default();
        for objet in self.equipement.liste() {
            bonus.cumuler(&objet.bonus);
        }

        let mut car = Caracteristiques {
            force: classe.force,
            agilite: classe.agilite,
            intelligence: classe.intelligence,
            chance: classe.chance,
            vitalite: classe.vitalite,
            sagesse: classe.sagesse,
        };
        for (c, ajoutes) in [
            (Caracteristique::Force, self.points_repartis.force),
            (Caracteristique::Agilite, self.points_repartis.agilite),
            (
                Caracteristique::Intelligence,
                self.points_repartis.intelligence,
            ),
            (Caracteristique::Chance, self.points_repartis.chance),
            (Caracteristique::Vitalite, self.points_repartis.vitalite),
            (Caracteristique::Sagesse, self.points_repartis.sagesse),
        ] {
            car.ajouter(c, ajoutes);
        }
        car.force = avec_signe(car.force, bonus.force);
        car.agilite = avec_signe(car.agilite, bonus.agilite);
        car.intelligence = avec_signe(car.intelligence, bonus.intelligence);
        car.chance = avec_signe(car.chance, bonus.chance);
        car.vitalite = avec_signe(car.vitalite, bonus.vitalite);
        car.sagesse = avec_signe(car.sagesse, bonus.sagesse);

        let pv_max = (classe.pv_max
            + self.niveau.saturating_sub(1) as i32 * PV_PAR_NIVEAU
            + (car.vitalite as i64 - classe.vitalite as i64) as i32 * PV_PAR_VITALITE
            + bonus.pv)
            .max(1);

        Stats {
            pv_max,
            pa: avec_signe(classe.pa, bonus.pa),
            pm: avec_signe(classe.pm, bonus.pm),
            po: avec_signe(classe.po, bonus.po),
            pi: classe.pi,
            caracteristiques: car,
        }
    }

    /// Gagne de l'expérience. Retourne le nombre de niveaux gagnés.
    /// Chaque niveau donne `POINTS_PAR_NIVEAU` points de caractéristiques.
    pub fn gagner_experience(&mut self, xp: u32) -> u32 {
        self.experience += xp;
        let mut gagnes = 0;
        while self.experience >= Heros::experience_requise(self.niveau) {
            self.experience -= Heros::experience_requise(self.niveau);
            self.niveau += 1;
            self.points_carac += POINTS_PAR_NIVEAU;
            gagnes += 1;
        }
        gagnes
    }

    /// Infobulle d'un sort avec les dégâts calculés pour ce héros.
    pub fn infobulle_sort(&self, sort: &crate::sort::Sort) -> crate::sort::InfobulleSort {
        let carac = self.stats().caracteristiques.get(sort.caracteristique);
        sort.infobulle(carac, self.niveau)
    }

    /// Équipe l'objet n° `index` du sac. S'il y avait déjà un objet au même
    /// emplacement, l'ancien retourne au sac. Retourne un message pour le joueur.
    pub fn equiper(&mut self, index: usize) -> Result<String, String> {
        let Some(objet) = self.inventaire.get(index).cloned() else {
            return Err("Aucun objet à ce numéro.".to_string());
        };
        let ancien = self
            .equipement
            .creneau(objet.emplacement)
            .replace(objet.clone());
        match ancien {
            Some(a) => {
                let ancien_nom = a.nom.clone();
                self.inventaire[index] = a;
                Ok(format!(
                    "{} équipé ({} retourne au sac).",
                    objet.nom, ancien_nom
                ))
            }
            None => {
                self.inventaire.remove(index);
                Ok(format!("{} équipé.", objet.nom))
            }
        }
    }

    /// Retire l'objet d'un emplacement et le remet dans le sac.
    pub fn retirer(&mut self, e: Emplacement) -> Result<String, String> {
        let Some(objet) = self.equipement.creneau(e).take() else {
            return Err(format!("Aucun objet équipé en {}.", e.nom()));
        };
        let nom = objet.nom.clone();
        self.inventaire.push(objet);
        Ok(format!("{} retiré et remis au sac.", nom))
    }

    /// Ajoute au sac les objets du butin (par nom, depuis le catalogue).
    /// Retourne les noms effectivement reçus.
    pub fn recevoir_butin(&mut self, noms: &[String], catalogue: &[Objet]) -> Vec<String> {
        let mut recus = Vec::new();
        for nom in noms {
            if let Some(objet) = catalogue.iter().find(|o| &o.nom == nom) {
                self.inventaire.push(objet.clone());
                recus.push(nom.clone());
            }
        }
        recus
    }

    /// Sauvegarde la fiche en JSON.
    pub fn sauvegarder(&self, chemin: &str) -> Result<(), String> {
        let json = serde_json::to_string_pretty(self)
            .map_err(|e| format!("Erreur de sérialisation : {}", e))?;
        fs::write(chemin, json).map_err(|e| format!("Erreur d'écriture : {}", e))
    }

    /// Charge une fiche depuis un fichier JSON.
    pub fn charger(chemin: &str) -> Result<Heros, String> {
        let json = fs::read_to_string(chemin).map_err(|e| format!("Erreur de lecture : {}", e))?;
        let mut heros: Heros = serde_json::from_str(&json)
            .map_err(|e| format!("Erreur de désérialisation : {}", e))?;
        heros.migrer();
        Ok(heros)
    }

    /// Met à niveau une fiche relue d'une sauvegarde.
    pub(crate) fn migrer(&mut self) {
        // Migration orthographique : ancienne valeur « Héro » -> « Héros ».
        if self.nom == "Héro" {
            self.nom = "Héros".to_string();
        }
        if self.classe == "Héro" {
            self.classe = "Héros".to_string();
        }
        // Une sauvegarde « Dev » redevient normale hors version développeur.
        if !cfg!(feature = "dev") && self.classe == CLASSE_DEV {
            self.classe = classe_par_defaut().nom;
            self.sorts.clear();
        }
        self.completer_sorts();
    }
}

// ============================================================
//  TESTS UNITAIRES
// ============================================================
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classe_dev_reservee_a_la_version_developpeur() {
        let h = Heros::avec_classe(CLASSE_DEV);
        if cfg!(feature = "dev") {
            assert!(charger_sorts().iter().all(|s| h.sorts.contains(&s.nom)));
        } else {
            assert_eq!(h.classe, Heros::par_defaut().classe);
            assert!(!h.sorts.contains(&"Blizzard".to_string()));
        }
    }

    fn objet(nom: &str, emplacement: Emplacement, bonus: Bonus) -> Objet {
        Objet {
            nom: nom.to_string(),
            emplacement,
            bonus,
        }
    }

    #[test]
    fn heros_de_depart() {
        let h = Heros::par_defaut();
        assert_eq!(h.niveau, 1);
        assert_eq!(h.experience, 0);
        assert_eq!(h.points_carac, 0);
        assert!(!h.sorts.is_empty());
        let s = h.stats();
        // Valeurs de la classe par défaut : 100 PV, 6 PA, 3 PM, 0 PO, 1 PI, 0 partout.
        assert_eq!(s.pv_max, 100);
        assert_eq!(s.pa, 6);
        assert_eq!(s.pm, 3);
        assert_eq!(s.po, 0);
        assert_eq!(s.pi, 1);
        assert_eq!(s.caracteristiques.intelligence, 0);
    }

    #[test]
    fn experience_fait_monter_de_niveau() {
        let mut h = Heros::par_defaut();
        assert_eq!(h.gagner_experience(60), 0);
        assert_eq!(h.niveau, 1);
        assert_eq!(h.experience, 60);
        // 60 + 40 = 100 : niveau 2, 5 points, 0 expérience restante.
        assert_eq!(h.gagner_experience(40), 1);
        assert_eq!(h.niveau, 2);
        assert_eq!(h.experience, 0);
        assert_eq!(h.points_carac, POINTS_PAR_NIVEAU);
    }

    #[test]
    fn plusieurs_niveaux_d_un_coup() {
        let mut h = Heros::par_defaut();
        // 100 (niv. 1 -> 2) + 200 (niv. 2 -> 3) + 50 restants.
        assert_eq!(h.gagner_experience(350), 2);
        assert_eq!(h.niveau, 3);
        assert_eq!(h.experience, 50);
        assert_eq!(h.points_carac, 2 * POINTS_PAR_NIVEAU);
    }

    #[test]
    fn niveau_augmente_les_pv() {
        let mut h = Heros::par_defaut();
        h.gagner_experience(100);
        assert_eq!(h.stats().pv_max, 100 + PV_PAR_NIVEAU);
    }

    #[test]
    fn vitalite_augmente_les_pv() {
        let mut h = Heros::par_defaut();
        h.points_repartis.ajouter(Caracteristique::Vitalite, 1);
        assert_eq!(h.stats().pv_max, 100 + PV_PAR_VITALITE);
    }

    #[test]
    fn equipement_ajoute_ses_bonus() {
        let mut h = Heros::par_defaut();
        h.inventaire.push(objet(
            "Bâton",
            Emplacement::ArmeD,
            Bonus {
                po: 1,
                intelligence: 2,
                pv: 5,
                ..Default::default()
            },
        ));
        h.equiper(0).unwrap();
        assert!(h.inventaire.is_empty());
        let s = h.stats();
        // 0 PO de base + 1 PO de l'objet.
        assert_eq!(s.po, 1);
        assert_eq!(s.pi, 1);
        assert_eq!(s.caracteristiques.intelligence, 2);
        assert_eq!(s.pv_max, 105);
    }

    #[test]
    fn equiper_remplace_et_rend_l_ancien_au_sac() {
        let mut h = Heros::par_defaut();
        h.inventaire
            .push(objet("Vieille épée", Emplacement::ArmeD, Bonus::default()));
        h.inventaire
            .push(objet("Lance", Emplacement::ArmeD, Bonus::default()));
        h.equiper(0).unwrap();
        assert_eq!(h.equipement.arme_d.as_ref().unwrap().nom, "Vieille épée");
        // Le sac ne contient plus que la Lance (index 0).
        assert_eq!(h.inventaire.len(), 1);
        h.equiper(0).unwrap();
        assert_eq!(h.equipement.arme_d.as_ref().unwrap().nom, "Lance");
        assert_eq!(h.inventaire.len(), 1);
        assert_eq!(h.inventaire[0].nom, "Vieille épée");
    }

    #[test]
    fn retirer_remet_au_sac() {
        let mut h = Heros::par_defaut();
        h.inventaire
            .push(objet("Cape", Emplacement::Torse, Bonus::default()));
        h.equiper(0).unwrap();
        assert!(h.retirer(Emplacement::Torse).is_ok());
        assert!(h.equipement.torse.is_none());
        assert_eq!(h.inventaire.len(), 1);
        // Retirer un emplacement vide : erreur claire.
        assert!(h.retirer(Emplacement::Torse).is_err());
    }

    #[test]
    fn butin_ajoute_seulement_les_objets_connus() {
        let mut h = Heros::par_defaut();
        let catalogue = vec![objet("Cape", Emplacement::Torse, Bonus::default())];
        let recus = h.recevoir_butin(
            &["Cape".to_string(), "Objet inconnu".to_string()],
            &catalogue,
        );
        assert_eq!(recus, vec!["Cape".to_string()]);
        assert_eq!(h.inventaire.len(), 1);
    }

    #[test]
    fn sauvegarde_et_chargement_carte_et_position() {
        let mut h = Heros::par_defaut();
        h.carte_chemin = "data/map_2.json".to_string();
        h.pos_joueur = crate::Position::nouveau(2, 3);
        let chemin = "test_sauvegarde_carte_pos.json";
        h.sauvegarder(chemin).unwrap();
        let relu = Heros::charger(chemin).unwrap();
        assert_eq!(relu.carte_chemin, "data/map_2.json");
        assert_eq!(relu.pos_joueur, crate::Position::nouveau(2, 3));
        let _ = fs::remove_file(chemin);
    }

    #[test]
    fn ancienne_sauvegarde_sans_carte_ni_position() {
        let valeur = serde_json::to_value(Heros::par_defaut()).unwrap();
        let mut objet = valeur.as_object().cloned().unwrap();
        objet.remove("carte_chemin");
        objet.remove("pos_joueur");
        let relu: Heros = serde_json::from_value(serde_json::Value::Object(objet)).unwrap();
        assert_eq!(relu.carte_chemin, "");
        assert_eq!(relu.pos_joueur, crate::Position::default());
    }

    #[test]
    fn sauvegarde_et_chargement() {
        let mut h = Heros::par_defaut();
        h.points_repartis.ajouter(Caracteristique::Chance, 1);
        h.gagner_experience(130);
        h.inventaire.push(objet(
            "Anneau",
            Emplacement::DoigtD,
            Bonus {
                pm: 1,
                ..Default::default()
            },
        ));
        h.equiper(0).unwrap();

        let chemin = "test_sauvegarde_heros.json";
        h.sauvegarder(chemin).unwrap();
        let relu = Heros::charger(chemin).unwrap();
        assert_eq!(h, relu);
        fs::remove_file(chemin).unwrap();
    }

    #[test]
    fn objets_livres_parsent() {
        let objets = crate::donnees::charger_objets();
        assert!(!objets.is_empty());
        assert!(objets.iter().any(|o| o.nom == "Bâton noueux"));
    }
}
