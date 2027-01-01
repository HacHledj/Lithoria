# Lithoria

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://github.com/HacHledj/Lithoria/blob/main/mon-jeu-dragon/LICENSE)
[![Rust](https://img.shields.io/badge/Rust-2024-orange.svg)](https://www.rust-lang.org/)
[![Status: Alpha](https://img.shields.io/badge/status-alpha-red.svg)](https://github.com/HacHledj/Lithoria)

**RPG tactique tour par tour en 3D, open source et gratuit.**

Jeu en développement (alpha). Le contenu est original : noms, images, textes et cartes.
Les règles, les données et le réseau ne dépendent pas du rendu.

> **Histoire du projet** — Lithoria est codé par un professeur de mathématiques
> qui développe son propre moteur 3D en Rust (wgpu) pour créer un RPG tactique
> open source. Le moteur est maison, les règles sont découplées du rendu.

## Aperçu

![Lithoria en action](lithoria.gif)

- Combat tactique sur grille.
- Système de sorts et de classes.
- Multijoueur (serveur dédié).
- Contenu 100 % original.

## Prérequis

- Rust (édition 2024)
- Une carte graphique compatible avec wgpu

## Lancer le jeu

Le jeu passe par un serveur : lance-le d'abord, dans un premier terminal.

```bash
cd mon-jeu-dragon
cargo run --bin serveur          # 127.0.0.1:7878
```

Puis, dans un second terminal :

```bash
cd mon-jeu-dragon
cargo run --bin mon-jeu-dragon
```

Au premier lancement, crée un compte sur l'écran titre, puis choisis le serveur et clique sur « Jouer ».

Version développeur (classe « Dev » avec tous les sorts, comptes séparés dans `comptes_dev/`) : ajoute `--features dev` aux deux commandes.

```bash
cargo run --features dev --bin serveur
cargo run --features dev --bin mon-jeu-dragon
```

## Vérifier

```bash
cargo build
cargo test
```

## Structure

- `mon-jeu-dragon/src/` : code Rust (moteur 3D, jeu, réseau)
- `mon-jeu-dragon/data/` : classes, sorts, monstres, cartes, objets (JSON)
- `mon-jeu-dragon/assets/fonts/` : police DejaVu Sans embarquée (open source)

## Ambition du projet

Lithoria vise à devenir un MMORPG : quêtes, donjons, commerce entre joueurs,
drop d'objets, métiers et monde persistant. C'est une ambition à long terme ;
le projet est en alpha et avance étape par étape.

Le jeu est pour l'instant en français. Une traduction anglaise viendra plus
tard, dans l'ambition d'être un jeu international.

## Objectif et modèle économique

Lithoria est prévu sur Steam, gratuit. Le modèle économique repose sur la
vente de skins optionnels pour soutenir le projet. Aucune fonctionnalité de
jeu n'est bloquée derrière un paiement.

## État du projet (alpha)

Ce qui fonctionne :
- Combat tactique sur grille.
- Système de sorts et de classes.
- Multijoueur (serveur dédié, basique).

En cours :
- Moteur 3D (wgpu) et rendu.
- Contenu (cartes, monstres, sorts).
- Interface et raccourcis.

Les retours et tests sont les bienvenus.

## Contrôles

- Souris : déplacement, sélection, lancement des sorts (clic).
- Raccourcis : configurables dans l'onglet Options (menus, sorts, fin de tour).
- Les touches ne lancent pas les sorts : elles sélectionnent un sort, le clic le lance.

## Contribuer

Le projet est en développement actif. Les contributions sont bienvenues :
idées de sorts, de monstres, de noms, tests, visuels, retours de jeu.
Ouvrez une issue ou une pull request sur GitHub.

## Licence

Code et moteur : licence MIT (voir fichier `LICENSE`).
Tu peux utiliser, modifier et distribuer le code, y compris dans des mods et
projets commerciaux. Tu dois garder la notice de copyright.
Le code est fourni "tel quel", sans garantie.

Les assets du jeu (graphismes, sons, données, skins) ne sont pas sous MIT.
Ils restent la propriété de l'auteur (tous droits réservés).

La police DejaVu Sans est sous licence Bitstream Vera (usage commercial autorisé,
voir `mon-jeu-dragon/assets/fonts/DejaVuSans.LICENSE.txt`).

## Contact

- Discord : à venir
- Issues GitHub : pour signaler un bug ou proposer une idée

---

*English version: [README.en.md](README.en.md)*
