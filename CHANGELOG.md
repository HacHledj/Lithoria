# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.44.0] - 2027-01-02

### Added

- Reprise de position et de carte entre deux connexions côté serveur : la carte courante et la position du héros sont persistées par compte (champs optionnels `carte_chemin` et `pos_joueur` sur `Heros`, compatibles avec les anciennes sauvegardes).
- Repli sûr à la reconnexion si la carte sauvegardée est introuvable ou si la position est hors bornes / non praticable (carte et spawn par défaut).
- Sauvegarde à chaque changement de carte, en fin de déplacement et à la déconnexion.

## [0.43.6] - 2027-01-02

### Changed

- Dégrossissage de `src/rendu_frame.rs` (suite de l'audit 0.43.0), sans changement de comportement ni de logique métier.
- `src/rendu_frame_hud.rs` : l'affichage des écrans d'entrée (titre, connexion, serveurs) est sorti de `dessiner_hud`.
- `moteur3d.rs`, Options > Raccourcis et l'orchestration `mettre_a_jour_frame` / `dessiner_hud` / `traiter_redraw` sont inchangés.

## [0.43.5] - 2027-01-02

### Changed

- Découpage incrémental de `src/rendu_frame.rs` (suite de l'audit 0.43.0), sans changement de comportement ni de logique métier.
- `src/rendu_frame_reseau.rs` : `traiter_reseau` est sorti de `rendu_frame.rs`.
- `src/rendu_frame_monde.rs` : `dessiner_monde` est sorti de `rendu_frame.rs`.
- `moteur3d.rs`, Options > Raccourcis et `rendu_frame.rs` (orchestration `mettre_a_jour_frame` / `dessiner_hud` / `traiter_redraw`) sont inchangés.

## [0.43.4] - 2027-01-02

### Changed

- Découpage incrémental des grands panneaux restants de `src/rendu.rs` (suite de l'audit 0.43.0), sans changement de comportement ni de logique métier.
- `src/rendu_panneaux.rs` : `dessiner_panneau_fiche`, `dessiner_panneau_sorts`, `sort_par_nom`, `sorts_panneau_classe`, `sorts_panneau_communs`, `sorts_panneau_actifs`, `dessiner_panneau_inventaire`, `positions_slots_equipement` et `dessiner_module_chat` sont sortis de `rendu.rs`.
- `src/rendu_barres.rs` : `dessiner_module_barre_sorts` est sorti de `rendu.rs`.
- `moteur3d.rs` et Options > Raccourcis ne sont pas touchés ; `rendu_frame.rs` est inchangé.

## [0.43.3] - 2027-01-02

### Changed

- Découpage incrémental des gros fichiers de rendu (suite de l'audit 0.43.0), sans changement de comportement ni de logique métier.
- `src/rendu_infobulles.rs` : les infobulles (survol, sort, objet, différées et immédiates) sont sorties de `rendu.rs`. Le découpage de texte en lignes et le positionnement dans la fenêtre sont mutualisés dans deux helpers communs au lieu d'être dupliqués.
- `src/rendu_modules.rs` : les modules HUD génériques et de combat (`suivi_quetes`, `mini_carte`, `groupe`, `alterations`, `emotes`, `jauges_experience`, `vie_caracteristiques`, `ordre_combattants`, `fin_de_tour`, `panneau_generique`) sont sortis de `rendu.rs`.
- `moteur3d.rs` et Options > Raccourcis ne sont pas touchés.

## [0.43.2] - 2027-01-02

### Added

- Module `chemins` : répertoire de données utilisateur par système (`%APPDATA%\Lithoria` sous Windows, `$XDG_DATA_HOME/lithoria` ou `~/.local/share/lithoria` sous Linux, `~/Library/Application Support/Lithoria` sous macOS), surcharge possible par la variable d'environnement `LITHORIA_DATA_DIR`. Le dossier est créé automatiquement.
- Migration automatique des anciens fichiers présents dans le répertoire courant vers le nouveau répertoire de données ; lecture en repli de l'ancien fichier si la migration échoue.

### Changed

- `preferences.json`, `options.json`, `raccourcis.json`, `barre_sorts.json`, `fenetre.json` et le dossier des comptes (`comptes/`) ne dépendent plus du répertoire courant : ils sont lus et écrits dans le répertoire de données utilisateur.

## [0.43.1] - 2027-01-02

### Fixed

- Durcissement du HUD et des raccourcis (suite de l'audit 0.43.0).
- Le module `BarreSortsObjets2` est désormais toujours instancié par `ModulesHud::nouveau()` (ajout idempotent) : `get` et `get_mut` ne peuvent plus paniquer sur un module absent.
- `barre_slot` et `barre_slot_mut` vérifient explicitement les bornes (ligne et index) au lieu d'une indexation directe pouvant paniquer. Les accès hors bornes retournent `None` sans panic.
- Suppression des `expect`/`panic` gratuits dans les accès de modules et dans le helper de test du client.

## [0.43.0] - 2027-01-01

### Added

- Version Windows prête à jouer : `Jouer.bat` démarre le serveur puis le jeu, avec une notice `LISEZMOI.txt`.

## [0.42.1] - 2027-01-01

### Changed

- Feuille de route (`PLAN.md`) : limites connues, parties encore vides et chantiers restants.

## [0.42.0] - 2027-01-01

### Changed

- La connexion au compte se fait sur l'écran titre ; le serveur se choisit ensuite, puis « Jouer » fait entrer dans le monde.
- « Changer de personnage » et « Changer de serveur » ramènent à l'écran titre.

## [0.41.0] - 2027-01-01

### Added

- Les autres joueurs présents sur la même carte sont visibles, avec leur pseudo, et leurs déplacements sont animés. Un joueur en combat n'est ni vu ni voyant.

## [0.40.0] - 2027-01-01

### Added

- Comptes avec mot de passe : écran d'identification après le choix du serveur (créer un compte ou se connecter). Le mot de passe est enregistré haché (Argon2) dans le dossier `comptes/` du serveur.
- Chaque compte a son propre héros, sauvegardé sur le serveur. Le premier compte créé reprend la sauvegarde existante la plus avancée.
- Le monstre d'une carte est partagé : il disparaît pour les autres joueurs pendant un combat et jusqu'à sa réapparition.

### Changed

- Le jeu passe entièrement par le serveur : il faut le lancer avant de jouer. Quitter ou perdre la connexion ramène à l'écran-titre.
- « Changer de personnage » ramène à l'identification.
- Le client n'envoie le mot de passe qu'à un serveur situé sur la même machine, la connexion n'étant pas encore chiffrée.

### Removed

- Mode hors ligne et sauvegarde côté client.
- Ancien message « Mode JEU » hérité du prototype, remplacé par une consigne de placement.

### Fixed

- Le dernier message d'un combat n'est plus écrasé dans le Chat.

## [0.39.1] - 2027-01-01

### Fixed

- Équipement et caractéristiques ne se modifient plus qu'en exploration ou pendant le placement (verrouillés après « Prêt ») ; pendant le placement, le changement s'applique au combat en cours.
- Le client démarrait sur une autre carte que la carte de départ.
- La défaite n'est traitée qu'une fois le monstre arrivé à l'écran.
- En multijoueur, le sort choisi au clavier (barre rapide, Coup de Poing) est transmis au serveur, et le raccourci « Fin de tour » configuré fonctionne.
- La touche « 6 » d'un clavier AZERTY dézoomait au lieu de choisir le sort ; la touche « 0 » sélectionne l'emplacement 10.
- « Annuler » dans la fiche de caractéristiques remettait les points déjà validés à zéro.
- Fenêtre Options réduite sur les petits écrans ; surbrillance des lignes de raccourcis 4 à 6 et zones cliquables décalées (options, barre de sorts).
- Le texte ne peut plus disparaître par saturation de l'atlas de polices, ni le jeu planter sur une très grande carte.
- L'historique du chat reste limité à 200 messages en multijoueur.
- Serveur : limite sur la taille des messages reçus, des noms (20 caractères) et du chat (200), et délai d'envoi pour qu'un client figé ne bloque pas les autres.
- Tirage des cases de placement mieux réparti.

### Removed

- Restes du prototype : sélection de carte, carte de secours dessinée en dur et fonctions inutilisées.

### Changed

- Les fichiers de données sont lus une seule fois au lancement.

## [0.39.0] - 2027-01-01

### Added

- Version développeur (`cargo run --features dev`) : classe « Dev » avec tous les sorts du jeu et sauvegardes séparées (`sauvegarde_dev.json`).
- Un monstre vaincu réapparaît sur sa case après 30 secondes, dès que le héros n'est pas à côté.

### Changed

- Sans la feature `dev`, une nouvelle partie donne la classe « Héros » ; la classe « Dev » n'est plus accessible et une ancienne sauvegarde « Dev » redevient « Héros ».

## [0.38.3] - 2027-01-01

### Fixed

- Les coups critiques ne se déclenchaient jamais : chaque sort applique désormais sa chance de critique (5 %).
- L'infobulle des sorts affiche les dégâts de base puis, entre parenthèses, les dégâts calculés avec les caractéristiques et le niveau du héros (avant résistances de la cible). Le texte ne peut plus contredire les dégâts réels.

## [0.38.2] - 2027-01-01

### Fixed

- Connecté à un serveur, le jeu ne peut plus écraser la sauvegarde locale avec le héros du serveur (fin de combat, inventaire, caractéristiques). Le héros local revient à la déconnexion.
- Multijoueur : le sort choisi, l'équipement et les points de caractéristiques sont envoyés au serveur.
- Serveur : les monstres vaincus donnent de nouveau leur butin.
- Un sort ne peut plus être lancé derrière un obstacle qui bloque la ligne de vue.

## [0.38.1] - 2027-01-01

### Removed

- `bin/demo3d.rs`, `bin/moteur3d_test.rs` : prototypes du début du projet.
- `editeur.rs` : restes de l'ancien éditeur ; le chargement des cartes passe dans `cartes.rs`.
- `partie.rs` : ancienne copie du tour du monstre, coup de poing et débuffs jamais appelés.
- Autres fonctions inutilisées dans `moteur3d.rs`, `modules.rs`, `formes.rs`, `pathfinding.rs`, `personnage.rs`, `donnees.rs` et `client.rs`.
- `README.md`, `README.en.md` : mentions de l'éditeur et des prototypes.

## [0.38.0] - 2027-01-01

### Added

- `chargement.rs` : écran de chargement affiché dès l'ouverture de la fenêtre, pendant la préparation de la carte graphique.

## [0.37.1] - 2027-01-01

### Changed

- `moteur3d.rs` : démarrage nettement plus rapide ; Vulkan est essayé seul avant les autres API graphiques.

## [0.37.0] - 2027-01-01

### Added

- `fenetre.rs` : la taille de la fenêtre et son état agrandi sont conservés d'un lancement à l'autre (`fenetre.json`). Le premier lancement est agrandi.

### Fixed

- `main.rs` : plus de rectangle blanc pendant le chargement ; la fenêtre n'apparaît qu'une fois la première image dessinée.
- `modules.rs` : la place d'un module trop large pour une petite fenêtre est conservée dans les préférences après un redémarrage.

## [0.36.13] - 2027-01-01

### Fixed

- `moteur3d.rs` : le héros se tourne vers la case visée lorsqu'il lance un sort.
- `partie.rs`, `reseau.rs` : la case visée est enregistrée dans le combat et transmise aux clients connectés.

## [0.36.12] - 2027-01-01

### Fixed

- `ia.rs` : le monstre utilise tous ses PM lorsqu'il est décalé d'une ligne ou d'une colonne ; le dernier PM n'est plus perdu devant un pas en diagonale.

## [0.36.11] - 2027-01-01

### Fixed

- `mise_a_jour.rs` : la barre d'XP conserve sa position au démarrage ; les tailles de fenêtre périmées ou nulles envoyées par Windows sont ignorées.
- `modules.rs` : un module déplacé retrouve sa place après être passé par une fenêtre trop petite pour le contenir.

## [0.36.10] - 2027-01-01

### Fixed

- `serveur.rs` : le serveur recharge le héros depuis `sauvegarde_serveur.json` au démarrage au lieu de repartir avec un héros neuf.
- `serveur.rs` : une sauvegarde illisible empêche le démarrage au lieu d'être écrasée.
- `sim.rs` : un échec d'écriture de la sauvegarde est signalé dans la console au lieu d'être ignoré.
- `client.rs` : un test réseau ne dépend plus de la sauvegarde présente sur la machine.
- `.gitignore` : `sauvegarde_serveur.json` n'est plus proposé au versionnage.

## [0.36.9] - 2027-01-01

### Added

- `partie.rs` : `cases_placement_heros` et `cases_placement_monstre` stockées dans `Partie`, tirées aléatoirement à chaque combat (8 cases bleues + 8 cases rouges, pratiques en combat, dans un rayon de 10 PO autour du point de lancement), avec répartition équitable si moins de 16 cases disponibles.
- `reseau.rs` : propagation de `cases_placement_heros` et `cases_placement_monstre` dans `EtatCombatReseau`, `EtatSim::depuis` et `EtatSim::appliquer_sur`.

### Changed

- `partie.rs` : `cases_de_placement_heros` / `cases_de_placement_monstre` renvoient désormais les listes tirées (au lieu des carrés fixes Chebyshev <= 2).
- `partie.rs` : `placer_heros_aleatoire` et `placer_monstre_placement` utilisent le tirage aléatoire.

## [0.36.8] - 2027-01-01

### Fixed

- `partie.rs` : les zones de placement héros et monstre ne se chevauchent plus (la case du héros ne bascule plus du bleu au rouge au premier clic).
- `sim.rs` : le déclenchement local du combat est désactivé quand `autorite_locale` est faux (évite un placement résiduel en mode connecté).
- `reseau.rs` : réinitialisation de l'animation d'exploration lors de la réception d'un état de combat autoritaire.

## [0.36.7] - 2027-01-01

### Fixed

- `modules.rs` : `fin_glissement` n'enregistrait pas le déplacement magnétique (position snapée) : le drapeau `positionnee` n'était pas mis à `true`, ce qui faisait réinitialiser la position du module par défaut à la frame suivante et empêchait la sauvegarde après redémarrage.

## [0.36.6] - 2027-01-01

### Fixed

- `ia.rs` : le déplacement de l'IA du monstre ne tourne plus autour du héros (orbite). La sélection globale de la « meilleure case atteignable » (0.36.5) est remplacée par le suivi du chemin A* direct vers le héros, qui consomme les PM le long du plus court chemin. Le mob avance en ligne droite vers le héros sur chemin libre, façon Dofus.

### Added

- Test de non-régression : vérification qu'en ligne dégagée le mob avance en ligne droite (sans oscillation latérale).

## [0.36.5] - 2027-01-01

### Fixed

- `ia.rs` : le déplacement de l'IA du monstre n'est plus tronqué à 2 PM. Au lieu de suivre un seul chemin A* et de s'arrêter au premier pas trop cher (PM restants gaspillés), l'IA cherche désormais, parmi les cases atteignables avec son budget PM, celle qui rapproche le plus du héros, et s'y déplace via le chemin A* correspondant, en consommant ses PM de façon cohérente.

### Added

- Test de non-régression : `ia::tests::monstre_avec_plus_de_2_pm_avance_au_dela_de_2_cases` (un monstre avec plus de 2 PM avance au-delà de 2 cases vers le héros sur chemin libre).

## [0.36.4] - 2027-01-01

### Fixed

- `sim.rs` : suppression de la déduplication agressive par tour/texte (`chat_dernier_tour_combat`, `chat_dernier_texte_combat`) dans le chat de combat.
- `sim.rs` : déduplication uniquement par séquence (`message_seq` / `chat_dernier_seq`) ; chaque action ou refus pertinent (lancer de sort, coup de monstre, « Case inaccessible. ») incrémente `message_seq` via `set_message`.
- `sim.rs` : `SimState::appliquer` synchronise le chat de combat après chaque commande (même en cas de refus) ; `tick` synchronise en fin de pas.
- `sim.rs` : `synchroniser_chat_combat` n'empile un message que lorsque la séquence avance (pas de doublon sur les broadcasts identiques), tout en laissant deux actions identiques dans le même tour produire deux lignes.

### Added

- Tests de non-régression : `sim::tests::deux_boules_de_feu_meme_tour_deux_messages`, `sim::tests::deux_case_inaccessible_deux_messages`, `sim::tests::repetition_meme_message_seq_pas_de_doublon`.

### Removed

- `sim.rs`, `main.rs` : champs `chat_dernier_tour_combat` et `chat_dernier_texte_combat` de `SimState`.

## [0.36.3] - 2027-01-01

### Fixed

- `sim.rs` : déduplication du message de combat dans l'historique du chat (pas d'empilement en doublon du même message d'action du monstre à chaque frame/broadcast) ; ajout de `chat_dernier_tour_combat` et `chat_dernier_texte_combat`.
- `sim.rs` : l'IA du monstre et le compte à rebours de placement ne s'exécutent que si `autorite_locale` est vrai (désactivés côté client réseau).
- `reseau.rs` : `EtatCombatReseau` transporte désormais `message_seq` et `monstre_a_joue` ; `EtatSim::appliquer_sur` utilise la séquence serveur et l'état `monstre_a_joue` au lieu de préserver les valeurs locales.
- `main.rs` : `sim.autorite_locale` est recalculé selon `client.is_none()` à chaque frame.

### Added

- Test de non-régression : `sim::tests::tour_monstre_ne_produit_pas_de_spam_chat` (un tour de monstre ne produit pas de répétitions identiques en chaîne dans le chat).

### Notes

- Classe/profil : le serveur construit son `Heros` via `Heros::par_defaut()` (`serveur::sim_serveur_avec_persistance`) ; le client adopte le profil reçu dans `EtatSim.heros`. Comportement conservé côté serveur (aucune sélection explicite transmise par le client).

## [0.36.2] - 2027-01-01

### Removed

- `main.rs`, `saisie.rs`, `rendu_frame.rs`, `carte.rs`, `partie.rs` : suppression complète de l'ancien mode éditeur de carte (toggle `KeyCode::KeyE`, touches `Digit1`..`Digit4`, blocage du clic souris, curseur jaune, texte « E = éditeur », champs `mode_editeur` / `type_selectionne` / `cursor` sur `App`).
- `partie.rs` : le message d'aide par défaut ne mentionne plus « E = éditeur ».

## [0.36.1] - 2027-01-01

### Fixed

- `saisie.rs` : la touche Espace ne permettait pas de passer son tour en combat (exécution locale prématurée `self.sim.appliquer(Commande::FinDeTour)` avec `return` avant le bloc réseau). Suppression de ce bloc ; en présence du client, Espace envoie uniquement `Commande::FinDeTour` via `self.client.as_mut().envoyer_commande(...)` avec les gardes `Mode::Combat`, `!combat_termine` et `!chat_saisie_active`. Le raccourci « Fin de tour » est désactivé en mode réseau pour laisser le bloc réseau gérer l'envoi.
- `saisie.rs` : le `return;` du bloc de déconnexion et la mise à jour réseau restent propres et sans doublon.

### Added

- Test de non-régression serveur : `Commande::FinDeTour` fait passer le tour en combat (`camp_actif` passe de Joueur à Monstre).

## [0.36.0] - 2027-01-01

### Added

- Architecture Always-Online pure : suppression de `Mode::Multijoueur` et du mode solo ; le serveur (`SimState`) est l'unique source de vérité, le client n'appelle plus `self.sim.appliquer(...)` pour la gameplay (tout passe par `client.envoyer_commande(...)`).
- Écran d'entrée : `Ecran::Titre`, `Ecran::Serveurs`, `Ecran::EnJeu` (titre LITHORIA, bouton Jouer, liste des serveurs dont « Serveur local — 127.0.0.1:7878 », connexion/reconnexion, retour).
- `EtatSim::appliquer_sur` met désormais à jour `sim.mode` depuis le serveur.
- Tests : déplacement en exploration au-delà de 3 cases (jusqu'à l'arrivée via `tick()`), y compris après `EtatSim::appliquer_sur` ; transition d'écran (Titre → Serveurs → EnJeu / déconnexion).

### Changed

- `rendu_frame.rs`, `saisie.rs`, `main.rs` : suppression des branches dupliquées `if mode == Mode::Multijoueur` ; la saisie et le rendu lisent directement `self.sim` hydraté par `EtatSim::appliquer_sur`.
- Correction du blocage du déplacement à 3 cases en exploration (aucune garde de combat/placement ne tronque le chemin).

## [0.35.0] - 2027-01-01

### Added

- Purge complète des résidus de l'ancien prototype multijoueur PvP (aucune trace restante dans `src/`).
- `SimState::appliquer_deplacement` gère désormais la phase de placement en `Mode::Combat` : un `Commande::Deplacer(pos)` sur une case de placement valide repositionne le héros (utilisé par le serveur en multijoueur).
- Tests : changement de position en phase de placement via le serveur, lancement d'un sort au clic gauche en combat multijoueur, préservation de `monstre_visuel` interpolé dans `EtatSim::appliquer_sur`.

### Changed

- `saisie.rs` : en `Mode::Multijoueur`, le clic gauche est aligné sur le mode local (placement valide -> `Deplacer`, sort sélectionné sur case valide -> `LancerSort`, sinon `Deplacer`) ; le clic droit ne lance plus de sort.
- `saisie.rs` : les boutons du module `FinDeTour` envoient `Commande::FinDeTour` au serveur via `self.client` en `Mode::Multijoueur`.
- `reseau.rs` : `EtatSim::appliquer_sur` utilise `self.monstre_visuel` (position interpolée serveur) au lieu d'une affectation en dur, pour une animation fluide du monstre.

## [0.34.0] - 2027-01-01

### Added

- `EtatCombatReseau` transporte désormais l'état de combat complet consommé par le rendu et le HUD : budget PA/PM sauvegardé du héros, positions et zones de placement de départ, bonus de portée (+PO) et sort courant.
- `EtatSim::appliquer_sur` projette `EtatSim.combat` dans `SimState.partie` (positions, PV, PA/PM/PO, phase de placement, tour actif, message, sort) et le monstre, en `Mode::Multijoueur`, sans changer le mode.
- Affichage en `Mode::Multijoueur` : cases de placement, timeline, cibles de sorts et modules de combat suivent `EtatSim.combat` ; actions locales non autorisées hors phase ou hors tour sont masquées/désactivées.

### Changed

- `rendu_frame.rs` : modules `OrdreCombattants` et `FinDeTour` et surbrillance des cases actives sont traités comme combat quand `EtatSim.combat` est présent en `Mode::Multijoueur`.

## [0.33.0] - 2027-01-01

### Added

- `EtatSim` transporte désormais `carte_chemin`, `hero_visuel`, `monstre_pos` et `monstre_visuel` : le client connecté affiche le monstre (case en exploration, position interpolée en combat), les sorties de la carte reçue et le suivi fluide du héros sans téléportation case par case.
- `EtatSim::appliquer_sur(&mut SimState)` : report de l'état autoritaire (carte, chemin de carte, position, position visuelle interpolée, monstre exploration/combat) dans le `SimState` local du client connecté.
- Déconnexion serveur explicite en `Mode::Multijoueur` : panneau « CONNEXION AU SERVEUR PERDUE » avec la raison, `R` pour se reconnecter au serveur local, `Échap` pour revenir en mode local (plus de repli solo silencieux).
- `PLAN.md` restructuré : une seule section « Étape 5 », formulations macroquad obsolètes retirées (moteur `wgpu` + `winit`), section « Liste d'attente (UI d'entrée & visibilité) » avec l'écran-titre et la liste des serveurs.

### Changed

- `main.rs` : la synchronisation multijoueur passe par `EtatSim::appliquer_sur` ; le rendu du monstre en `Mode::Multijoueur` utilise l'état reçu du serveur (plus de monstre invisible).
- `rendu_frame.rs` : la déconnexion n'efface plus la connexion au profit du mode exploration local ; elle affiche un état explicite et attend `R` ou `Échap`.
- `reseau` : `MessageServeur` et `EtatSim` n'exigent plus `Eq` (présence de coordonnées visuelles `f32`).

## [0.32.0] - 2027-01-01

### Added

- `SimState::verifier_sortie` : si le héros est sur une sortie en exploration (hors animation), la simulation charge la carte de destination et met à jour `carte`, `carte_chemin`, `pos_joueur`, `pos_spawn` et `monstre_pos`.
- `SimState::tick` appelle `verifier_sortie` en fin de pas en `Mode::Exploration` : le serveur change de carte et diffuse le nouvel `EtatSim` comme le client local.
- `PersistanceFichier` configurable : `PersistanceFichier::nouveau(chemin)` et `chemin()` ; `Default` écrit toujours `sauvegarde.json`.
- `serveur::CHEMIN_SAUVEGARDE_SERVEUR` (`sauvegarde_serveur.json`), `serveur::sim_serveur_avec_persistance` et `serveur::servir_avec_sim` : le serveur utilise une persistance disque dédiée, les tests utilisent `PersistanceMemoire`.

### Changed

- `main.rs` : l'interface ne décide plus du changement de carte sur sortie ; elle synchronise seulement `carte_chemin` et `index_carte` avec `SimState`. En `Mode::Multijoueur`, le client affiche uniquement la carte et la position reçues dans `EtatSim`.
- `carte.rs` : suppression de `App::changer_carte` et `App::verifier_sortie`, remplacés par `SimState::verifier_sortie`.
- `SimState` porte le champ `carte_chemin` (chemin de la carte actuelle, mis à jour sur une sortie).

## [0.31.0] - 2027-01-01

### Added

- `SimState::nouveau(heros, carte, persistance)` : état de jeu neuf en exploration (héros, carte, monstre sur sa case de spawn), utilisé par le serveur et les tests.
- `EtatSim` et `EtatCombatReseau` dans `reseau` : instantané autoritaire et sérialisable de `SimState` (mode, carte, position, héros, message, état de combat) renvoyé par le serveur.
- `SimState::tick` avance désormais les animations de déplacement (exploration et combat), les rencontres de monstre et la fin de tour reportée : le client et le serveur partagent la même logique headless.
- `MessageClient::Commande(Commande)` et `MessageServeur::Etat(Box<EtatSim>)` : le client envoie directement des `Commande` au serveur, qui renvoie l'état autoritaire.
- `ClientReseau::envoyer_commande` remplace `envoyer(Action)` ; le client se connecte automatiquement au serveur local `127.0.0.1:7878` au démarrage s'il est disponible.
- `ADRESSE_LOCALE` dans `reseau` (adresse par défaut partagée avec `serveur::ADRESSE_DEFAUT`).

### Changed

- `serveur` : le serveur instancie et pilote un `SimState` (carte de départ, héros par défaut, `PersistanceMemoire`) ; un fil de simulation appelle `tick` et `mettre_a_jour_fin_combat` puis diffuse `EtatSim` à tous les clients ; les `Commande` sont appliquées via `SimState::appliquer` et les refus renvoyés au seul demandeur.
- `client` : affiche l'état autoritaire reçu (mode, position, héros, combat, refus) et transmet les commandes de déplacement, de sort et de fin de tour.
- `main.rs` : la boucle d'animation est retirée du client au profit de `SimState::tick` ; le client ne garde que le changement de carte sur une sortie et la synchronisation de l'affichage avec l'état serveur.
- `Grille`, `Sortie`, `Mode`, `Camp` : derives `PartialEq`/`Eq` et/ou `Serialize`/`Deserialize` nécessaires à l'instantané réseau.
- `PersistanceHeros` exige `Send` pour être détenu dans le `SimState` partagé du serveur.

### Removed

- Ancien prototype PvP à 2 joueurs : `reseau::Salon`, `Regles`, `Action` (dont `Action::Revanche`), `Combattant`, `EtatPartie` et leurs règles dupliquées ; il n'y a plus qu'un seul moteur de règles (`SimState`).

## [0.30.0] - 2027-01-01

### Added

- `Commande::LancerSort(Position)` dans `sim` : le lancement de sort passe par `SimState::appliquer` (validation du mode, de la phase de placement, du tour, de la carte, des PA et de la portée ; interruption propre de l'animation de déplacement ; appel à `Partie::lancer_sort`).
- `Action::vers_commande()` dans `reseau` : conversion des actions réseau (`Deplacer`, `Sort`, `FinDeTour`) en `Commande` partagée.
- `Salon::appliquer_commande(id, commande)` : le serveur traite les commandes entrantes avec le type `Commande` partagé (via `reseau.rs`).

### Changed

- `saisie.rs` : le clic de lancement de sort passe par `SimState::appliquer(Commande::LancerSort(pos))` ; les refus des commandes (`Deplacer`, `LancerSort`, `FinDeTour`) ne sont plus ignorés et sont journalisés.
- `main.rs` : la fin de tour reportée après une animation est appliquée une seule fois, après la fin du déplacement (plus de remise à zéro silencieuse du drapeau).

## [0.29.0] - 2027-01-01

### Added

- `Commande` : enum sérialisable (`Deplacer(Position)`, `FinDeTour`) dans `sim`, réexporté par la bibliothèque.
- `SimState::appliquer(&mut self, commande: Commande) -> Result<(), String>` : logique de déplacement (exploration et combat) et de fin de tour (validation de la phase de placement, passage de main, report si une animation est en cours) extraite de `saisie.rs`.

### Changed

- `saisie.rs` et `main.rs` : les clics de déplacement, le bouton et le raccourci de fin de tour, ainsi que le report de fin de tour après animation passent par `SimState::appliquer(Commande::...)` au lieu de modifier directement l'état. `LancerSort`, le rendu 3D et le protocole réseau ne changent pas.

## [0.28.0] - 2027-01-01

### Added

- `PersistanceHeros` : trait de sauvegarde du héros (`sauvegarder(&self, heros: &Heros) -> Result<(), String>`) avec deux implémentations : `PersistanceFichier` (écrit `sauvegarde.json` via `CHEMIN_SAUVEGARDE`) et `PersistanceMemoire` (adaptateur mémoire/no-op pour les tests et le serveur).
- Champ `persistance: Box<dyn PersistanceHeros>` dans `SimState`, injecté par le client (`PersistanceFichier`).

### Changed

- `SimState::mettre_a_jour_fin_combat()` appelle `self.persistance.sauvegarder(&self.heros)` au lieu d'écrire directement le fichier ; `SimState` ne connaît plus le chemin disque.

## [0.27.0] - 2027-01-01

### Added

- Features Cargo `client` et `server` (activées par défaut) : `moteur3d` et `modules` sont compilés uniquement avec `client` ; wgpu, winit, bytemuck, glam, pollster et fontdue deviennent des dépendances optionnelles. Le cœur headless (`sim`, `serveur`, `reseau`, `partie`, `ia`, `client`) reste compilable sans wgpu/winit via `cargo build --no-default-features --features server`. Les binaires déclarent leurs `required-features` (`mon-jeu-dragon`, `demo3d`, `moteur3d_test` : `client` ; `serveur` : `server`).

## [0.26.1] - 2026-12-31

### Fixed

- Options > Raccourcis : la hauteur totale du contenu inclut désormais les lignes vides de séparation réellement dessinées dans la catégorie « Barre de raccourcis rapide » (4 séparateurs) et l'espacement de la catégorie « Jeu » est corrigé ; le défilement permet d'atteindre la dernière ligne (Emplacement 6.12) sans rognage. Le calcul se fait à partir des lignes/catégories réellement rendues, sans constante magique.
- `SimState` : vérification du drapeau `combat_retourne` (remis à zéro dans `mettre_a_jour_fin_combat()` et `retour_spawn_apres_mort()`, pas de double déclenchement) ; `Moteur3D` et `dessiner_modele_dev_anime` ne dépendent pas de `SimState`.

## [0.26.0] - 2026-12-31

### Changed

- Extraction headless de `SimState` dans `lib.rs` (module `sim`), déplaçant `partie`, `heros`, `carte`, `pos_joueur`, `monstre_pos`, `mode` et le chat, avec `SimState::tick(dt)` et `SimState::mettre_a_jour_fin_combat()` ; les champs sont désormais accessibles via `App.sim`.
- `Mode`, `CanalChat`, `MessageChat` et `CANAUX_CHAT` sont désormais définis dans la bibliothèque (`sim`) et réexportés.

## [0.25.0] - 2026-12-31

### Changed

- Options > Général > Jeu : `rotation_camera_active` est désormais à `true` par défaut (struct `OptionsGenerales` et réinitialisation).
- Options > Général > Jeu : la sensibilité du zoom et la sensibilité de la rotation sont réglées par curseur (0,5 à 2,0) au lieu d'un sélecteur cyclique ; la valeur est affichée à côté du curseur.

### Fixed

- Options > Raccourcis : correction du défilement, la hauteur totale du contenu est recalculée correctement et la borne maximale du défilement permet d'atteindre le bas (raccourcis de zoom inclus).

### Changed

- Options > Raccourcis : les raccourcis de zoom sont déplacés dans la catégorie « Options ».

## [0.24.0] - 2026-12-31

### Added

- Options générales : champs pour le zoom à la molette (activation, sensibilité) et la rotation de caméra (activation, clic droit maintenu, sensibilité, inversion), avec persistance dans `options.json` et section dans la fenêtre Options (catégorie Jeu).
- Rotation de caméra basique par glisser du clic droit maintenu, contrôlée par les options.
- Bouton de réinitialisation des options caméra/zoom.

## [0.23.0] - 2026-12-31

### Added

- Rendu 3D : méthode `Moteur3D::dessiner_modele_dev_anime` avec animation procédurale (bob vertical, balancier des jambes et oscillation des bras), yaw piloté par le déplacement.

### Changed

- Rendu 3D : `dessiner_modele_dev` (statique) conservé ; `dessiner_modele_dev_anime` utilisé dans `rendre_frame`.

## [0.22.0] - 2026-12-31

### Added

- Rendu 3D : nouvelle méthode `Moteur3D::dessiner_boite_matrice` acceptant une matrice modèle complète (translation + rotation + échelle).

### Changed

- Rendu 3D : `dessiner_cube` devient un wrapper de `dessiner_boite_matrice`.
- Rendu 3D : `dessiner_modele_dev` est reconstruit pièce par pièce via `Mat4` (translation, yaw, offset local, échelle), sans rotation manuelle des décalages.

## [0.21.0] - 2026-12-31

### Changed

- Rendu 3D : le modèle dédié de la classe Dev devient une silhouette orientée selon `yaw` (casque, torse, épaulières, bras, ceinture, jambes, bottes), avec contacts au sol corrigés, palette plus riche et détails de silhouette.

## [0.20.3] - 2026-12-31

### Changed

- Rendu 3D : le pavé vert générique du héros (classe Dev) est remplacé par un modèle 3D dédié composé de cubes (corps, tête, jambes, bras) dessiné via Moteur3D.

## [0.20.2] - 2026-12-31

### Fixed

- Redimensionnement de la fenêtre : la deuxième barre de sorts est désormais repositionnée comme les autres modules (ancrage à droite du module Vie, alignement des bas), au lieu de rester à son ancienne position.

## [0.20.1] - 2026-12-31

### Changed

- Micro Menu : refonte visuelle des boutons carrés (fond biseauté, bordure dorée, icônes détaillées en double ton, ombre portée, coins dorés au survol) et amélioration du badge de notification (affichage jusqu'à « 99+ »).

## [0.20.0] - 2026-12-31

### Changed

- Micro Menu : les boutons texte sont remplacés par des boutons carrés au style épuré (fond ardoise sombre, bordure subtile, icônes minimalistes dorées/ivoire, sans texte, libellé en infobulle au survol), avec support de badge de notification.

## [0.19.2] - 2026-12-31

### Changed

- Marge de 5 px en haut et a droite du bord de la fenetre pour le bouton Menu Principal et le bouton + / - (au lieu de 10 px).

## [0.19.1] - 2026-12-31

### Fixed

- Alignement du haut des boutons fixes des modules avec le nouveau bouton carré (passage de y = 8 a y = 10), pour que tous les boutons du haut a droite partagent la meme ligne.

## [0.19.0] - 2026-12-31

### Added

- Bouton carré entre le bouton « Menu Principal » et la liste des boutons des modules, en haut à droite : il affiche « + » ou « - » et permet d'afficher ou de masquer tous les boutons qui affichent les modules.

## [0.18.4] - 2026-12-31

### Fixed

- `raccourcis.json` : le fichier écrit (6 barres + 6 raccourcis spéciaux, 78 valeurs) est désormais relu avec le même format ; les raccourcis personnalisés des barres 4 à 6 sont conservés et ne sont plus écrasés par les valeurs par défaut, et les raccourcis spéciaux ne sont plus confondus avec les emplacements de la barre 4.
- `barre_sorts.json` : les 6 barres (72 emplacements) sont désormais toutes rechargées au démarrage, y compris les 3 lignes de la deuxième barre de sorts, qui n'étaient jamais restaurées.

### Changed

- Ajout de tests de round-trip pour la sérialisation/désérialisation de `raccourcis.json` et `barre_sorts.json`.

## [0.18.3] - 2026-12-30

### Fixed

- Barre de sorts : le glisser-déposer d'un sort ne démarre plus qu'avec le clic gauche maintenu (le clic droit ne déclenche plus de glisser-déposer).
- Barre de sorts : déposer un sort sur un emplacement vide de la même barre le déplace désormais (la source est vidée) au lieu de le dupliquer ; déposer sur un emplacement occupé échange les deux sorts.

## [0.18.2] - 2026-12-30

### Fixed

- La deuxième barre de sorts se place désormais par défaut à droite du module Vie (au lieu d'être centrée), comme la première barre se place à gauche.

## [0.18.1] - 2026-12-30

### Fixed

- La deuxième barre de sorts est désormais un module HUD distinct (BarreSortsObjets2) et non des lignes supplémentaires dans la première barre, activable/désactivable via le menu d'options de la première barre.

## [0.18.0] - 2026-12-30

### Added

- Deuxième barre de sorts activable/désactivable via le menu d'options du module Barre de sorts (engrenage), avec les emplacements 4.1 à 6.12 et leurs champs de raccourcis dans Options > Raccourcis > « Barre de raccourcis rapide », sans raccourci par défaut.

## [0.17.136] - 2026-12-30

### Fixed

- Curseur de redimensionnement : ne change plus en flèche de redimensionnement lors du survol des bords d'une fenêtre en arrière-plan quand une fenêtre ou un module est au premier plan (même correction que pour les infobulles et la surbrillance).

## [0.17.135] - 2026-12-30

### Fixed

- Module Fin de tour : infobulle au survol du bouton principal ("Terminer le tour" / "Se déclarer prêt").

## [0.17.134] - 2026-12-30

### Fixed

- Module Fin de tour : infobulle au survol de chacun des 6 petits boutons (abandon, ping, ping permanent, spectateur, blocage, accès groupe).

## [0.17.133] - 2026-12-30

### Fixed

- Combat : les flèches ne déplacent plus le personnage (déplacement uniquement au clic).
- Zoom à la molette ignoré si Ctrl, Maj ou Alt est maintenu.
- Surbrillance des boutons en arrière-plan désactivée quand une fenêtre ou un module est au premier plan.
- Barre de défilement : (déjà corrigé) clic page / glissement sans saut.

### Added

- Entrée focus l'input du chat s'il n'est pas actif ; envoi conservé et focus conservé après envoi ; envoi bloqué si message vide.
- Module Fin de tour : 6 petits boutons carrés 20x20 (abandon, ping, ping permanent, spectateur, blocage, accès groupe).
- Options : raccourcis de zoom avant/arrière ajoutés (catégorie Divers).

## [0.17.132] - 2026-12-30

### Fixed

- Barre de defilement : le clic sur la barre ne force plus la souris en haut de la barre ; le clic sur la piste fait defiler d une page.
- Barre de defilement : le glissement conserve le point de saisie, la barre ne se centre plus sur la souris.

## [0.17.131] - 2026-12-30

### Fixed

- Echap ferme desormais le Menu principal et la fenetre Options.
- Suppression de la fermeture du Menu principal et des Options par clic en dehors (fermeture uniquement par la touche Echap).
- Bouton Fermer de la fenetre Options desormais cliquable quel que soit le defilement.
- Clic sur la barre de defilement : la position n est plus centree sur la souris.
- La phase de placement en combat replace desormais le personnage aleatoirement au debut (mise a jour de la position et du visuel).
- Les infobulles ne se declenchent plus pour les boutons situes derriere une fenetre ou un module UI au premier plan.
- Suppression du deplacement du heros a l aide des fleches (deplacement uniquement au clic).

## [0.17.130] - 2026-12-30

### Changed

- Audit post-decoupage : formatage (cargo fmt) de `saisie.rs` (fonctions extraites et bloc de deplacement) ; verification clippy (0 avertissement) et tests (129 reussis).

## [0.17.129] - 2026-12-30

### Changed

- Decoupage de `traiter_clavier_jeu` en `traiter_clavier_modules`, `traiter_clavier_jeu` et `traiter_clavier_deplacement` avec dispatcher (`traiter_clavier_jeu_dispatcher`), conversion des `return;` en `return true;` dans les helpers et court-circuit dans le dispatcher.

## [0.17.128] - 2026-12-30

### Changed

- Audit complet et détaillé : clippy sans avertissement, panics défensifs de `ModulesHud::get`/`get_mut` remplacés par `.expect` avec message explicite.
- Découpage de `dessiner_hud` : extraction des modules MicroMenu, SuiviQuetes, MiniCarte, Emotes, Groupe, Alterations, JaugesExperiences, VieCaracteristiques, OrdreCombattants, FinDeTour et panneaux génériques en méthodes dédiées (`dessiner_module_*`).
- Découpage de `traiter_clic_moteur` en `traiter_clic_modules`, `traiter_clic_jeu` et `traiter_clic_deplacement` (dispatcher).
- Réduction du nombre d'arguments des méthodes extraites (regroupement en tuples typés) et suppression de l'emprunt inutile.

## [0.17.127] - 2026-12-30

### Changed

- Découpage de `dessiner_hud` : extraction du rendu du module Chat en méthode dédiée (`dessiner_module_chat`).
- Découpage de `dessiner_hud` : extraction du rendu du module Barre de sorts/objets en méthode dédiée (`dessiner_module_barre_sorts`).
- Gestion d'erreurs : remplacement des `.unwrap()` restants de `main.rs` (EventLoop) par des messages explicites.

## [0.17.126] - 2026-12-30

### Changed

- Decoupage de `traiter_redraw` en `mettre_a_jour_frame`, `dessiner_hud`, `dessiner_monde`.
- Decoupage de `traiter_clic_souris_presse` en sous-fonctions par responsabilite.
- Decoupage de `traiter_clavier_presse` en sous-fonctions par responsabilite.
- Remplacement des `.unwrap()` de `moteur3d.rs` et `serveur.rs` par des messages explicites / recuperation de mutex empoisonnes.

## [0.17.125] - 2026-12-30

### Changed

- Formatage du code avec `cargo fmt` après le découpage de `main.rs`.

## [0.17.124] - 2026-12-30

### Changed

- Découpage de `main.rs` : extraction de la boucle `window_event` en sous-modules `mise_a_jour.rs`, `saisie.rs` et `rendu_frame.rs`.
- Correction des 13 avertissements clippy résiduels (types complexes factorisés, nombre d'arguments réduit, indexation remplacée par `iter_mut`/`enumerate`, copies de tranches via `clone_from_slice`).
- Remplacement des `.unwrap()`/`.expect()` de production (création de fenêtre, modules inconnus, `champ_carac`, `arr[i]`) par une gestion d'erreur explicite.

## [0.17.123] - 2026-12-30

### Changed

- Application des recommandations de l'audit : `barre_sorts.json`, `raccourcis.json` et `debug_log.txt` ajoutés au `.gitignore`.
- Formatage du code avec `cargo fmt` (tout le dépôt).
- Correction des avertissements clippy les plus simples (conditions imbriquées fusionnées, clones inutiles).
- Découpage de `main.rs` : extraction des méthodes de rendu (`rendu.rs`), des raccourcis (`raccourcis.rs`) et de la gestion des cartes (`carte.rs`).

## [0.17.122] - 2026-12-30

### Fixed

- Options : application de la même méthode de défilement que le chat (barre de défilement maintenable par glisser-déposer, découpe du contenu par scissor) pour que le contenu ne dépasse pas avant de disparaître et que la barre puisse être maintenue.

## [0.17.121] - 2026-12-30

### Fixed

- Options > Raccourcis : la désélection valide désormais le champ actif (correction du blur global qui effaçait le champ avant validation) ; bascule entre champs sans perdre la saisie ; Backspace efface le champ ; la touche Espace fonctionne en combat pour les raccourcis enregistrés sous « Espace ».

## [0.17.120] - 2026-12-30

### Changed

- Options > Raccourcis : la saisie se fait par pression d'une touche (plus de mots), Espace affiche « Espace », la désélection valide, et ajout de deux boutons carrés (réinitialiser par défaut / supprimer) avec infobulle.

## [0.17.119] - 2026-12-30

### Added

- Module Vie : infobulle au survol de la vie (cœur et PV) affichant « Points de vie : X / Y ».

## [0.17.118] - 2026-12-30

### Changed

- Toutes les infobulles sont désormais dessinées en dernier (file différée), pour qu'elles passent au-dessus de tous les modules et superpositions (Vie, expérience, etc.).

## [0.17.117] - 2026-12-30

### Fixed

- Fiche Caractéristiques : les infobulles des boutons MIN, -1, +1 et MAX sont désormais dessinées après la boucle des lignes, pour ne plus être masquées par les lignes suivantes.

## [0.17.116] - 2026-12-30

### Fixed

- Module Emotes : l'infobulle au survol s'affiche désormais au-dessus des boutons d'emote (dessinée après la boucle des boutons).

## [0.17.115] - 2026-12-30

### Changed

- Module Emotes : suppression des libellés sous les emotes ; une infobulle au survol affiche désormais le nom de l'emote.

## [0.17.114] - 2026-12-30

### Changed

- Espacement entre les emotes réduit à la valeur de la marge (6 px).

### Added

- Infobulles au survol des badges du module Vie (PA, PM, PI, PO).
- Infobulle au survol de la barre d'expérience (module Expériences).
- Surbrillance des cases vides de la barre de sorts au survol de la souris.
- Infobulles au survol des boutons de canaux du chat.
- Infobulles au survol des boutons MIN, -1, +1 et MAX de la Fiche Caractéristiques.
- Infobulle au survol de la barre d'expérience dans la Fiche Caractéristiques.

## [0.17.113] - 2026-12-30

### Changed

- Position par défaut de la barre de sorts : elle se place désormais à gauche du module Vie (au lieu de la droite).

## [0.17.112] - 2026-12-30

### Fixed

- En combat, les raccourcis (sélection de sorts, déplacement, fin de tour) restent actifs même si un panneau est ouvert.

## [0.17.111] - 2026-12-30

### Added

- Perte de focus (blur) de tout champ de saisie de texte lors d'un clic en dehors de ce champ : le curseur disparaît et les frappes clavier ne sont plus capturées.

## [0.17.110] - 2026-12-30

### Added

- Bord de la couleur de la surbrillance autour des champs de saisie de texte lorsqu'ils ont le focus (chat, Fiche Caractéristiques, raccourcis dans Options).

## [0.17.109] - 2026-12-30

### Changed

- Couleur de focus des champs de saisie de texte : la 3e couleur est maintenant plus foncée que la couleur de base, pour mieux distinguer l'état focus.

## [0.17.108] - 2026-12-30

### Changed

- Couleur de focus des champs de saisie de texte : une 3e couleur stable (distincte de la couleur de base et de la couleur au survol) indique que le champ est actif et que l'on peut y écrire. Cette couleur ne clignote plus en synchronisation avec le curseur `|`, qui clignote seul.

## [0.17.107] - 2026-12-30

### Added

- Clignotement du curseur de saisie (`|`) dans tous les champs de texte (chat, Fiche Caractéristiques, raccourcis dans Options).
- Curseurs de saisie ajoutés dans les champs de la Fiche Caractéristiques et des raccourcis (Options), qui n'en avaient pas.
- 3e changement de couleur des champs de saisie de texte lorsqu'un champ a le focus avec le curseur qui clignote.

## [0.17.106] - 2026-12-30

### Added

- Infobulles au survol des boutons fixes en haut à droite (Micro menu, Expériences, et les autres modules) et du bouton Menu Principal.

## [0.17.105] - 2026-12-30

### Fixed

- Fiche Caractéristiques : les boutons MIN, -1, +1, MAX, Réinitialiser et Valider réagissent sur toute leur surface (décalage vertical de 8 px corrigé, barre réduite prise en compte).
- Fiche Caractéristiques : saisie des chiffres par le texte du clavier (toutes dispositions et pavé numérique).
- Champs de saisie (Options, Fiche Caractéristiques) : le chat ne garde plus le focus quand il est masqué ou quand la fenêtre Options ou le Menu Principal est ouvert, ce qui bloquait la saisie dans certains champs.
- Le focus d'un champ de la fiche est relâché quand la fenêtre Options est ouverte.

## [0.17.104] - 2026-12-30

### Added

- Surbrillance au survol des boutons fixes en haut à droite (Micro menu, Expériences, etc.) et du bouton Menu Principal, ainsi que des boutons de son menu.
- Surbrillance au survol des onglets et des sorts du panneau Sorts, des emplacements de l'Inventaire, des boutons d'options et de fermeture des modules, des entrées du menu d'options des modules et des boutons de la fenêtre Options.
- Surbrillance au survol des boutons MIN, -1, +1, MAX, Réinitialiser et Valider de la Fiche Caractéristiques.
- Surbrillance au survol de tous les champs de saisie de texte (chat, caractéristiques, raccourcis dans Options).

### Changed

- Boutons du module Emotes : taille 20 x 20 px, libellé centré en dessous, surbrillance au survol.
- Panneau Sorts : marges uniformes de 24 px à gauche et à droite ; onglets et entrées alignés sur cette marge.

## [0.17.103] - 2026-12-30

### Added

- Fiche Caractéristiques : surbrillance au survol des boutons réinitialiser et Valider.
- Micro menu : surbrillance au survol de tous les boutons.
- Infobule discrète au survol des boutons de la fiche et du micro menu.

## [0.17.102] - 2026-12-30

### Fixed

- Fiche Caractéristiques : la flèche circulaire du bouton réinitialiser suit le sens de l'axe Y de l'écran (arc de π/2 à -π).

## [0.17.101] - 2026-12-30

### Changed

- Fiche Caractéristiques : le texte « Points à répartir » est plus petit (13 px).
- Fiche Caractéristiques : le bouton « Réinitialiser » devient un bouton carré avec une flèche circulaire (arc de -π/2 à π).
- Fiche Caractéristiques : les boutons sont décalés pour rester dans la fiche à sa taille minimale.

## [0.17.100] - 2026-12-30

### Fixed

- Fiche Caractéristiques : la barre d'expérience ne fait plus grandir le panneau à l'infini. La taille minimale de la fiche est fixe.

## [0.17.99] - 2026-12-30

### Changed

- « Réinitialiser la taille » applique désormais la taille minimale du contenu, recalculée à chaque clic (Barre des sorts, Micro Menu, Suivi de quêtes, Groupe, Altérations et autres modules).

## [0.17.98] - 2026-12-30

### Fixed

- « Réinitialiser la taille » recalcule la taille à chaque clic : la taille par défaut est agrandie si le contenu mesuré demande plus de place (Barre des sorts, Micro Menu, Suivi de quêtes, Groupe, Altérations et autres modules). Plus besoin de revérifier ou d'ajuster la taille après chaque mise à jour.

## [0.17.97] - 2026-12-30

### Added

- Barre de sorts : troisième ligne d'emplacements 3.1 à 3.12, avec les raccourcis par défaut de la ligne du milieu du clavier (Q S D F G H J K L M Ù *). Les raccourcis sont modifiables dans la fenêtre Options et la barre est sauvegardée avec les deux autres lignes.

## [0.17.96] - 2026-12-30

### Changed

- Timeline : la marge en haut revient à 6 px, comme sur les autres côtés. Le décalage de 7 px du combattant actif est un effet de style : il n'est plus compté dans la taille minimale et peut déborder du cadre.

## [0.17.95] - 2026-12-30

### Changed

- Mesure automatique du contenu dessiné dans les modules : la taille minimale est calculée à partir de la boîte englobante du contenu, avec la même marge de chaque côté. Plus besoin d'inscrire une taille minimale à la main pour les modules concernés.
- Timeline : le texte « Phase de placement » est retiré, le contenu est remonté et sa taille minimale est calculée automatiquement.

## [0.17.94] - 2026-12-30

### Fixed

- Module « Ordre des combattants » : la taille minimale tient compte d'une marge de 6 px en bas, comme les autres modules.

## [0.17.93] - 2026-12-30

### Changed

- Module « Ordre des combattants » : ajout d'un rectangle 20 x 55 px entre la barre de titre et les combattants, avec un pictogramme sablier et le numéro de tour. Le texte « Tour » est retiré.

## [0.17.92] - 2026-12-30

### Changed

- Module « Ordre des combattants » : le bouton d'options à trois points est placé en bas de la barre de titre verticale, à la même taille que sur les autres modules.

## [0.17.91] - 2026-12-30

### Changed

- Module « Ordre des combattants » : la barre de titre est placée verticalement à gauche, le titre est retiré et le bouton d'options à trois points est en haut de cette barre, avec les points alignés verticalement.

## [0.17.90] - 2026-12-30

### Added

- Découpage (scissor) UI dans le moteur pour masquer tout élément qui dépasse d'une zone.

### Fixed

- Chat : le texte est découpé à la zone grise des messages et ne déborde plus.
- Chat : le texte est ancré en bas et remonte à chaque nouveau message.
- Chat : le texte disparaît progressivement lors du défilement à la poignée.
- Chat : la largeur de retour à la ligne tient compte de la barre de défilement.

## [0.17.89] - 2026-12-29

### Fixed

- Suppression d'un avertissement de compilation (variable inutilement mutable) dans le module « Ordre des combattants ».

## [0.17.88] - 2026-12-29

### Changed

- Module « Ordre des combattants » : affichage des combattants sous forme d'encadrés 55x55 (bleu pour l'allié, rouge pour l'ennemi) avec barre de vie verticale de 6 px se vidant par le haut ; l'encadré du combattant actif se surélève de 7 px au lieu de la surbrillance.

## [0.17.87] - 2026-12-29

### Changed

- Module Chat : les boutons de canaux sont dessinés après le texte pour que l'interface recouvre progressivement la ligne du haut lors du défilement.

## [0.17.86] - 2026-12-29

### Added

- Module Chat : barre de défilement à droite de la zone de texte lorsque le contenu dépasse ; défilement à la molette et glissement du curseur.

## [0.17.85] - 2026-12-29

### Changed

- Module Chat : le texte est désormais ancré en bas de la zone de messages et se remplit vers le haut à chaque nouveau message.

## [0.17.84] - 2026-12-29

### Fixed

- Module Chat : le texte ne déborde plus en bas juste avant le champ de saisie (troncature des lignes hors zone, marge basse).

## [0.17.83] - 2026-12-29

### Changed

- Module Chat : suppression du préfixe « COMBAT : » devant les messages de combat.
- Module Chat : correction de l'affichage des messages sur plusieurs lignes (le message suivant commence après la dernière ligne du précédent).
- Module Chat : adaptation du texte à la largeur de la fenêtre (retour à la ligne automatique).

## [0.17.82] - 2026-12-29

### Changed

- Messages de combat (sorts) dans le module Chat : nouvelle norme — « NOM lance SORT. » puis « CIBLE -N dégâts ELEMENT PV » (et « Coup critique ! » si critique).


## [0.17.81] - 2026-12-29

### Added

- Panneau Sorts : deux onglets « NOM DE LA CLASSE » et « COMMUNS ». Le sort « Coup de Poing » est déplacé dans l'onglet « COMMUNS » (sorts communs à toutes les classes).

## [0.17.80] - 2026-12-29

### Fixed

- Migration des sorts : une sauvegarde ancienne reçoit automatiquement les sorts de sa classe (dont « Coup de Poing »).
- Le raccourci ² sélectionne le sort « Coup de Poing » même si la partie ne le contient pas (repli sur les données).
- Options : le champ « Corps à corps » est déplacé de « Barre de raccourcis rapide » vers « Combat ».

## [0.17.79] - 2026-12-29

### Added

- « Coup de Poing » devient un sort normal : entrée dans `data/sorts.json` (portée 1 à 1, Mono, 1 PA, dégâts base 1, Force) et ajouté aux classes. Il se place dans la barre de sorts et se lance sur une case cible (distance 1).
- Le raccourci corps à corps (²) sélectionne désormais ce sort au lieu d'attaquer immédiatement.

## [0.17.78] - 2026-12-29

### Changed

- Le coup de poing du joueur utilise désormais degats_bruts(1, Force, niveau) : 1 dégât de base, +1 tous les 100 points de Force, +1 tous les 5 niveaux.

## [0.17.77] - 2026-12-29

### Changed

- Les dégâts du coup de poing du joueur sont fixés à 1 (suppression de la formule basée sur la Force et le niveau).

## [0.17.76] - 2026-12-29

### Fixed

- L'IA du monstre qui se trouve en diagonal adjacent au héros tente désormais de se placer sur une case orthogonale adjacente (croix d'une case) si ses PM le permettent, au lieu de rester en diagonale sans pouvoir attaquer (le corps à corps exige une case orthogonale).

## [0.17.75] - 2026-12-29

### Changed

- Le corps à corps (coup de poing) ne fonctionne plus en diagonal : il exige une case orthogonale adjacente (distance de Manhattan 1), soit une croix d'une case, pour le joueur comme pour le monstre.

## [0.17.74] - 2026-12-29

### Changed

- La portée (PO) des sorts suit désormais la règle de coût diagonal : une case en diagonal compte pour 2 PO. La portée contourne les obstacles qui bloquent la ligne de vue (murs, menhirs) mais passe à travers les obstacles non bloquants (eau, trous, étangs). La validation réseau utilise la distance de Manhattan.

## [0.17.73] - 2026-12-29

### Fixed

- L'IA du monstre n'utilise plus `unwrap_or(0)` pour le coût d'un pas : si un pas est invalide (coût `None`), elle s'arrête au lieu de le traiter comme gratuit. Les déplacements de l'ennemi respectent ainsi strictement la même règle que ceux du joueur en combat (coût diagonal = 2 PM, cases non praticables bloquées).

## [0.17.72] - 2026-12-29

### Fixed

- Le message d'aide par défaut (« Mode JEU : ... ») n'est plus envoyé dans l'historique du module Chat ; il ne pollue plus le chat lors des changements de combat.

## [0.17.71] - 2026-12-29

### Fixed

- Pendant un déplacement en cours, la prévisualisation de la portée (PO) du sort sélectionné se fait sur la case d'arrivée finale (celle cliquée avant le déplacement), et non sur la position intermédiaire du héros.

## [0.17.70] - 2026-12-29

### Added

- Prévisualisation de la portée (PO) du sort sélectionné sur la case d'arrivée pendant un déplacement en cours, en plus de la zone d'effet rouge.

### Changed

- Suppression de la journalisation temporaire dans `debug_log.txt`.

## [0.17.69] - 2026-12-29

### Added

- Surbrillance au survol de la souris sur les sorts de la barre de sorts.

### Fixed

- La sélection d'un sort ne stoppe plus le déplacement en cours ; le personnage finit son déplacement.
- Prévisualisation de la zone du sort sur la case d'arrivée, même pendant un déplacement en cours.

## [0.17.68] - 2026-12-29

### Fixed

- Combat : les raccourcis de sorts (clavier) sont ignorés si Ctrl, Alt ou Shift est maintenu, pour éviter la sélection involontaire d'un sort.

## [0.17.67] - 2026-12-29

### Changed

- Module « Fin de tour » : texte centré dans le bouton ; bouton grisé si ce n'est pas le tour du joueur ; surbrillance au survol de la souris pendant son tour.

## [0.17.66] - 2026-12-29

### Fixed

- Options : hauteur de la catégorie « Barre de raccourcis rapide » passée de 13 à 25 lignes, pour que les 24 emplacements (1.1 à 1.12 et 2.1 à 2.12) plus le champ « Corps à corps » soient tous accessibles au défilement.

## [0.17.65] - 2026-12-29

### Changed

- Objet « Cape de lin » : emplacement passé de Torse à Cape dans `data/objets.json`.

## [0.17.64] - 2026-12-29

### Changed

- Module HUD : le titre « FICHE DU HÉRO » devient « FICHE CARACTÉRISTIQUES ».

## [0.17.63] - 2026-12-29

### Fixed

- Module Vie : le badge PA (triangle) devient équilatéral ; la base est agrandie pour que les trois côtés soient égaux, tout en gardant le sommet du haut et la base alignés sur le pentagone.

## [0.17.62] - 2026-12-29

### Fixed

- Module Vie : le badge PA (triangle) utilise désormais les mêmes sommets du bas que le pentagone de même rayon, pour un alignement visuel avec les autres badges.

## [0.17.61] - 2026-12-29

### Fixed

- Module Vie : le badge PA (triangle) est recentré et mis à la même taille que les autres badges ; ajout de `formes::triangle` avec une demi-hauteur égale au rayon.

## [0.17.60] - 2026-12-29

### Changed

- Module Vie : le badge PA passe de l'étoile à 5 branches au triangle (polygone à 3 côtés).

## [0.17.59] - 2026-12-29

### Changed

- Module Vie : le pentagone orange affiche désormais les PI (points d'invocation) et l'hexagone violet les PO (points de portée), conformément au game design.
- Valeurs par défaut : PI = 1 et PO = 0 dans les classes (`data/classes.json`), le repli de chargement et `Stats`.
- Prévisualisation de la zone de sort en combat : la surbrillance des cases à portée (PO) passe de l'orange au violet du badge PO.

### Fixed

- Inversion entre PI et PO sur les badges du module Vie.
- Tests unitaires mis à jour (PI à 1, PO à 0, classes et équipement).

## [0.17.58] - 2026-12-29

### Changed

- Les positions par défaut des modules sont appliquées par une seule fonction (`placer_par_defaut`), utilisée par le double-clic et par « Réinitialiser la position ».

### Fixed

- Barre de sort : elle se place à droite de la position réelle du module Vie, même quand celui-ci a été déplacé, au lieu du coin supérieur gauche.
- Module Vie : la taille sauvegardée est reprise telle quelle au chargement ; régler les badges ne redimensionne plus le module au démarrage.
- La taille minimale du module Vie tient compte de la barre de titre réduite.
- Les préférences sont sauvegardées avant de quitter par le menu principal.
- Tests unitaires ajoutés sur le chargement du module Vie et le placement de la barre de sort.

## [0.17.57] - 2026-12-29

### Changed

- Panneau Inventaire : Torse remonte d'une case, entre Épaule G et Poignets G.
- Panneau Inventaire : Cape remonte d'une case, entre Épaule D et Poignets D.

## [0.17.56] - 2026-12-29

### Changed

- Panneau Inventaire : Torse descend d'une case, entre Mains G et Arme G.
- Panneau Inventaire : Cape descend d'une case, entre Mains D et Arme D.

## [0.17.55] - 2026-12-29

### Changed

- Panneau Inventaire : la case Torse est placée entre Poignets G et Mains G.
- Panneau Inventaire : la case Cape est placée entre Poignets D et Mains D.

## [0.17.54] - 2026-12-29

### Changed

- Emplacement des gants renommé « Mains G » et « Mains D » (tout ce qui habille la main).
- Emplacements des armes et boucliers renommés « Arme G » et « Arme D » (provisoire).
- Objets de `data/objets.json` : les armes utilisent l'emplacement `ArmeD`.

## [0.17.53] - 2026-12-29

### Added

- Deux emplacements d'équipement « Main G » et « Main D » pour les armes et boucliers à une main.

### Changed

- Les anciens emplacements « Mains G » et « Mains D » (gants) deviennent « Gants G » et « Gants D ».
- Panneau Inventaire : les colonnes d'équipement passent à 9 emplacements et les pierres sont décalées vers le bas.

## [0.17.52] - 2026-12-29

### Changed

- Budget par défaut de combat : 6 PA et 3 PM au lieu de 12 PA et 6 PM (combat, classes, monstres et valeurs de repli).

## [0.17.51] - 2026-12-29

### Changed

- Prévisualisation de la zone d'un sort : la tuile orange au centre de la zone n'est plus affichée ; seule la zone d'effet rouge est montrée.
- Sort « Boule de Feu » : zone d'effet « Mono » (lancement sur la case cible uniquement) au lieu de « Croix », conformément à sa description.
- Chargement des sorts : quand la zone n'est pas indiquée, la forme par défaut est « Mono » et la taille 0 (sort sur la case cible).
- Infobulle de repli d'un sort « Mono » sans effets : n'affiche plus de mention de zone.

## [0.17.50] - 2026-12-29

### Added

- Prévisualisation de la zone d'effet d'un sort en rouge : en combat, lorsqu'un sort est sélectionné et que la souris survole une case de lancement valide, la zone du sort centrée sur cette case est surlignée en rouge.

## [0.17.49] - 2026-12-29

### Changed

- Infobulle de sort : intitulé « DESCRIPTION : » affiché avant la description du sort (même style que « EFFET : » et « EFFETS CRITIQUES : »).

## [0.17.48] - 2026-12-29

### Fixed

- Sauvegarde de la position et de la taille des modules : la taille sauvegardée est reprise telle quelle au chargement (la barre de titre réduite ne retire plus 23 px de hauteur à chaque lancement).
- Taille minimale réelle du contenu pour tous les modules (panneaux, Chat, Mini carte, Suivi de quêtes, Groupe, Altérations, combat) : les modules sans mesure utilisaient leur taille par défaut comme minimum et ne pouvaient pas être réduits.
- Le redimensionnement de la fenêtre traite aussi les panneaux et les modules de combat, et sauvegarde les préférences.

## [0.17.47] - 2026-12-29

### Removed

- Numéros inutiles des sorts dans le panneau Sorts : ils n'étaient utilisés ni par les joueurs ni par le code.

## [0.17.46] - 2026-12-29

### Added

- Infobulle des objets : contenu abstrait dans `InfobulleObjet` (`Objet::infobulle()`) et affichage au survol d'un objet du sac ou d'un équipement dans le panneau Inventaire (nom, emplacement, bonus).

### Changed

- Aucune infobulle de sort n'est affichée pendant un glisser-déposer : elle n'apparaît qu'au survol de la souris.

## [0.17.45] - 2026-12-29

### Changed

- Infobulle des sorts abstraite dans `InfobulleSort` (`Sort::infobulle()`) : le contenu est séparé du rendu.
- Tous les sorts ont désormais une infobulle : recherche par nom dans les sorts du héros puis dans `data/sorts.json`, et valeurs de repli lisibles si les effets sont vides.

## [0.17.44] - 2026-12-29

### Changed

- Le coup de poing du héros suit désormais la règle de calcul des dégâts : ⌊5 × (100 + Force) / 100⌋ + ⌊niveau / 5⌋ (1 point de Force = +1 % de dégâts, résultat entier).

## [0.17.43] - 2026-12-29

### Changed

- Calcul des dégâts : 1 point de caractéristique augmente les dégâts du sort de 1 % (⌊base × (100 + carac) / 100⌋ + ⌊niveau / 5⌋). Le résultat est un entier (partie entière).

## [0.17.42] - 2026-12-29

### Added

- Élément lié aux caractéristiques : Intelligence = Feu, Chance = Eau.

### Changed

- Effets de « Boule de Feu » : « Dégâts Feu 4. ».
- Effets de « Blizzard » : « Dégâts Eau 6. Zone en disque de 3 cases. ».
- Blizzard utilise désormais la caractéristique Chance (élément Eau).

## [0.17.41] - 2026-12-28

### Added

- Classe « Dev » dans `data/classes.json`, possédant tous les sorts créés (Boule de Feu, Blizzard).
- Le héros de départ utilise la classe « Dev » si aucune sauvegarde n'existe.

### Changed

- Rétablissement de l'orthographe « Héros » (au lieu de « Héro ») dans les données, le code et la migration des sauvegardes.

## [0.17.40] - 2026-12-28

### Added

- Nouvelle forme de zone d'effet « Disque » (cases à distance euclidienne <= rayon).
- Sort « Blizzard » : tempête de glace en disque de rayon 3, portée 0 à 6, coût 4 PA, dégâts base 8 (Intelligence).

## [0.17.39] - 2026-12-28

### Changed

- L'infobulle d'un sort a désormais une hauteur adaptée à son contenu (retour à la ligne automatique des textes longs), pour une largeur fixe de 260 px.

## [0.17.38] - 2026-12-28

### Added

- README refondu (présentation, histoire du projet, aperçu, ambition MMORPG, modèle économique, état alpha, contrôles, contribuer, contact) en français et en anglais (`README.en.md`), avec GIF et badges.
- Fichier `THIRD_PARTY_LICENSES.md` listant les dépendances Rust et leurs licences (généré via `cargo license`).

### Changed

- Licence du code : passage de la licence custom « Lithoria » à la licence MIT standard ; les assets (graphismes, sons, données, skins) restent la propriété de l'auteur (tous droits réservés).
- Police DejaVu Sans sous licence Bitstream Vera (inchangé).

## [0.17.37] - 2026-12-28

### Fixed

- Les raccourcis clavier de la deuxième ligne de la barre de sorts (emplacements 2.1 à 2.12) sélectionnent désormais bien le sort associé en combat. Le bloc de gestion des raccourcis renvoyait sans traiter la ligne 2 (index >= 100) ; la sélection est unifiée pour les deux lignes.

## [0.17.36] - 2026-12-28

### Fixed

- Suppression du raccourci clavier codé en dur (touche physique A, qui correspond à Q sur AZERTY) qui lançait directement le sort sélectionné sur le monstre. Un sort ne se lance désormais que par clic sur une case valide ; les touches ne font que sélectionner un sort.

## [0.17.35] - 2026-12-28

### Added

- Deuxième ligne de la barre de sorts (12 emplacements supplémentaires), avec raccourcis par défaut sur la première ligne de lettres du clavier (A Z E R T Y U I O P ^ $).
- Options > Raccourcis > Barre de raccourcis rapide : emplacements renommés 1.1 à 1.12 et ajout des emplacements 2.1 à 2.12 configurables.

## [0.17.34] - 2026-12-28

### Changed

- Suppression des lignes « MODE » et « Déplacement » en haut à gauche de l'écran (seul « E = éditeur » conservé).

## [0.17.33] - 2026-12-28

### Changed

- Suppression de la ligne d'aide « Clic = déplacer | ... » en haut à gauche (seul « E = éditeur » conservé en attendant la refonte).
- Suppression de la ligne « Tuile cyan = sortie vers une autre carte ».

## [0.17.32] - 2026-12-28

### Changed

- Options > Raccourcis > Menus : ajout des raccourcis configurables « Ouvrir Inventaire » (défaut I) et « Fiche Caractéristiques » (défaut C).
- Suppression complète des raccourcis codés en dur « N » (changement de carte) et « M » (connexion multijoueur).

## [0.17.31] - 2026-12-28

### Fixed

- Le module Emotes conserve sa position déplacée par l'utilisateur (ne se recolle plus à droite du Chat après déplacement ou réouverture) ; le double-clic sur sa barre de titre le replace bien à droite du Chat.

## [0.17.30] - 2026-12-28

### Changed

- Position par défaut du module Emotes collée à droite de la fenêtre Chat (comme la barre de sorts à droite de Vie).

## [0.17.29] - 2026-12-28

### Changed

- Canal de chat privé renommé de « Rivé » à « Privé ».

## [0.17.28] - 2026-12-28

### Fixed

- Module collé en bas de fenêtre : agrandissement de la barre de titre repositionne le module pour rester dans la fenêtre.

## [0.17.27] - 2026-12-28

### Changed

- Normalisation des marges à 6 px pour les modules Chat et MicroMenu.

## [0.17.26] - 2026-12-28

### Changed

- Normalisation des marges à 6 px (haut, bas, gauche, droite) pour les modules Emotes, barre de raccourcis, Jauges d'expérience et MicroMenu.

## [0.17.25] - 2026-12-28

### Changed

- Réduction des marges vides à gauche/droite pour les modules Jauges, barre de raccourcis et Emotes ; barre d'expérience adaptée à la largeur du texte.

## [0.17.24] - 2026-12-28

### Changed

- Taille minimale des modules calculée dynamiquement selon le contenu observé au rendu.

## [0.17.23] - 2026-12-28

### Changed

- Hauteur minimale des modules adaptée à l'état réduit de la barre de titre ; normalisation des tailles au démarrage/mise à jour.

## [0.17.22] - 2026-12-28

### Changed

- Double-clic sur la barre de titre : désactivation du replacement automatique quand le module est verrouillé.

## [0.17.21] - 2026-12-28

### Changed

- Ajustement des espaces vides : module Vie (haut), barre de raccourcis rapide (bas et droite), barre d'Expérience (bas) ; hauteur minimale du module Emotes pour éviter le débordement.

## [0.17.20] - 2026-12-28

### Changed

- Barre de titre réduite : le contenu des modules suit la hauteur de la barre (plus d'espace vide) et la hauteur du module s'ajuste automatiquement.

## [0.17.19] - 2026-12-28

### Changed

- Phase de placement : le héros et le monstre sont placés sur une case aléatoire disponible de leur zone respective au début de la phase.

## [0.17.18] - 2026-12-28

### Changed

- Valeurs par défaut des touches de raccourci pour les emplacements 1 à 9 dans les Options (1 à 9).

## [0.17.17] - 2026-12-28

### Changed

- Dans le module « Ordre des combattants », la ligne du combattant dont c'est le tour est surlignée d'un blanc très léger et transparent.

## [0.17.16] - 2026-12-28

### Changed

- Le raccourci « Fin de tour » est déplacé de la catégorie « Barre de raccourcis rapide » vers la catégorie « Combat » de l'onglet Raccourcis.

## [0.17.15] - 2026-12-28

### Added

- Raccourci « Fin de tour » configurable dans la fenêtre Options (onglet Raccourcis, catégorie « Barre de raccourcis rapide »), lié à l'action « Prêt »/fin de tour ; par défaut Espace. Il remplace la touche Espace codée en dur.

## [0.17.14] - 2026-12-28

### Changed

- Pendant la phase de placement, la touche Espace valide le placement (raccourci du bouton « Prêt »), comme elle termine le tour en combat.
- Pendant la phase de placement, les cases rouges (zone de placement du monstre) ne sont plus cliquables pour repositionner le héros ; elles restent réservées au monstre.

## [0.17.13] - 2026-12-28

### Changed

- Sélection des sorts : la pression sur un raccourci ne bascule plus entre sélectionner et désélectionner ; le sort se sélectionne seulement, pour permettre le spam. La désélection se fait par un clic en dehors de la zone valide de lancement (y compris dans un panneau, la fenêtre Options ou hors de la carte).

### Fixed

- Un sort grisé (non lançable) est désormais désélectionné automatiquement.

## [0.17.12] - 2026-12-28

### Added

- Valeurs par défaut pour les emplacements 10, 11 et 12 de la barre rapide : touches 0, ) et =.
- Attaque au corps à corps (coup de poing) déclenchée par la touche ² par défaut, avec champ éditable dans Options (catégorie « Barre de raccourcis rapide »).

## [0.17.11] - 2026-12-28

### Added

- Connexion des raccourcis configurés (Options) aux emplacements de la barre de sorts : la touche pressée sélectionne le sort du slot correspondant en combat ; les touches 1-9 sélectionnent aussi les slots de la barre de sorts.

## [0.17.10] - 2026-12-28

### Fixed

- Panneau Sorts : disposition icône à gauche et nom à droite (3 colonnes) ; correction des coordonnées de détection du glisser-déposer et du survol.
- Barre de sorts : affichage de l'icône uniquement.

## [0.17.9] - 2026-12-28

### Fixed

- Remplissage par défaut de la barre de sorts avec les premiers sorts du héros si aucun fichier `barre_sorts.json` n'existe.

## [0.17.8] - 2026-12-28

### Added

- Panneau Sorts : sorts en 30×30 px, nom écrit à gauche.
- Glisser-déposer des sorts du panneau Sorts vers la barre de sorts (choix de l'emplacement) ; réorganisation par échange entre slots ; suppression en déposant hors des slots.

## [0.17.7] - 2026-12-28

### Added

- Fenêtre Options : hauteur fixe avec défilement vertical (molette) et barre de défilement à droite ; catégories cliquables pour afficher/masquer leur contenu.
- Barre de sorts : slots de 30×30 px, 12 emplacements dans la première ligne.

## [0.17.6] - 2026-12-28

### Added

- Fenêtre Options, onglet « Raccourcis », catégorie « Barre de raccourcis rapide » : 12 champs « Emplacement 1 » à « Emplacement 12 » éditables (saisie clavier, sauvegarde dans `raccourcis.json`).

## [0.17.5] - 2026-12-28

### Added

- Fenêtre Options : onglets « Général » et « Raccourcis », avec les catégories Jeu, Interface, Affichage, Son (Général) et Générale, Menus, Infobulle, Discussion, Options, Combat, Barre de raccourcis rapide, Divers (Raccourcis).

## [0.17.4] - 2026-12-28

### Added

- Surbrillance de la case survolée par la souris en combat : vert pour les cases accessibles en PM, orange pour la case cible d'un sort sélectionné, bleu en phase de placement.

### Removed

- Possibilité d'annuler un combat : la touche Échap ne permet plus de quitter la phase de placement ; un combat engagé doit être mené jusqu'à son terme.

## [0.17.3] - 2026-12-28

### Changed

- Le micro menu n'est plus masqué en combat ni en multijoueur ; ses boutons restent utilisables dans ces modes.

## [0.17.2] - 2026-12-28

### Removed

- Bouton « Annuler » du module « Fin de tour » pendant la phase de placement.

## [0.17.1] - 2026-12-28

### Fixed

- Modules de combat : la position déplacée à la main par l'utilisateur est désormais conservée entre les combats (comme pour les autres modules), au lieu d'être réinitialisée en haut au centre à chaque entrée en combat.

## [0.17.0] - 2026-12-28

### Added

- Repositionnement du héros pendant la phase de placement (clic sur une case de la zone de départ, sans coût en PM).
- Zones de placement visibles : bleu pour le héros, rouge pour le monstre.
- Placement du monstre par l'IA dans sa zone de départ (aperçu avant « Prêt »).
- Annulation de la phase de placement (bouton « Annuler » ou Échap) : retour à l'exploration.
- Affichage de l'ordre des combattants pendant la phase de placement.
- Compte à rebours optionnel de la phase de placement (30 s par défaut).

## [0.16.0] - 2026-12-28

### Added

- Phase de placement : pendant la phase de placement (avant « Prêt »), les actions de combat (déplacement, sorts, fin de tour, tour du monstre) sont désactivées ; seul le bouton « Prêt » termine la phase et démarre le combat.

## [0.15.0] - 2026-12-28

### Added

- Module de combat « Fin de tour » : apparaît uniquement pendant un combat. Contient un bouton « Prêt » qui devient « Fin de tour » après la phase de placement ; le bouton termine le tour du joueur en combat.

## [0.14.0] - 2026-12-28

### Added

- Module « ORDRE DES COMBATTANTS » : apparaît uniquement pendant un combat, en haut de l'écran. Affiche le tour et l'ordre des combattants (Joueur, Monstre), avec mise en évidence du camp actif.

## [0.13.2] - 2026-12-28

### Changed

- Module Expérience : taille minimale réduite à 300×54 pour supprimer l'espace vide sous la jauge d'XP.

## [0.13.1] - 2026-12-28

### Changed

- Position par défaut : l'espace entre le module Vie et la barre de sorts/objets est mis à 0.

## [0.13.0] - 2026-12-28

### Changed

- Redimensionnement des modules : la taille minimale dépend maintenant du contenu de chaque module (par défaut ou contenu minimal), au lieu d'une valeur fixe de 120 px. Seule la Mini carte garde une taille minimale fixe de 10×10.

## [0.12.0] - 2026-12-28

### Added

- Module Vie : curseur réglable « Taille badges : X % » dans son menu d'options (de 50 % à 200 %, pas de 5 %, glissement à la souris). La taille s'applique au cœur, aux PV et aux badges PA/PM/PO/PI, et le module s'agrandit si nécessaire. La valeur est sauvegardée dans `preferences.json`.

### Removed

- Module Vie : options « Grands badges » et « Petits badges », remplacées par le curseur « Taille badges ».

## [0.11.0] - 2026-12-28

### Added

- Module Vie : options « Grands badges » et « Petits badges » dans son menu d'options (taille des badges, PV et cœur multipliée par 1,2 en grands badges ; le module est agrandi si nécessaire).

### Changed

- Module Vie : le contenu (cœur et badges PA/PM/PO/PI) est justifié en bas au lieu d'être centré verticalement, ce qui réduit la marge avec le bord de la fenêtre.

## [0.10.17] - 2026-12-28

### Changed

- Infobulle de sort : le texte affiche « Lançable avec ligne de vue » ou « Lançable sans ligne de vue » (ex. Boule de Feu : « Lançable avec ligne de vue »), sans la mention « en ligne / pas en ligne ».

## [0.10.16] - 2026-12-28

### Fixed

- Les trois points « ... » du bouton d'options sont remontés de 4 px pour être centrés dans la barre de titre.

## [0.10.15] - 2026-12-28

### Fixed

- Le curseur de redimensionnement ne s'active plus dans la bande intérieure sous la barre de titre : elle appartient entièrement au glissement, et le bord haut ne redimensionne qu'au-dessus du module.

## [0.10.14] - 2026-12-28

### Changed

- Le bouton « ... » rétrécit avec la barre de titre réduite ; les trois points gardent leur taille.

## [0.10.13] - 2026-12-28

### Changed

- Fin de combat : retour immédiat en exploration (suppression de l'attente automatique de 2 secondes).
- Le bouton « ... » du module garde sa taille quand la barre de titre est réduite.

### Fixed

- Barre de titre réduite : le clic et le curseur de redimensionnement ne bloquent plus le déplacement du module ; le redimensionnement ne s'active que sur les bords.

## [0.10.12] - 2026-12-28

### Changed

- Après la mort, l'état du combat est réinitialisé (PV du héros et du monstre au maximum, PA/PM/tour remis à zéro) et le module Vie affiche les PV au maximum en exploration.
- Suppression du raccourci `R` pour terminer le combat et du message à gauche qui le mentionnait (le retour automatique après 2 secondes reste actif).

## [0.10.11] - 2026-12-28

### Changed

- La mort du héros ne relance plus le combat : elle sort du combat et téléporte le héros sur la case de spawn de la carte, avec le monstre replacé à son point de départ.

## [0.10.10] - 2026-12-28

### Changed

- Infobulle de sort active aussi hors combat (barre de sorts).
- Le micro menu est repositionné automatiquement s'il se retrouve hors écran.

## [0.10.9] - 2026-12-28

### Changed

- Le rang d'un sort est affiché sous le nom, en plus petit, sous la forme « Rang 1 » (au lieu de « Rang : 1 » sur une ligne séparée).
- L'infobulle d'un sort reste dans la fenêtre de jeu (position contrainte aux bords).

## [0.10.8] - 2026-12-27

### Added

- Infobulle au survol d'un sort (barre de sorts et panneau Sorts) : icône, nom, rang, coût en PA, portée, lancement en ligne et ligne de vue, chance de critique, description, effets, effets critiques.

## [0.10.7] - 2026-12-27

### Fixed

- La tuile de sortie (changement de carte) retrouve son apparence d'origine (plate).
- Le dossier `data/` est inclus dans l'archive ZIP pour que la carte et la tuile de sortie soient présentes.

## [0.10.6] - 2026-12-27

### Fixed

- La tuile de sortie (changement de carte) est à nouveau visible (surélevée et plus contrastée).

## [0.10.5] - 2026-12-27

### Fixed

- Passer son tour pendant un déplacement laisse le personnage finir son déplacement avant de passer le tour.

## [0.10.4] - 2026-12-27

### Fixed

- Le monstre ne se superpose plus au joueur : son chemin d'animation s'arrête sur la case précédente.

## [0.10.3] - 2026-12-27

### Changed

- Le monstre se déplace case par case (animation) au lieu de se téléporter.

## [0.10.2] - 2026-12-27

### Added

- Sorts non lançables (PA insuffisants, hors tour, combat terminé) grisés et non sélectionnables dans la barre et au clavier.

## [0.10.1] - 2026-12-27

### Fixed

- Titre de la fiche personnage « FICHE DU HÉROS » (orthographe corrigée).

## [0.10.0] - 2026-12-27

### Changed

- Conservation du nom de classe « Héros » (orthographe correcte).

### Added

- Le chat affiche désormais l'expéditeur de chaque message sous la forme `NOM_PERSO : MESSAGE` (ou `COMBAT : MESSAGE`, `SERVEUR : MESSAGE` selon l'origine). En multijoueur, le serveur associe le nom du joueur à ses messages Global/Map.

## [0.9.0] - 2026-12-27

### Added

- Champ de saisie réel dans le module Chat : clic sur la zone de saisie pour taper un message, Entrée pour envoyer, Échap pour annuler, retour arrière pour corriger.
- Envoi de messages sur les canaux Global et Map via le multijoueur : le serveur diffuse le message à tous les clients connectés.
- Couleurs par canal dans l'affichage des messages du chat.
- Notification (badge rouge) sur le bouton d'un canal masqué lors de l'arrivée d'un nouveau message sur ce canal.

## [0.8.1] - 2026-12-27

### Fixed

- Test `boutons_fixes_des_modules_en_haut_a_droite` mis à jour pour refléter le décalage des boutons fixes (place laissée au bouton Menu Principal).

## [0.8.0] - 2026-12-27

### Added

- Canaux de chat (Global, Map, Combat, Privé) avec boutons cochables dans le module Chat : les messages des canaux sélectionnés s'affichent dans l'ordre chronologique, les canaux non sélectionnés sont masqués et leurs messages réapparaissent à la re-sélection.

## [0.7.0] - 2026-12-27

### Added

- Fenêtre Options accessible depuis le menu principal (bouton Options), avec un voile noir et un bouton Fermer.

## [0.6.2] - 2026-12-27

### Fixed

- Descente de 1 pixel du numéro de version dans le menu principal.

## [0.6.1] - 2026-12-27

### Fixed

- Le numéro de version du menu principal s'affiche désormais sous le bouton "Revenir au jeu" (et non plus en dehors du panneau).
- Les boutons fixes des modules sont décalés vers la gauche pour laisser la place au bouton Menu Principal en haut à droite.

## [0.5.2] - 2026-12-27

### Removed

- Ligne redondante "PA / PM / Tour / Sort" en combat (les informations sont dans le module Vie).

## [0.6.0] - 2026-12-27

### Added

- Bouton "Menu Principal" en haut à droite ouvrant un voile noir transparent avec un menu central : Changer de personnage, Changer de serveur, Options, Quitter Lithoria, Revenir au jeu. Le numéro de version s'affiche en petit au-dessus du dernier bouton.

## [0.5.1] - 2026-12-27

### Fixed

- En combat, le module Vie se met désormais à jour après chaque déplacement, lancement de sort, dégât reçu ou débuff (PA/PM/PO/PV).
- Ajout d'assistants (`etat_joueur_actif`, `etat_joueur_mut`, `debuff_*_joueur`) pour garantir la cohérence des données affichées.

## [0.5.0] - 2026-12-27

### Added

- Sélection d'un sort en combat par clic gauche sur la barre de sorts (ou touche `1` à `9`).
- Mode lancement de sort : les cases PM sont remplacées par les cases de portée (PO), colorées selon les badges du module de vie.
- Les cases PM reprennent la couleur du badge PM du module de vie.
- Un clic gauche sur une case valide lance le sort ; tout autre clic déselectionne le sort et réaffiche les cases PM.
- La touche `1` (raccourci AZERTY) bascule la sélection du sort (sélectionne puis déselectionne).

### Removed

- Clic droit pour lancer le sort (raccourci temporaire de prototypage).

## [0.4.1] - 2026-12-27

### Changed

- La portée (PO) suit la règle de coût diagonal : une case en diagonal compte pour 2 PO.

## [0.4.0] - 2026-12-27

### Changed

- Les messages de combat sont désormais écrits dans le module Chat (historique) au lieu de la ligne de texte à l'écran.

## [0.3.2] - 2026-12-27

### Fixed

- En combat, un clic sur une case hors de la portée des PM restants ne déclenche plus aucun déplacement.

## [0.3.1] - 2026-12-27

### Fixed

- Blocage du déplacement et des sorts pendant le tour de l'adversaire en combat (PM infinis).

## [0.3.0] - 2026-12-27

### Added

- Option « Réduire la barre de titre » dans le menu d'options de chaque module (bascule 7 px / hauteur normale, sans titre).

## [0.2.1] - 2026-12-27

### Removed

- Affichage du chemin de la carte dans le module Mini carte.

## [0.2.0] - 2026-12-27

### Added

- Bouton d'options « ... » à droite de la barre de titre de chaque module.
- Menu d'options par module : verrouiller/déverrouiller, réinitialiser la position, réinitialiser la taille, fermer (panneaux).
- État verrouillé sauvegardé dans `preferences.json`.

## [0.1.15] - 2026-12-27

### Changed

- Position par défaut du module Suivi de quêtes : gauche de l'écran, à 200 px du haut.

## [0.1.14] - 2026-12-27

### Changed

- Position par défaut du module Altérations : haut au centre de l'écran, collé au bord supérieur.

## [0.1.13] - 2026-12-27

### Changed

- Position par défaut du module Altérations : haut de l'écran, collé au bord supérieur gauche.

## [0.1.12] - 2026-12-27

### Changed

- Déplacement : lors d'un clic pendant un déplacement en cours, la nouvelle cible est mémorisée et le changement de chemin attend l'arrivée à la prochaine case (évite le retour visuel à la case précédente).

## [0.1.11] - 2026-12-27

### Fixed

- Magnétisme localisé : les bords d'un module n'attirent que si le module est proche sur l'axe perpendiculaire (fin du magnétisme « partout »).

## [0.1.10] - 2026-12-27

### Fixed

- Suppression de l'aimantation sur les centres des modules (magnétisme limité aux bords et aux modules).

## [0.1.9] - 2026-12-27

### Changed

- Position par défaut de la barre de sort / barre d'objet à droite du module Vie.

## [0.1.8] - 2026-12-27

### Changed

- Cases à cocher ajoutées dans `PLAN.md` pour les éléments terminés.

## [0.1.7] - 2026-12-27

### Added

- Étape 7 du plan : communication et visibilité (GitHub, devlog, releases, itch.io).

## [0.1.6] - 2026-12-27

### Added

- Magnétisme entre les modules (alignement des bords et centres).

## [0.1.5] - 2026-12-27

### Changed

- Suppression du magnétisme vers le centre de l'écran (bords conservés).

## [0.1.4] - 2026-12-27

### Added

- Fichier `CHANGELOG.md` selon Keep a Changelog.