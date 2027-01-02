# Plan de développement

RPG tactique tour par tour en Rust (**Lithoria**), avec moteur 3D maison (`wgpu` + `winit`) et architecture client/serveur autoritaire (`SimState`).

## État d'avancement (socle)

- [x] **Règles & données** : PA/PM/PO, sorts, monstres, classes, cartes JSON, pathfinding A*, inventaire/équipement (`data/objets.json`), fiche héros (`C`) et inventaire (`I`).
- [x] **Moteur 3D (`src/moteur3d.rs`)** : fenêtre, caméra perspective, sorties de carte reliées, spawn monstre hors sorties, glissement le long du chemin A*, police embarquée.
- [x] **HUD modulaire** : modules/panneaux remplis, persistance des préférences, redimensionnement généralisé, magnétisme.
- [ ] **HUD modulaire (suite)** : verrouillage de module, mini-carte enrichie, chat fonctionnel, raccourcis/cooldowns de barre, profils exploration/combat, échelle/haute lisibilité.

## Correctifs

- [x] **0.43.1** : durcissement HUD/raccourcis (suite de l'audit 0.43.0) : `BarreSortsObjets2` toujours instancié, bornes explicites de `barre_slot`/`barre_slot_mut`, suppression des panics gratuits dans les accès de modules.
- [x] **0.43.2** : persistance sortie du répertoire courant vers un répertoire de données utilisateur dédié (`src/chemins.rs`, surcharge `LITHORIA_DATA_DIR`, migration des anciens fichiers et repli de lecture).
- [x] **0.43.3** : découpage incrémental des gros fichiers de rendu (suite de l'audit 0.43.0) : infobulles sorties dans `src/rendu_infobulles.rs` (découpage de texte et positionnement mutualisés), modules HUD génériques et de combat sortis dans `src/rendu_modules.rs` ; signatures publiques et ordre de rendu inchangés, `moteur3d.rs` non touché.
- [x] **0.43.4** : extraction des grands panneaux restants de `src/rendu.rs` (suite de l'audit 0.43.0) : fiche, sorts, inventaire et chat dans `src/rendu_panneaux.rs`, barre de sorts dans `src/rendu_barres.rs` ; signatures publiques, visibilité et ordre de rendu inchangés, `rendu_frame.rs`, `moteur3d.rs` et Options > Raccourcis non touchés.
- [x] **0.43.5** : découpage incrémental de `src/rendu_frame.rs` (suite de l'audit 0.43.0) : `traiter_reseau` dans `src/rendu_frame_reseau.rs`, `dessiner_monde` dans `src/rendu_frame_monde.rs` ; signatures publiques et ordre de rendu inchangés, `moteur3d.rs` et Options > Raccourcis non touchés.
- [x] **0.43.6** : dégrossissage de `src/rendu_frame.rs` (suite de l'audit 0.43.0) : l'affichage des écrans d'entrée (titre, connexion, serveurs) sort dans `src/rendu_frame_hud.rs` ; signatures publiques et ordre de rendu inchangés, `moteur3d.rs` et Options > Raccourcis non touchés.
- [x] **0.44.0** : reprise de position et de carte entre deux connexions côté serveur : la carte courante et la position du héros sont persistées par compte (champs optionnels sur `Heros`), rechargées à la connexion avec repli sûr ; sauvegarde aux changements de carte, en fin de déplacement et à la déconnexion.

## Multijoueur (axe MMORPG — en cours)

- [x] **0.31.0** : serveur piloté par `SimState` (`PersistanceMemoire`), suppression de l'ancien salon PvP 2 joueurs, connexion client sur `127.0.0.1:7878`.
- [x] **0.32.0** : sorties de carte décidées par `SimState::verifier_sortie` et diffusées par le serveur ; persistance serveur configurable (`sauvegarde_serveur.json`).
- [x] **0.33.0** : visibilité monstre/combat et sorties en multijoueur, interpolation de déplacement, gestion explicite de la déconnexion serveur.
- [x] **0.34.0** : synchronisation complète du combat en `Mode::Multijoueur` (`EtatSim.combat` → `SimState.partie`), affichage fidèle des cases de placement, timeline, cibles de sorts et PA/PM/PO, masquage/désactivation des actions non autorisées hors phase ou hors tour.
- [x] **0.35.0** : purge des résidus de l'ancien mode multijoueur ; clic gauche aligné sur le mode local (placement, sorts, déplacement) ; clic droit retiré pour les sorts ; boutons `FinDeTour` envoient `Commande::FinDeTour` au serveur ; animation fluide du monstre via `monstre_visuel` interpolé.
- [x] **0.36.0** : architecture Always-Online pure (suppression de `Mode::Multijoueur` et du mode solo, serveur source de vérité, client via `client.envoyer_commande`) ; correction du déplacement bloqué à 3 cases en exploration ; écran-titre et écran de connexion au serveur (`Ecran::Titre/Serveurs/EnJeu`).
- [x] **0.36.1** : correction de la touche Espace qui ne permettait pas de passer son tour en combat (suppression de l'exécution locale prématurée, envoi de `Commande::FinDeTour` via le client avec gardes `Mode::Combat`, `!combat_termine`, `!chat_saisie_active`); test de non-régression serveur.
- [x] **0.36.2** : suppression complète de l'ancien mode éditeur de carte (toggle `E`, touches `Digit1`..`Digit4`, blocage du clic souris, curseur jaune, texte « E = éditeur », champs morts `mode_editeur`/`type_selectionne`/`cursor` sur `App`).
- [x] **0.36.3** : correction du spam du message de combat dans le chat (déduplication par tour/message dans `SimState::tick`, synchronisation de `message_seq` et `monstre_a_joue` via `EtatCombatReseau`, autorité locale désactivée côté client) ; vérification de la classe héros par défaut côté serveur (profil conservé côté serveur).
- [x] **0.36.4** : suppression de la déduplication agressive par tour/texte dans le chat de combat ; déduplication uniquement par séquence (`message_seq` / `chat_dernier_seq`) avec synchronisation après chaque commande et en fin de tick ; tests de non-régression (2 Boule de Feu, 2 « Case inaccessible. », répétition de séquence).
- [x] **0.36.5** : diagnostic et correction du déplacement IA du monstre limité à 2 PM en combat : l'IA consomme désormais ses PM de façon cohérente (recherche de la case atteignable la plus proche du héros) ; test de non-régression (monstre avec plus de 2 PM avance au-delà de 2 cases sur chemin libre).
- [x] **0.36.9** : vrai tirage aléatoire des cases de placement au lancement du combat (8 bleues + 8 rouges dans un rayon de 10 PO, disjointes, stockées dans `Partie` et propagées via `EtatCombatReseau`).
- [x] **0.40.0** : comptes avec mot de passe ; un `SimState` / héros chargé et sauvegardé par joueur côté serveur ; suppression du mode hors ligne.
- [x] **0.41.0** : voir les autres joueurs présents sur la même carte.
- [x] **0.42.0** : connexion au compte sur l'écran titre, puis choix du serveur.

## Limites à connaître

- [ ] Le mot de passe circule sans chiffrement : le jeu n'accepte donc qu'un serveur sur la même machine. À chiffrer avant toute mise en ligne.
- [ ] Se déconnecter en plein combat permet d'y échapper.
- [ ] Un échec de sauvegarde est signalé dans la console du serveur, pas au joueur.

## Encore vides (pas encore développés, ce ne sont pas des bugs)

- [ ] Les petits boutons sous « Fin de tour ».
- [ ] Les options Interface, Affichage et Son.
- [ ] Les textes des quêtes, du groupe et des altérations.

## Reste à faire (gros chantiers)

- [ ] **Combat à plusieurs** : chaque joueur combat encore seul.
- [ ] **Avant une mise en ligne** : chiffrement, limitation des messages et des connexions abusives, journaux, tests de charge, mesure des performances.
- [ ] **Contenu** : classes, sorts, monstres et cartes sont au stade du prototype.

## Contenu & monde (étapes 5–6)

- [ ] PNJ, dialogues, quêtes simples.
- [ ] Économie : marchands, monnaie.
- [ ] Plus de classes, sorts, monstres et boss de donjon.
- [ ] Audio original, zoom/cadrage caméra affiné, packaging (`.exe` / `.zip` / installeur).

## Liste d'attente (UI d'entrée & visibilité)

- [x] **Reprise de position** : « Jouer » doit reprendre à la position sauvegardée côté serveur.
- [ ] **Communication (étape 7)** : GIF/vidéo `wgpu` dans le `README.md`, lien Discord, devlogs courts (`r/rust_gamedev`, `r/indiegames`, `r/tacticalrpg`), releases GitHub / itch.io.
