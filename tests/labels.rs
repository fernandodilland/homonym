//! Cases one by one, and any list.

use homonym::labels;
use proptest::prelude::*;

fn files(paths: &[&str]) -> Vec<String> {
    let labels = labels(paths, |c| c == '/' || c == '\\');
    labels.iter().map(ToString::to_string).collect()
}

fn contexts(paths: &[&str], separator: char) -> Vec<Option<String>> {
    let labels = labels(paths, |c| c == separator);
    labels.iter().map(homonym::Label::context).collect()
}

#[test]
fn known() {
    assert_eq!(
        files(&["app/src/main.rs", "web/src/main.rs", "notes.txt"]),
        ["app/…/main.rs", "web/…/main.rs", "notes.txt"]
    );
    assert_eq!(
        files(&["a/src/x.rs", "a/docs/x.rs"]),
        ["src/x.rs", "docs/x.rs"]
    );
    // `src/main.rs` alone could be of the two.
    assert_eq!(
        files(&["src/main.rs", "app/src/main.rs"]),
        ["./src/main.rs", "app/…/main.rs"]
    );
    assert_eq!(
        files(&["main.rs", "src/main.rs"]),
        ["./main.rs", "src/main.rs"]
    );
    // One folder does not say it, but two in a row do.
    assert_eq!(
        files(&["a/x/mod.rs", "b/x/mod.rs", "a/y/mod.rs"]),
        ["a/x/mod.rs", "b/x/mod.rs", "y/mod.rs"]
    );
}

#[test]
fn with_root() {
    assert_eq!(
        files(&["/etc/hosts", "/mnt/etc/hosts"]),
        ["/etc/hosts", "mnt/…/hosts"]
    );
    assert_eq!(
        files(&["/hosts", "hosts", "/a/hosts"]),
        ["/hosts", "./hosts", "a/hosts"]
    );
    assert_eq!(
        files(&["/etc/hosts", "etc/hosts"]),
        ["/etc/hosts", "./etc/hosts"]
    );
    assert_eq!(
        files(&[r"C:\etc\hosts", r"D:\etc\hosts", r"D:\old\C:\etc\hosts"]),
        [r"C:\etc\hosts", r"D:\etc\hosts", r"old\…\hosts"]
    );
    assert_eq!(
        files(&[r"src\main.rs", r"app\src\main.rs"]),
        [r".\src\main.rs", r"app\…\main.rs"]
    );
    // It is the same path without the `./`.
    assert_eq!(
        files(&["./src/main.rs", "app/src/main.rs"]),
        ["./src/main.rs", "app/…/main.rs"]
    );
    assert_eq!(
        files(&[r"\\server\a\x", r"\\other\a\x"]),
        [r"server\a\x", r"other\a\x"]
    );
    assert_eq!(
        files(&["https://a.com/x", "http://a.com/x"]),
        ["https:/…/x", "http:/…/x"]
    );
}

/// The separator can be any character.
#[test]
fn other_separators() {
    let found = labels(&["home›lamp", "work›lamp", "home›desk"], |c| c == '›');
    let found: Vec<_> = found.iter().map(ToString::to_string).collect();
    assert_eq!(found, ["home›lamp", "work›lamp", "desk"]);
}

#[test]
fn contexts_for_showing() {
    let paths = [
        "/hosts",
        "hosts",
        "/etc/hosts",
        "etc/hosts",
        "a/b/c/hosts",
        "x/b/c/hosts",
        "other",
    ];
    let expected = ["/", ".", "/etc", "./etc", "a/…", "x/…"];
    let found = contexts(&paths, '/');
    assert_eq!(found[..6], expected.map(|context| Some(context.to_owned())));
    assert_eq!(found[6], None);
    for (label, path) in labels(&paths, |c| c == '/').iter().zip(paths) {
        assert!(path.ends_with(label.name()) && !label.name().contains('/'));
    }
}

#[test]
fn not_files() {
    let types = [
        "Point",
        "model::Point",
        "app::model::Point",
        "app::view::Point",
        "Line",
    ];
    let found = labels(&types, |c| c == ':');
    let found: Vec<String> = found.iter().map(ToString::to_string).collect();
    assert_eq!(
        found,
        [
            "::Point",
            "::model::Point",
            "app::model::Point",
            "view::Point",
            "Line"
        ]
    );
    assert_eq!(contexts(&types[..3], ':')[0].as_deref(), Some("::"));
    assert_eq!(contexts(&types[..3], ':')[1].as_deref(), Some("::model"));
    let tables = labels(&["sales.users", "old.sales.users"], |c| c == '.');
    assert_eq!(tables[0].to_string(), ".sales.users");
    assert_eq!(tables[1].to_string(), "old.….users");
}

#[test]
fn written_in_another_way() {
    // The same path does not need to be told apart from itself.
    assert_eq!(files(&["a/b", "a//b", "a/./b", "./a/b", "a/b/"]), ["b"; 5]);
    assert_eq!(files(&["a/b", "/a/b"]), ["./a/b", "/a/b"]);
    assert_eq!(
        files(&["x//a//b", "x/c/b", "y/c/b/"]),
        ["a//b", "x/c/b", "y/c/b"]
    );
    // `..` is a folder as any other.
    assert_eq!(files(&["../b", "a/../b"]), ["./../b", "a/…/b"]);
}

