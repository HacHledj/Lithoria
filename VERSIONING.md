# Versionnage

Ce projet suit la norme internationale **Semantic Versioning (SemVer) 2.0.0**.

- Référence officielle : https://semver.org/
- Version française : https://semver.org/lang/fr/

## Format

`MAJEUR.MINEUR.PATCH`

- **MAJEUR** : changements non rétrocompatibles.
- **MINEUR** : ajouts de fonctionnalités rétrocompatibles.
- **PATCH** : corrections de bugs rétrocompatibles.

## Règles principales

- Une version publiée ne doit jamais être modifiée.
- La version `0.y.z` est pour le développement initial (API instable).
- La version `1.0.0` définit l'API publique stable.
- Les versions de pré-livraison s'écrivent avec un tiret : `1.0.0-alpha`.
- Les méta-données de construction s'écrivent avec un plus : `1.0.0+20260101`.

## Règles du projet

- La version est stockée dans `Cargo.toml`.
- Le build met à jour `Cargo.lock`.
- À chaque commit et push, la version est incrémentée (au moins `PATCH`).
- La version actuelle est `0.1.2`.