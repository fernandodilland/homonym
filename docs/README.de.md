# homonym

[English](../README.md) · [Español](README.es.md) · [Português](README.pt-BR.md) · [Français](README.fr.md) · **Deutsch** · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/homonym?style=social&logo=rust)](https://crates.io/crates/homonym)
[![crates.io downloads](https://img.shields.io/crates/d/homonym?style=social&logo=rust)](https://crates.io/crates/homonym)
[![docs.rs](https://img.shields.io/docsrs/homonym?style=social&logo=docsdotrs)](https://docs.rs/homonym)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/homonym/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/homonym/actions/workflows/ci.yml)

Macht gleichnamige Dateien unterscheidbar, mit der kürzesten Beschriftung, die nur zu einer von ihnen gehören
kann.

Ein Editor mit zwei offenen `main.rs`, ein Bericht mit drei `__init__.py`: Welche ist welche? Die vollständigen
Pfade sind zu lang, und der Ordner darüber reicht nicht immer, weil auch er gleich heißen kann.

## Verwendung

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

(„Der Name, für den Tab“ und „was ihn unterscheidet, zum Beispiel in Grau“)

Sind die Pfade vom Typ `Path`, rufe vorher `to_string_lossy` auf. Das gibt [tabs.rs](../examples/tabs.rs) aus, mit
Name, Kontext und Pfad:

```text
main.rs         app/…   app/src/main.rs
main.rs         web/…   web/src/main.rs
lib.rs                  web/src/lib.rs
README.md       .       README.md
README.md       docs    docs/README.md
notes.txt               notes.txt

expected model::Point, found shapes::Point
```

Es hat keine Abhängigkeiten.

## Die Regel

- Ein Name, den kein anderer Pfad hat, bleibt allein stehen.
- Sonst bekommt er möglichst wenige aufeinanderfolgende Ordner, die kein anderer Pfad mit diesem Namen hat. Das
  `…` steht für einen oder mehrere Ordner.
- Bei `src/main.rs` und `app/src/main.rs` könnte die Beschriftung `src/main.rs` zu beiden gehören. Deshalb heißt
  die erste `./src/main.rs`: Das ist der ganze Pfad.

## Reicht der Ordner darüber nicht?

Das sind Listen mit höchstens 12 Dateien, manche davon gleichnamig, aus fünf öffentlichen Repositorys: je 3.000
Listen.

| Repository | Nur mit dem Ordner darüber, immer noch gleich | Ordner vom Ende her ergänzt | Mit homonym |
|---|--:|--:|--:|
| vitali87/croft | 4,1 % | 18,4 | 18,3 |
| gelenmedya/rustyfiles | 11,9 % | 34,4 | 34,0 |
| microsoft/vscode | 24,3 % | 32,2 | 28,8 |
| rust-lang/cargo | 26,4 % | 23,4 | 21,9 |
| zed-industries/zed | 33,5 % | 22,2 | 21,3 |

Was es löst, steht in der ersten Spalte. Die Ordner in der Mitte wegzulassen, macht die Beschriftung nur wenig
kürzer: Die letzten beiden Spalten sind die Zeichen der Beschriftung, im Durchschnitt.

Es braucht 17 µs für eine Liste mit 12 gleichnamigen Dateien und 0,15 s für 10.000 davon in je 20 Ordnern.

## Was es nicht macht

- Es kürzt die Beschriftung nicht auf eine Breite. Dafür gibt es
  [shrinkpath](https://crates.io/crates/shrinkpath).
- Es schaut nur auf den Text: Es öffnet keine Dateien und folgt keinen Links, und `..` ist ein Ordner wie jeder
  andere.
- `README` und `readme` sind zwei Namen. Um zu erfahren, ob sie dieselbe Datei sind, nimm
  [samename](https://crates.io/crates/samename).
- Wird eine Datei geöffnet oder geschlossen, können sich die Beschriftungen der anderen ändern.

## Wie es geprüft wurde

- 120.000 Listen gegen ein Modell in Python, das alle möglichen Beschriftungen jedes Pfads schreibt, sie wie ein
  Mensch liest und die beste nimmt: dieselben Beschriftungen. 2.500 davon sind in den Tests.
- In 2.000 zufälligen Listen bei jedem Lauf lässt sich jede Beschriftung nur als einer der Pfade lesen, und die
  Reihenfolge der Liste ändert sie nicht.

## Minimal unterstützte Rust-Version

Rust 1.88. Es hat keine Abhängigkeiten.

## Mitwirken

Fehlerberichte, Ideen und Pull Requests sind willkommen. Lies zuerst [CONTRIBUTING.md](../CONTRIBUTING.md) und
nutze die [Discussions](https://github.com/fernandodilland/homonym/discussions) für Fragen.

## Lizenz

[homonym](https://github.com/fernandodilland/homonym) wird unter der [MIT-Lizenz](../LICENSE) veröffentlicht.
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
