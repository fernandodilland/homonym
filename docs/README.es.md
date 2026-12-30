# homonym

[English](../README.md) · **Español** · [Português](README.pt-BR.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/homonym?style=social&logo=rust)](https://crates.io/crates/homonym)
[![crates.io downloads](https://img.shields.io/crates/d/homonym?style=social&logo=rust)](https://crates.io/crates/homonym)
[![docs.rs](https://img.shields.io/docsrs/homonym?style=social&logo=docsdotrs)](https://docs.rs/homonym)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/homonym/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/homonym/actions/workflows/ci.yml)

Distingue archivos que se llaman igual, con la etiqueta más corta que solo puede ser de uno de ellos.

Un editor con dos `main.rs` abiertos, un reporte con tres `__init__.py`: ¿cuál es cuál? Las rutas completas son muy largas, y
la carpeta de arriba no siempre alcanza, porque también se puede llamar igual.

## Uso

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

(«El nombre, para la pestaña», y «lo que lo distingue, por ejemplo en gris»)

Si las rutas son `Path`, usa antes `to_string_lossy`. Esto imprime [tabs.rs](../examples/tabs.rs), con el nombre, el contexto
y la ruta:

```text
main.rs         app/…   app/src/main.rs
main.rs         web/…   web/src/main.rs
lib.rs                  web/src/lib.rs
README.md       .       README.md
README.md       docs    docs/README.md
notes.txt               notes.txt

expected model::Point, found shapes::Point
```

No tiene dependencias.

## La regla

- Un nombre que ninguna otra ruta tiene se queda solo.
- Si no, lleva las menos carpetas seguidas que ninguna otra ruta con ese nombre tenga. El `…` es por una o más carpetas.
- Con `src/main.rs` y `app/src/main.rs`, la etiqueta `src/main.rs` podría ser de las dos. Por eso la primera es
  `./src/main.rs`: es la ruta completa.

## ¿No basta con la carpeta de arriba?

Son listas de 12 archivos o menos, algunos con el mismo nombre, de cinco repositorios públicos: 3,000 listas de cada uno.

| Repositorio | Con solo la carpeta de arriba, siguen iguales | Agregando carpetas desde el final | Con homonym |
|---|--:|--:|--:|
| vitali87/croft | 4.1 % | 18.4 | 18.3 |
| gelenmedya/rustyfiles | 11.9 % | 34.4 | 34.0 |
| microsoft/vscode | 24.3 % | 32.2 | 28.8 |
| rust-lang/cargo | 26.4 % | 23.4 | 21.9 |
| zed-industries/zed | 33.5 % | 22.2 | 21.3 |

Lo que resuelve está en la primera columna. Quitar las carpetas de en medio acorta poco la etiqueta: las dos últimas columnas
son las letras de la etiqueta, en promedio.

Tarda 17 µs con una lista de 12 archivos que se llaman igual, y 0.15 s con 10,000 en 20 carpetas cada uno.

## Qué no hace

- No recorta la etiqueta a un ancho. Para eso está [shrinkpath](https://crates.io/crates/shrinkpath).
- Solo mira el texto: no abre archivos ni sigue enlaces, y `..` es una carpeta como cualquier otra.
- `README` y `readme` son dos nombres. Para saber si son el mismo archivo, usa
  [samename](https://crates.io/crates/samename).
- Al abrir o cerrar un archivo, las etiquetas de los demás pueden cambiar.

## Cómo se comprobó

- 120,000 listas contra un modelo en Python que escribe las etiquetas posibles de cada ruta, las lee como una persona y se
  queda con la mejor: las mismas etiquetas. 2,500 van en las pruebas.
- En 2,000 listas al azar en cada corrida, cada etiqueta solo se puede leer como una de las rutas, y el orden de la lista no la
  cambia.

## Versión mínima de Rust

Rust 1.88. No tiene dependencias.

## Cómo contribuir

Los reportes de errores, las ideas y los pull requests son bienvenidos. Primero lee
[CONTRIBUTING.md](../CONTRIBUTING.md), y usa
[Discussions](https://github.com/fernandodilland/homonym/discussions) para las preguntas.

## Licencia

[homonym](https://github.com/fernandodilland/homonym) se publica bajo la [licencia MIT](../LICENSE).
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
