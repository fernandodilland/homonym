# homonym

[English](../README.md) · [Español](README.es.md) · **Português** · [Français](README.fr.md) · [Deutsch](README.de.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/homonym?style=social&logo=rust)](https://crates.io/crates/homonym)
[![crates.io downloads](https://img.shields.io/crates/d/homonym?style=social&logo=rust)](https://crates.io/crates/homonym)
[![docs.rs](https://img.shields.io/docsrs/homonym?style=social&logo=docsdotrs)](https://docs.rs/homonym)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/homonym/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/homonym/actions/workflows/ci.yml)

Diferencia arquivos que têm o mesmo nome, com o rótulo mais curto que só pode ser de um deles.

Um editor com dois `main.rs` abertos, um relatório com três `__init__.py`: qual é qual? Os caminhos completos são
longos demais, e a pasta acima nem sempre basta, porque também pode ter o mesmo nome.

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

(“O nome, para a aba”, e “o que o diferencia, por exemplo em cinza”)

Se os caminhos são `Path`, use antes `to_string_lossy`. Isto é o que o [tabs.rs](../examples/tabs.rs) imprime, com o
nome, o contexto e o caminho:

```text
main.rs         app/…   app/src/main.rs
main.rs         web/…   web/src/main.rs
lib.rs                  web/src/lib.rs
README.md       .       README.md
README.md       docs    docs/README.md
notes.txt               notes.txt

expected model::Point, found shapes::Point
```

Ele não tem dependências.

## A regra

- Um nome que nenhum outro caminho tem fica sozinho.
- Caso contrário, ele leva o menor número de pastas seguidas que nenhum outro caminho com esse nome tem. O `…`
  representa uma ou mais pastas.
- Com `src/main.rs` e `app/src/main.rs`, o rótulo `src/main.rs` poderia ser de qualquer um dos dois. Por isso, o
  primeiro é `./src/main.rs`: é o caminho completo.

## A pasta acima não basta?

Estas são listas de 12 arquivos ou menos, alguns com o mesmo nome, de cinco repositórios públicos: 3.000 listas de
cada um.

| Repositório | Só com a pasta acima, continuam iguais | Pastas adicionadas a partir do fim | Com homonym |
|---|--:|--:|--:|
| vitali87/croft | 4,1% | 18,4 | 18,3 |
| gelenmedya/rustyfiles | 11,9% | 34,4 | 34,0 |
| microsoft/vscode | 24,3% | 32,2 | 28,8 |
| rust-lang/cargo | 26,4% | 23,4 | 21,9 |
| zed-industries/zed | 33,5% | 22,2 | 21,3 |

O que ele resolve está na primeira coluna. Tirar as pastas do meio encurta só um pouco o rótulo: as duas últimas
colunas são as letras do rótulo, em média.

Ele leva 17 µs com uma lista de 12 arquivos de mesmo nome, e 0,15 s com 10.000 deles em 20 pastas cada um.

## O que ele não faz

- Ele não corta o rótulo em uma largura. Para isso existe o [shrinkpath](https://crates.io/crates/shrinkpath).
- Ele só olha o texto: não abre arquivos nem segue links, e `..` é uma pasta como qualquer outra.
- `README` e `readme` são dois nomes. Para saber se são o mesmo arquivo, use o
  [samename](https://crates.io/crates/samename).
- Quando um arquivo é aberto ou fechado, os rótulos dos outros podem mudar.

## Como foi verificado

- 120.000 listas contra um modelo em Python que escreve todos os rótulos possíveis de cada caminho, lê cada um como
  uma pessoa leria e fica com o melhor: os mesmos rótulos. 2.500 dessas listas estão nos testes.
- Em 2.000 listas aleatórias a cada execução, cada rótulo só pode ser lido como um dos caminhos, e a ordem da lista
  não o muda.

## Versão mínima de Rust suportada

Rust 1.88. Ele não tem dependências.

## Como contribuir

Relatos de bugs, ideias e pull requests são bem-vindos. Leia primeiro o
[CONTRIBUTING.md](../CONTRIBUTING.md) e use as
[Discussions](https://github.com/fernandodilland/homonym/discussions) para perguntas.

## Licença

O [homonym](https://github.com/fernandodilland/homonym) é distribuído sob a [licença MIT](../LICENSE).
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
