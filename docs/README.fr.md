# homonym

[English](../README.md) · [Español](README.es.md) · [Português](README.pt-BR.md) · **Français** · [Deutsch](README.de.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/homonym?style=social&logo=rust)](https://crates.io/crates/homonym)
[![crates.io downloads](https://img.shields.io/crates/d/homonym?style=social&logo=rust)](https://crates.io/crates/homonym)
[![docs.rs](https://img.shields.io/docsrs/homonym?style=social&logo=docsdotrs)](https://docs.rs/homonym)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/homonym/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/homonym/actions/workflows/ci.yml)

Distingue les fichiers qui portent le même nom, avec l'étiquette la plus courte qui ne peut désigner que l'un d'eux.

Un éditeur avec deux `main.rs` ouverts, un rapport avec trois `__init__.py` : lequel est lequel ? Les chemins
complets sont trop longs, et le dossier parent ne suffit pas toujours, car il peut lui aussi porter le même nom.

## Utilisation

```sh
cargo add homonym
```

```rust
use std::path::is_separator;

let open = ["app/src/main.rs", "web/src/main.rs", "notes.txt"];
for label in homonym::labels(&open, is_separator) {
    println!("{label}");  // app/…/main.rs   web/…/main.rs   notes.txt
    label.name();          // "main.rs": the name, for the tab
    label.context();       // Some("app/…"): what tells it apart, for example in gray
}

homonym::labels(&types, |c| c == ':'); // `model::Point` and `shapes::Point`
```

(« Le nom, pour l'onglet », et « ce qui le distingue, par exemple en gris »)

Si les chemins sont des `Path`, utilisez d'abord `to_string_lossy`. Voici ce qu'affiche
[tabs.rs](../examples/tabs.rs), avec le nom, le contexte et le chemin :

```text
main.rs         app/…   app/src/main.rs
main.rs         web/…   web/src/main.rs
lib.rs                  web/src/lib.rs
README.md       .       README.md
README.md       docs    docs/README.md
notes.txt               notes.txt

expected model::Point, found shapes::Point
```

Il n'a aucune dépendance.

## La règle

- Un nom qu'aucun autre chemin ne porte reste seul.
- Sinon, il prend le plus petit nombre de dossiers consécutifs qu'aucun autre chemin portant ce nom ne contient. Le
  `…` remplace un ou plusieurs dossiers.
- Avec `src/main.rs` et `app/src/main.rs`, l'étiquette `src/main.rs` pourrait désigner l'un ou l'autre. Le premier
  devient donc `./src/main.rs` : c'est le chemin complet.

## Le dossier parent ne suffit-il pas ?

Voici des listes de 12 fichiers ou moins, dont certains portent le même nom, issues de cinq dépôts publics : 3 000
listes pour chacun.

| Dépôt | Avec le seul dossier parent, encore identiques | Dossiers ajoutés depuis la fin | Avec homonym |
|---|--:|--:|--:|
| vitali87/croft | 4,1 % | 18,4 | 18,3 |
| gelenmedya/rustyfiles | 11,9 % | 34,4 | 34,0 |
| microsoft/vscode | 24,3 % | 32,2 | 28,8 |
| rust-lang/cargo | 26,4 % | 23,4 | 21,9 |
| zed-industries/zed | 33,5 % | 22,2 | 21,3 |

Ce qu'il résout est dans la première colonne. Retirer les dossiers du milieu ne raccourcit qu'un peu l'étiquette :
les deux dernières colonnes donnent le nombre de lettres de l'étiquette, en moyenne.

Il prend 17 µs pour une liste de 12 fichiers du même nom, et 0,15 s pour 10 000 fichiers dans 20 dossiers chacun.

## Ce qu'il ne fait pas

- Il ne raccourcit pas l'étiquette à une largeur donnée. Pour cela, il y a
  [shrinkpath](https://crates.io/crates/shrinkpath).
- Il ne regarde que le texte : il n'ouvre pas les fichiers et ne suit pas les liens, et `..` est un dossier comme un
  autre.
- `README` et `readme` sont deux noms. Pour savoir si c'est le même fichier, utilisez
  [samename](https://crates.io/crates/samename).
- Quand un fichier est ouvert ou fermé, les étiquettes des autres peuvent changer.

## Comment il a été vérifié

- 120 000 listes par rapport à un modèle en Python qui écrit toutes les étiquettes possibles de chaque chemin, les
  lit comme une personne et garde la meilleure : les mêmes étiquettes. 2 500 de ces listes sont dans les tests.
- Dans 2 000 listes aléatoires à chaque exécution, chaque étiquette ne peut se lire que comme un seul des chemins, et
  l'ordre de la liste ne la change pas.

## Version minimale de Rust prise en charge

Rust 1.88. Il n'a aucune dépendance.

## Contribuer

Les signalements de bugs, les idées et les pull requests sont les bienvenus. Lisez d'abord
[CONTRIBUTING.md](../CONTRIBUTING.md), et utilisez les
[Discussions](https://github.com/fernandodilland/homonym/discussions) pour vos questions.

## Licence

[homonym](https://github.com/fernandodilland/homonym) est distribué sous la [licence MIT](../LICENSE).
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
