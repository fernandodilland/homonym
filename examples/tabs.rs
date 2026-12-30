//! The tabs of an editor, and the types of an error.

use homonym::labels;
use std::path::is_separator;

fn main() {
    let open = [
        "app/src/main.rs",
        "web/src/main.rs",
        "web/src/lib.rs",
        "README.md",
        "docs/README.md",
        "notes.txt",
    ];
    for (label, path) in labels(&open, is_separator).iter().zip(open) {
        println!(
            "{:<16}{:<8}{path}",
            label.name(),
            label.context().unwrap_or_default()
        );
    }

    let types = ["model::Point", "view::shapes::Point"];
    let names = labels(&types, |c| c == ':');
    println!("\nexpected {}, found {}", names[0], names[1]);
}
