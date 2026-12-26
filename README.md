# Lithoria

Jeu de combat tactique tour par tour inspiré des mécaniques de Dofus.
Les règles, les données et le réseau ne dépendent pas du rendu.
Le contenu est original : noms, images, textes et cartes ne sont pas ceux de Dofus.

## Prérequis

- Rust (édition 2024)
- Une carte graphique compatible avec wgpu

## Lancer le jeu

```bash
cd mon-jeu-dragon
cargo run --bin mon-jeu-dragon
```

## Autres binaires

```bash
cargo run --bin serveur          # serveur multijoueur (127.0.0.1:7878)
cargo run --bin demo3d          # démo du moteur 3D
cargo run --bin moteur3d_test   # test du moteur 3D
```

## Vérifier

```bash
cargo build
cargo test
```

## Structure

- `mon-jeu-dragon/src/` : code Rust (moteur 3D, jeu, éditeur, réseau)
- `mon-jeu-dragon/data/` : classes, sorts, monstres, cartes, objets (JSON)
- `mon-jeu-dragon/assets/fonts/` : police DejaVu Sans embarquée (open source)

## Licence

Moteur et code : voir les licences des dépendances (MIT / Apache-2.0 / Zlib).
La police DejaVu Sans est sous licence Bitstream Vera (usage commercial autorisé,
voir `mon-jeu-dragon/assets/fonts/DejaVuSans.LICENSE.txt`).