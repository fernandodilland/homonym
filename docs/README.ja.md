# homonym

[English](../README.md) · [Español](README.es.md) · [Português](README.pt-BR.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · **日本語** · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/homonym?style=social&logo=rust)](https://crates.io/crates/homonym)
[![crates.io downloads](https://img.shields.io/crates/d/homonym?style=social&logo=rust)](https://crates.io/crates/homonym)
[![docs.rs](https://img.shields.io/docsrs/homonym?style=social&logo=docsdotrs)](https://docs.rs/homonym)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/homonym/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/homonym/actions/workflows/ci.yml)

同じ名前のファイルを、そのうちの一つだけを指す最も短いラベルで見分けられるようにします。

エディターで `main.rs` を二つ開いているときや、レポートに `__init__.py` が三つあるとき、それはどのファイルでしょうか。完全なパスは長すぎます。上のフォルダーを付けても、その名前まで同じことがあるので、いつも足りるとは限りません。

## 使い方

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

（「名前。タブに使う」、「見分けるための部分。たとえば灰色で表示する」という意味です）

パスが `Path` のときは、先に `to_string_lossy` を使ってください。[tabs.rs](../examples/tabs.rs) は、名前、コンテキスト、パスを次のように表示します。

```text
main.rs         app/…   app/src/main.rs
main.rs         web/…   web/src/main.rs
lib.rs                  web/src/lib.rs
README.md       .       README.md
README.md       docs    docs/README.md
notes.txt               notes.txt

expected model::Point, found shapes::Point
```

依存クレートはありません。

## 規則

- ほかのパスにない名前は、そのままにします。
- そうでなければ、同じ名前を持つほかのパスにはない、連続したフォルダーを、できるだけ少なく付けます。`…` は、一つ以上のフォルダーを表します。
- `src/main.rs` と `app/src/main.rs` があるとき、ラベル `src/main.rs` はどちらにも読めてしまいます。そこで、一つ目は `./src/main.rs` とします。これがパスの全体だという意味です。

## 上のフォルダーだけでは足りないのか

五つの公開リポジトリから作った、12 個以下のファイルのリストです。その中には、同じ名前のファイルがあります。リポジトリごとに 3,000 件のリストを使いました。

| リポジトリ | 上のフォルダーだけでは、まだ同じもの | 末尾からフォルダーを足す場合 | homonym の場合 |
|---|--:|--:|--:|
| vitali87/croft | 4.1% | 18.4 | 18.3 |
| gelenmedya/rustyfiles | 11.9% | 34.4 | 34.0 |
| microsoft/vscode | 24.3% | 32.2 | 28.8 |
| rust-lang/cargo | 26.4% | 23.4 | 21.9 |
| zed-industries/zed | 33.5% | 22.2 | 21.3 |

このクレートが解決するのは、最初の数値の列です。途中のフォルダーを省いても、ラベルは少ししか短くなりません。最後の二列は、ラベルの平均の文字数です。

同じ名前の 12 個のファイルのリストなら 17 µs、それぞれ 20 階層のフォルダーの中にある 10,000 個なら 0.15 秒かかります。

## このクレートがしないこと

- ラベルを決まった幅に切り詰めることはしません。そのためには [shrinkpath](https://crates.io/crates/shrinkpath) があります。
- 見るのは文字列だけです。ファイルを開いたりリンクをたどったりはせず、`..` もほかと同じフォルダーとして扱います。
- `README` と `readme` は二つの名前です。同じファイルかどうかを知るには、[samename](https://crates.io/crates/samename) を使ってください。
- ファイルを開いたり閉じたりすると、ほかのファイルのラベルが変わることがあります。

## テスト方法

- 120,000 件のリストを、Python で書いたモデルと比べました。このモデルは、それぞれのパスに付けられるラベルをすべて書き出し、人と同じように読んで、最も良いものを選びます。ラベルは同じでした。そのうち 2,500 件はテストに含まれています。
- 実行するたびに、2,000 件のランダムなリストで、それぞれのラベルが一つのパスとしてしか読めないことと、リストの順番がラベルに影響しないことを確認します。

## サポートする最小の Rust バージョン

Rust 1.88 です。依存クレートはありません。

## コントリビューション

バグ報告、アイデア、プルリクエストを歓迎します。まず [CONTRIBUTING.md](../CONTRIBUTING.md) をお読みください。質問には [Discussions](https://github.com/fernandodilland/homonym/discussions) をご利用ください。

## ライセンス

[homonym](https://github.com/fernandodilland/homonym) は [MIT ライセンス](../LICENSE)の下で公開されています。Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
