# homonym

[English](../README.md) · [Español](README.es.md) · [Português](README.pt-BR.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [日本語](README.ja.md) · **简体中文**

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/homonym?style=social&logo=rust)](https://crates.io/crates/homonym)
[![crates.io downloads](https://img.shields.io/crates/d/homonym?style=social&logo=rust)](https://crates.io/crates/homonym)
[![docs.rs](https://img.shields.io/docsrs/homonym?style=social&logo=docsdotrs)](https://docs.rs/homonym)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/homonym/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/homonym/actions/workflows/ci.yml)

区分同名的文件，用的是只可能属于其中一个的最短标签。

编辑器里打开了两个 `main.rs`，一份报告里有三个 `__init__.py`：哪个是哪个？完整路径太长，而只加上一级文件夹并不总是够用，因为它也可能同名。

## 用法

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

（“名字，用于标签页”，以及“用来区分它的部分，例如显示为灰色”）

如果路径是 `Path`，请先使用 `to_string_lossy`。下面是 [tabs.rs](../examples/tabs.rs) 输出的内容，依次是名字、上下文和路径：

```text
main.rs         app/…   app/src/main.rs
main.rs         web/…   web/src/main.rs
lib.rs                  web/src/lib.rs
README.md       .       README.md
README.md       docs    docs/README.md
notes.txt               notes.txt

expected model::Point, found shapes::Point
```

它没有依赖项。

## 规则

- 如果没有其他路径使用同一个名字，就只显示名字。
- 否则，加上尽可能少的连续文件夹，而且同名的其他路径都没有这段文件夹。`…` 代表一个或多个文件夹。
- 对于 `src/main.rs` 和 `app/src/main.rs`，标签 `src/main.rs` 可能指其中任何一个。所以第一个写成 `./src/main.rs`：这就是完整路径。

## 只加上一级文件夹不够吗？

下面是来自五个公开仓库的文件列表，每个列表最多 12 个文件，其中有些同名：每个仓库 3,000 个列表。

| 仓库 | 只加上一级文件夹，仍然相同 | 从末尾开始添加文件夹 | 使用 homonym |
|---|--:|--:|--:|
| vitali87/croft | 4.1% | 18.4 | 18.3 |
| gelenmedya/rustyfiles | 11.9% | 34.4 | 34.0 |
| microsoft/vscode | 24.3% | 32.2 | 28.8 |
| rust-lang/cargo | 26.4% | 23.4 | 21.9 |
| zed-industries/zed | 33.5% | 22.2 | 21.3 |

它解决的问题就是第一列中的数字。去掉中间的文件夹，只会让标签稍微短一点：最后两列是标签的平均字符数。

对于 12 个同名文件的列表，它需要 17 µs；对于 10,000 个同名文件、每个位于 20 层文件夹中的列表，需要 0.15 s。

## 它不做什么

- 它不会把标签截成某个宽度。这可以用 [shrinkpath](https://crates.io/crates/shrinkpath)。
- 它只看文本：不打开文件，也不跟随链接，而且 `..` 和其他文件夹一样对待。
- `README` 和 `readme` 是两个名字。要知道它们是不是同一个文件，请使用 [samename](https://crates.io/crates/samename)。
- 打开或关闭一个文件时，其他文件的标签可能会改变。

## 它是如何检验的

- 用 120,000 个列表与一个 Python 模型对比，该模型会写出每个路径所有可能的标签，像人一样去读，然后选出最好的：得到的标签相同。其中 2,500 个列表收录在测试中。
- 每次运行使用 2,000 个随机列表，其中每个标签都只能读成一个路径，而且列表的顺序不会改变标签。

## 最低支持的 Rust 版本

Rust 1.88。它没有依赖项。

## 参与贡献

欢迎提交 bug 报告、想法和 pull request。请先阅读 [CONTRIBUTING.md](../CONTRIBUTING.md)，有问题请到 [Discussions](https://github.com/fernandodilland/homonym/discussions) 提问。

## 许可证

[homonym](https://github.com/fernandodilland/homonym) 基于 [MIT 许可证](../LICENSE)发布。Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland)。
