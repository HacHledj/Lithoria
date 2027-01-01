# Plan de développement

Jeu de combat tactique tour par tour.
On reprend des mécaniques classiques (grille, PA/PM, sorts, tours).
Tout le contenu est original.

**Le jeu final sera en 3D.** L'affichage actuel avec macroquad (vue de dessus
en 2D) est un prototype d'étape 4 : il ne fige pas l'aspect final. Les règles,
les données et le réseau ne dépendent pas du rendu : seule la partie dessin
(`main.rs`) sera remplacée par notre propre moteur 3D à l'étape 5.

## Fait

- [x] **Étape 1** : règles de combat dans la bibliothèque (PA/PM/PO, sorts, IA, tour par tour).
- [x] **Étape 2** : sorts, monstres, classes et cartes en JSON ; boucle exploration → combat ; plusieurs cartes.
  - [x] Grille de combat d'environ 560 cases (28 × 20), mise à l'échelle de la fenêtre.
  - [x] Portée des sorts (PO) : bonus `po` de la classe, affichage « 1 à 4 PO » dans le bandeau.
- [x] **Étape 3 : multijoueur** (serveur et client faits).
  - [x] Serveur Rust autoritaire (`serveur.exe`) : TCP sur `127.0.0.1:7878`, protocole JSON par ligne.
  - [x] Un salon unique, 2 joueurs au maximum, 3e joueur refusé, positions de départ (0,0) et (4,0).
  - [x] Le serveur valide chaque action (déplacement, sort, fin de tour) et diffuse l'état.
  - [x] Tours synchronisés ; déconnexion = abandon ; PvP sans résistance.
  - [x] Client réseau dans le jeu : touche **M** en exploration pour rejoindre le serveur,
    affichage des deux combattants de l'état reçu, envoi de déplacement (clic gauche),
    sort (clic droit) et fin de tour (Espace), Échap pour quitter.
  - [x] Lettres lues selon la disposition du clavier (AZERTY, QWERTZ, etc.) : la touche M
    produit bien « m » sur tous les claviers.
  - [x] Revanche : après la fin d'un combat, chaque joueur appuie sur R ; le serveur relance
    une nouvelle partie dans le même salon (mêmes joueurs, PV/PA/PM et positions remis à zéro).
    Le bandeau repart sur « Revanche ! Au tour de X. » et le premier tour change de camp.
  - [x] Noms uniques dans le salon : « Joueur », puis « Joueur 2 » ; les messages disent
    donc toujours de quel joueur ils parlent.
- [x] **Étape 4 : personnage et progression** (affichage encore avec macroquad).
  - [x] Fiche du héros : nom, classe, niveau, expérience, sorts ; sauvegarde JSON (`sauvegarde.json`).
  - [x] Expérience gagnée à la victoire, montée de niveau, points de caractéristiques à répartir.
  - [x] PV/PA/PM/PO et caractéristiques dérivés de la classe, du niveau, des points et de l'équipement.
  - [x] Objets dans `data/objets.json` ; inventaire et équipement (arme, armure, bijou).
  - [x] Butin des combats : chaque monstre donne de l'expérience et parfois des objets.
  - [x] Touches **C** (fiche, répartir les points) et **I** (inventaire, équiper/retirer) en exploration.

## Ancien prototype PvP (étape 3)

Le salon PvP à 2 joueurs était un prototype de test. Il est abandonné et supprimé en 0.31.0 : il n'y a plus deux moteurs de règles concurrents. Le multijoueur suit désormais l'axe MMORPG (serveur autoritaire piloté par `SimState`).

## Étape 5 : monde en 3D

- **Notre propre moteur 3D maison**, sur une petite bibliothèque qui parle au GPU
  (`wgpu` ou `miniquad`) : fenêtre, caméra 3D, shaders, lumières, modèles, textes.
  On en garde le contrôle total. Le jeu passera de la vue 2D macroquad à ce moteur.
- Cartes en 3D reliées par des sorties (villes, donjons).
- Caméra 3D qui suit le joueur dans la carte.
- PNJ avec dialogues, quêtes simples.
- Économie : marchands, monnaie.

## Étape 6 : contenu et finition

- [ ] Plus de classes, sorts et monstres ; boss de donjon.
- [ ] Interface soignée, sons et musique originaux (dans le moteur 3D).
- [ ] Caméra 3D : zoom et cadrage propre pour le confort et le style visuel.
- [ ] `.exe` autonome, installeur, mises à jour.

## Prochaine action

Vérification visuelle par l'utilisateur (déplacement, sorties, combat, éditeur, rendu 3D).
Puis points restants de l'étape 3 et contenu de l'étape 5 (PNJ, dialogues, quêtes, économie).

## Étape 5 : en cours