/// Not even if the same path is written with more separators, or with others.
#[test]
fn the_order_does_not_change_them() {
    for (paths, expected) in [
        (
            ["ab/x///b/main.rs", "ab/x/b/main.rs", "x/q/b/main.rs"],
            ["x///b/main.rs", "x/b/main.rs", "q/b/main.rs"],
        ),
        (
            ["main.rs", r"b\main.rs", "a/main.rs"],
            ["./main.rs", r"b\main.rs", "a/main.rs"],
        ),
        (
            ["main.rs", "a//main.rs", "b/main.rs"],
            ["./main.rs", "a//main.rs", "b/main.rs"],
        ),
    ] {
        for order in [
            [0, 1, 2],
            [0, 2, 1],
            [1, 0, 2],
            [1, 2, 0],
            [2, 0, 1],
            [2, 1, 0],
        ] {
            assert_eq!(
                files(&order.map(|place| paths[place])),
                order.map(|place| expected[place])
            );
        }
    }
}

#[test]
fn borders() {
    assert_eq!(files(&[]), Vec::<String>::new());
    assert_eq!(files(&["a/b/c"]), ["c"]);
    assert_eq!(
        files(&["", "/", "//", ".", "", "a"]),
        ["", "/", "//", ".", "", "a"]
    );
    assert_eq!(files(&["é/ñ/x", "é/ü/x"]), ["ñ/x", "ü/x"]);
    // The size of the name of the folder is in letters, and not in bytes.
    assert_eq!(files(&["ñññ/k/aaaaa/z/x", "b/k/bbb/z/x"])[0], "ñññ/…/x");
}

/// Thousands of files with the same name and 20 folders.
#[test]
fn many() {
    let folder = |file: usize, level: usize| (file >> (level % 12)) & 1;
    let paths: Vec<String> = (0..4_096)
        .map(|file| {
            let folders: Vec<String> = (0..20)
                .map(|level| folder(file, level).to_string())
                .collect();
            format!("{}/x", folders.join("/"))
        })
        .collect();
    let mut found: Vec<String> = labels(&paths, |c| c == '/')
        .iter()
        .map(ToString::to_string)
        .collect();
    // It takes 12 folders in a row to know the file.
    assert!(found.iter().all(|label| label.split('/').count() <= 14));
    found.sort();
    found.dedup();
    assert_eq!(found.len(), paths.len());
}

/// If a person can think that the label is of this path.
fn can_be(label: &str, path: &str) -> bool {
    let parts: Vec<&str> = path.split('/').filter(|part| !part.is_empty()).collect();
    if let Some(whole) = label.strip_prefix("./") {
        return path == whole;
    }
    if label.starts_with('/') {
        return path == label;
    }
    match label.split_once("/…/") {
        Some((folders, name)) => {
            let folders: Vec<&str> = folders.split('/').collect();
            let (last, before) = parts.split_last().unwrap();
            *last == name
                && before
                    .windows(folders.len())
                    .any(|window| window == folders)
        }
        None => parts.ends_with(&label.split('/').collect::<Vec<_>>()),
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(2_000))]

    #[test]
    fn only_of_one(mut paths in prop::collection::vec("/?([abc]/){0,5}[mn]", 1..9)) {
        let found: Vec<String> = labels(&paths, |c| c == '/').iter().map(ToString::to_string).collect();
        for (label, path) in found.iter().zip(&paths) {
            for other in &paths {
                prop_assert_eq!(can_be(label, other), other == path, "{} {}", label, other);
            }
        }
        // The order does not change them.
        paths.reverse();
        let reversed: Vec<String> = labels(&paths, |c| c == '/').iter().rev().map(ToString::to_string).collect();
        prop_assert_eq!(found, reversed);
    }

    /// Also with more separators than needed, and with two kinds of them.
    #[test]
    fn any_order(mut paths in prop::collection::vec("[/\\\\]{0,2}([abc]{1,2}[/\\\\]{1,3}){0,4}[mn]", 1..7), turn in 0_usize..7) {
        let found = files(&paths.iter().map(String::as_str).collect::<Vec<_>>());
        let turn = turn % paths.len();
        paths.rotate_left(turn);
        let mut turned = files(&paths.iter().map(String::as_str).collect::<Vec<_>>());
        turned.rotate_right(turn);
        prop_assert_eq!(&found, &turned);
        paths.reverse();
        let mut reversed = files(&paths.iter().map(String::as_str).collect::<Vec<_>>());
        reversed.reverse();
        reversed.rotate_right(turn);
        prop_assert_eq!(found, reversed);
    }

    #[test]
    fn any_text(paths in prop::collection::vec("\\PC{0,12}|[/.:a]{0,9}", 0..6)) {
        for separator in ['/', '.', ':', 'a'] {
            let found = labels(&paths, |c| c == separator);
            prop_assert_eq!(found.len(), paths.len());
            for (label, path) in found.iter().zip(&paths) {
                prop_assert!(path.contains(label.name()));
                prop_assert!(label.to_string().ends_with(label.name()));
            }
        }
    }
}
