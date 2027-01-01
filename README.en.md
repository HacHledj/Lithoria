# Lithoria

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://github.com/HacHledj/Lithoria/blob/main/mon-jeu-dragon/LICENSE)
[![Rust](https://img.shields.io/badge/Rust-2024-orange.svg)](https://www.rust-lang.org/)
[![Status: Alpha](https://img.shields.io/badge/status-alpha-red.svg)](https://github.com/HacHledj/Lithoria)

**3D turn-based tactical RPG, open source and free.**

Game in development (alpha). The content is original: names, images, texts and maps.
The rules, the data and the network do not depend on the rendering.

> **Project story** — Lithoria is coded by a mathematics teacher who develops
> his own 3D engine in Rust (wgpu) to create an open source tactical RPG.
> The engine is homemade, the rules are decoupled from the rendering.

## Preview

![Lithoria in action](lithoria.gif)

- Tactical combat on a grid.
- Spell and class system.
- Multiplayer (dedicated server).
- 100% original content.

## Project ambition

Lithoria aims to become an MMORPG: quests, dungeons, trade between players,
item drops, professions and a persistent world. This is a long-term ambition;
the project is in alpha and progresses step by step.

The game is currently in French. An English translation will come later,
with the ambition of being an international game.

## Objective and business model

Lithoria is planned for Steam, for free. The business model relies on selling
optional skins to support the project. No gameplay feature is locked behind a
payment.

## Project status (alpha)

What works:
- Tactical combat on a grid.
- Spell and class system.
- Multiplayer (dedicated server, basic).

In progress:
- 3D engine (wgpu) and rendering.
- Content (maps, monsters, spells).
- Interface and shortcuts.

Feedback and tests are welcome.

## Controls

- Mouse: movement, selection, spell casting (click).
- Shortcuts: configurable in the Options tab (menus, spells, end of turn).
- Keys do not cast spells: they select a spell, the click casts it.

## Prerequisites

- Rust (2024 edition)
- A graphics card compatible with wgpu

## Run the game

The game runs through a server: start it first, in one terminal.

```bash
cd mon-jeu-dragon
cargo run --bin serveur          # 127.0.0.1:7878
```

Then, in a second terminal:

```bash
cd mon-jeu-dragon
cargo run --bin mon-jeu-dragon
```

On first launch, create an account on the login screen.

Developer build ("Dev" class with every spell, separate accounts in `comptes_dev/`): add `--features dev` to both commands.

```bash
cargo run --features dev --bin serveur
cargo run --features dev --bin mon-jeu-dragon
```

## Check

```bash
cargo build
cargo test
```

## Structure

- `mon-jeu-dragon/src/` : Rust code (3D engine, game, network)
- `mon-jeu-dragon/data/` : classes, spells, monsters, maps, items (JSON)
- `mon-jeu-dragon/assets/fonts/` : embedded DejaVu Sans font (open source)

## Contributing

The project is in active development. Contributions are welcome: ideas for
spells, monsters, names, tests, visuals, game feedback. Open an issue or a
pull request on GitHub.

## License

Code and engine: MIT license (see `LICENSE` file).
You can use, modify and distribute the code, including in mods and commercial
projects. You must keep the copyright notice.
The code is provided "as is", without warranty.

Game assets (graphics, sounds, data, skins) are not under MIT. They remain
the property of the author (all rights reserved).

The DejaVu Sans font is under the Bitstream Vera license (commercial use
allowed, see `mon-jeu-dragon/assets/fonts/DejaVuSans.LICENSE.txt`).

## Contact

- Discord: coming soon
- GitHub issues: to report a bug or suggest an idea

---

*French version: [README.md](README.md)*