- [x] Moteur 3D maison créé (`src/moteur3d.rs`) sur wgpu + winit : fenêtre, device, pipeline, caméra perspective.
- [x] Migration de `main.rs` vers le moteur 3D : exploration, combat et panneaux en 3D.
- [x] Cartes en 3D reliées par des sorties (`sorties` dans le JSON), téléportation du héros.
- [x] Spawn du monstre évite les sorties.
- [x] Glissement du héros case par case le long du chemin A* ; clic pendant le déplacement repart de la case actuelle.
- [x] Pathfinding plus droit (tie-break par distance perpendiculaire).
- [x] Police DejaVu embarquée (open source).
- [x] Architecture : `carac_lanceur` suit `sort.caracteristique`, base de stats à 6 valeurs, `Heros::avec_classe`, sans fallback « tous les sorts ».
- [x] Étape (c) : `Commande` (`Deplacer`, `LancerSort`, `FinDeTour`) et `SimState::appliquer` ; `saisie.rs` et `main.rs` passent par ces commandes.
- [x] 0.31.0 : le serveur pilote `SimState` (source de vérité, `PersistanceMemoire`) ; salon PvP supprimé ; le client local se connecte à `127.0.0.1:7878`, envoie des `Commande` et affiche l'état autoritaire (`EtatSim`).
- [x] 0.32.0 : changement de carte sur sortie décidé par `SimState` (`verifier_sortie` appelée par `tick`) et diffusé par le serveur ; le client en mode connecté n'a plus d'autorité locale sur la carte ; le serveur utilise une persistance disque dédiée (`PersistanceFichier` configurable, `sauvegarde_serveur.json`), `PersistanceMemoire` reste pour les tests.
- [ ] Reste : PNJ, dialogues, quêtes ; économie ; un `SimState` par joueur côté serveur.

## Étape 7 : communication et visibilité

Objectif : faire connaître Lithoria pendant le développement, sans ralentir le code.

### 1. Rendre la page GitHub attractive

- [ ] Ajouter en haut du `README.md` un GIF ou une courte vidéo de combat.
- [ ] Montrer le moteur 3D `wgpu`, le déplacement sur la grille et le lancer d'un sort.
- [ ] Ajouter une section « Vision du jeu » en trois lignes.
- [ ] Expliquer ce qui rend Lithoria unique (RPG tactique 3D, moteur maison en Rust).
- [ ] Ajouter un lien d'invitation Discord dans le `README.md`.

### 2. Raconter l'histoire du projet (devlog)

- [ ] Angle narratif : un professeur de mathématiques en France code son propre moteur 3D en Rust pour créer un RPG tactique.
- [ ] Publier des clips de 15 à 30 secondes sur Reddit.
- [ ] Communautés cibles : `r/rust_gamedev`, `r/indiegames`, `r/tacticalrpg`, `r/jeuxvideo`.
- [ ] Publier des courts devlogs sur YouTube, TikTok et X (Twitter).
- [ ] Montrer l'évolution technique (ex. : « Semaine 1 vs Semaine 10 »).

### 3. Faciliter le test pour les joueurs non développeurs

- [ ] Publier des versions compilées dans GitHub Releases.
- [ ] Fournir un fichier `.zip` prêt à lancer (Windows / Linux).
- [ ] Créer une page gratuite sur itch.io avec captures d'écran et fichier `.zip`.

### 4. Actions concrètes dès maintenant

- [ ] Mettre une étoile (Star) sur le dépôt GitHub `HacHledj/Lithoria`.
- [ ] Tester le jeu et signaler les bugs dans l'onglet Issues.
- [ ] Proposer des idées de sorts, de monstres et de noms.
- [ ] Aider sur la communication et les visuels (logo, icônes, montage vidéo, Discord).
- [ ] Laisser le développeur se concentrer sur le code Rust.

## HUD modulaire (modules et panneaux flottants)

Suites proposées, classées par valeur :

- [x] 1. Remplir le contenu des modules vides (Jauges d'expérience, Suivi de quêtes, Mini carte, Emotes, Chat, Barre sorts/objets, Groupe, Altérations) et des panneaux vides (Quêtes, Métiers, Succès, Encyclopédie, Contacts, Guilde, Boutique, Cosmétiques).
- [x] 2. Sauvegarder les positions, tailles et états ouverts des modules dans un fichier de préférences.
- [x] 3. Étendre le redimensionnement par bords/coins à tous les modules.
- [x] 4. Ajouter un magnétisme aux bords de l'écran et entre les modules pendant le déplacement.
- [ ] 5. Permettre de verrouiller un module contre les déplacements accidentels.
- [ ] 6. Enrichir la mini carte (zoom, clic pour déplacer, marqueurs).
- [ ] 7. Rendre le chat fonctionnel (saisie, canaux, historique, notifications).
- [ ] 8. Ajouter des raccourcis clavier et des temps de recharge à la barre sorts/objets.
- [ ] 9. Proposer des profils de layout selon le mode (exploration, combat).
- [ ] 10. Ajouter une échelle d'interface et un mode haute lisibilité.
