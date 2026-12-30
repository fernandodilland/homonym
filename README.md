# homonym

**English** · [Español](docs/README.es.md) · [Português](docs/README.pt-BR.md) · [Français](docs/README.fr.md) · [Deutsch](docs/README.de.md) · [日本語](docs/README.ja.md) · [简体中文](docs/README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](LICENSE)
[![crates.io version](https://img.shields.io/crates/v/homonym?style=social&logo=rust)](https://crates.io/crates/homonym)
[![crates.io downloads](https://img.shields.io/crates/d/homonym?style=social&logo=rust)](https://crates.io/crates/homonym)
[![docs.rs](https://img.shields.io/docsrs/homonym?style=social&logo=docsdotrs)](https://docs.rs/homonym)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/homonym/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/homonym/actions/workflows/ci.yml)

Tells apart files with the same name, with the shortest label that can only be of one of them.

An editor with two `main.rs` open, a report with three `__init__.py`: which one is it? The complete paths are too long, and
the folder above is not always enough, because it can also have the same name.

## Usage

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

If the paths are `Path`, use `to_string_lossy` first. This is what [tabs.rs](examples/tabs.rs) prints, with the name, the
context and the path:

```text
main.rs         app/…   app/src/main.rs
main.rs         web/…   web/src/main.rs
lib.rs                  web/src/lib.rs
README.md       .       README.md
README.md       docs    docs/README.md
notes.txt               notes.txt

expected model::Point, found shapes::Point
```

It does not have dependencies.

## The rule

- A name that no other path has stays alone.
- If not, it takes the fewest folders in a row that no other path with that name has. The `…` is for one or more folders.
- With `src/main.rs` and `app/src/main.rs`, the label `src/main.rs` could be of the two. So the first one is
  `./src/main.rs`: it is all the path.

## Is the folder above not enough?

These are lists of 12 files or fewer, some of them with the same name, from five public repositories: 3,000 lists of each
one.

| Repository | With only the folder above, still the same | Folders added from the end | With homonym |
|---|--:|--:|--:|
| vitali87/croft | 4.1 % | 18.4 | 18.3 |
| gelenmedya/rustyfiles | 11.9 % | 34.4 | 34.0 |
| microsoft/vscode | 24.3 % | 32.2 | 28.8 |
| rust-lang/cargo | 26.4 % | 23.4 | 21.9 |
| zed-industries/zed | 33.5 % | 22.2 | 21.3 |

What it solves is in the first column. Taking out the folders in the middle makes the label only a little shorter: the last
two columns are the letters of the label, on average.

It takes 17 µs for a list of 12 files with the same name, and 0.15 s for 10,000 of them in 20 folders each.

## What it does not do

- It does not cut the label to a width. For that there is [shrinkpath](https://crates.io/crates/shrinkpath).
- It only looks at the text: it does not open files nor follow links, and `..` is a folder as any other.
- `README` and `readme` are two names. To know if they are the same file, use
  [samename](https://crates.io/crates/samename).
- When a file is opened or closed, the labels of the others can change.

## How it was checked

- 120,000 lists against a model in Python that writes all the possible labels of each path, reads them as a person, and
  takes the best: the same labels. 2,500 of them are in the tests.
- In 2,000 random lists in each run, each label can only be read as one of the paths, and the order of the list does not
  change it.

## Minimum supported Rust version

Rust 1.88. It does not have dependencies.

## Contributing

Bug reports, ideas and pull requests are welcome. Read
[CONTRIBUTING.md](CONTRIBUTING.md) first, and use
[Discussions](https://github.com/fernandodilland/homonym/discussions) for questions.

## License

[homonym](https://github.com/fernandodilland/homonym) is released under the [MIT license](LICENSE).
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
