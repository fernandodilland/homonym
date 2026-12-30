//! Tells apart files with the same name, with the shortest label that can only be of one of them.
//!
//! ```
//! use std::path::is_separator;
//!
//! let open = ["app/src/main.rs", "web/src/main.rs", "notes.txt"];
//! let labels = homonym::labels(&open, is_separator);
//! assert_eq!(labels[0].to_string(), "app/…/main.rs");
//! assert_eq!(labels[1].to_string(), "web/…/main.rs");
//! assert_eq!(labels[2].to_string(), "notes.txt");
//!
//! // Or in two parts, to show them in two colors.
//! assert_eq!(labels[0].name(), "main.rs");
//! assert_eq!(labels[0].context().as_deref(), Some("app/…"));
//! assert_eq!(labels[2].context(), None);
//! ```
//!
//! # The rule
//!
//! A label is the name and some folders in a row that no other path with that name has. It has as few parts as possible,
//! then as few letters, and then the folders closer to the name. The `…` is for one or more folders.
//!
//! It is not enough that two labels are different. With `src/main.rs` and `app/src/main.rs`, the label `src/main.rs` could
//! be of the two. So the first one is `./src/main.rs`, which says that it is all the path.
//!
//! It takes a time that grows with the number of paths and, at worst, with the square of how many folders they have.

mod parts;

use parts::Parts;
use std::{collections::HashMap, fmt};

/// What to show for a path so that it is not confused with another one of the list.
///
/// As text it is all together, such as `app/…/main.rs`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Label<'a> {
    name: &'a str,
    /// The folders that are shown, as they were written, with the root if it is all the path.
    folders: &'a str,
    /// What there is between the folders and the name, such as `/` or `::`.
    separator: &'a str,
    kind: Kind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    /// No other path has this name.
    Alone,
    /// The folders are just before the name.
    Next,
    /// There is something between the folders and the name.
    Far,
    /// All the path, because it is also the end of another one.
    Whole {
        /// It starts at the root, or in a drive, so there is nothing to add.
        has_root: bool,
    },
}

impl<'a> Label<'a> {
    /// The name, which is the last part of the path.
    #[must_use]
    pub const fn name(&self) -> &'a str {
        self.name
    }

    /// What to show next to the name, for example in gray, or nothing if no other path has that name.
    ///
    /// It is `src` for `src/main.rs`, `app/…` for `app/…/main.rs`, and `./src` or `.` if the path is also the end of
    /// another one.
    #[must_use]
    pub fn context(&self) -> Option<String> {
        let Self {
            folders, separator, ..
        } = self;
        match self.kind {
            Kind::Alone => None,
            Kind::Next | Kind::Whole { has_root: true } => Some((*folders).to_owned()),
            Kind::Far => Some(format!("{folders}{separator}…")),
            Kind::Whole { has_root: false } => {
                let here = if self.is_of_files() { "." } else { "" };
                let between = if self.is_of_files() && folders.is_empty() {
                    ""
                } else {
                    separator
                };
                Some(format!("{here}{between}{folders}"))
            }
        }
    }

    /// `./main.rs` is known by all, but `.::Point` is not.
    fn is_of_files(&self) -> bool {
        self.separator.starts_with(['/', '\\'])
    }
}

impl fmt::Display for Label<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(context) = self.context() {
            f.write_str(&context)?;
            if !context.ends_with(self.separator) {
                f.write_str(self.separator)?;
            }
        }
        f.write_str(self.name)
    }
}

/// The label of each path, in the same order.
///
/// `is_separator` says where the parts are cut: [`std::path::is_separator`] for files, `|c| c == ':'` for `a::b::Name`, or
/// `|c| c == '.'` for `schema.table`. Several together are one.
///
/// The same path twice has the same label, and the order of the list does not change them. A path is only its text: it does
/// not matter if the file exists, and `..` is a folder as any other.
pub fn labels<'a, T: AsRef<str>>(
    paths: &'a [T],
    is_separator: impl Fn(char) -> bool,
) -> Vec<Label<'a>> {
    let paths: Vec<Parts> = paths
        .iter()
        .map(|path| Parts::new(path.as_ref(), &is_separator))
        .collect();
    // For the paths that are only a name. Not the first one of the list, because the order cannot change the labels.
    let separator = paths
        .iter()
        .map(|path| path.separator)
        .filter(|separator| !separator.is_empty())
        .min()
        .unwrap_or_default();

    // The different paths that have each name.
    let mut names: HashMap<&str, Vec<&Parts>> = HashMap::new();
    let mut places = HashMap::new();
    for path in &paths {
        let same = names.entry(path.name).or_default();
        places.entry(path).or_insert_with(|| {
            same.push(path);
            same.len() - 1
        });
    }
    let found: HashMap<&str, Vec<Option<Found>>> = names
        .into_iter()
        .filter(|(_, same)| same.len() > 1)
        .map(|(name, same)| (name, shortest(&same)))
        .collect();

    let label = |path: &Parts<'a>| {
        let (folders, kind) = match found.get(path.name).map(|found| found[places[path]]) {
            None => ("", Kind::Alone),
            Some(None) => (
                path.text_before_name(),
                Kind::Whole {
                    has_root: path.has_root(),
                },
            ),
            Some(Some(Found { from, count, .. })) => {
                let is_next = from + count == path.folders.len();
                let kind = if is_next { Kind::Next } else { Kind::Far };
                (path.text(from, count), kind)
            }
        };
        let own = if path.separator.is_empty() {
            separator
        } else {
            path.separator
        };
        Label {
            name: path.name,
            folders,
            separator: own,
            kind,
        }
    };
    paths.iter().map(label).collect()
}

/// Some folders in a row of a path that no other one has. The first is the best: it has fewer parts, counting `…` as one,
/// then fewer letters, and then it is closer to the name. The separators do not count, because with the same parts there
/// are as many, and a path can be written with more of them.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Found {
    parts: usize,
    letters: usize,
    from_the_end: usize,
    from: usize,
    count: usize,
}

/// Which path has some folders in a row.
#[derive(Clone, Copy, Default)]
struct Owners {
    /// In any place.
    any: Owner,
    /// Just before the name.
    next: Owner,
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum Owner {
    #[default]
    Nobody,
    One(usize),
    Several,
}

impl Owner {
    fn add(&mut self, path: usize) {
        *self = match *self {
            Self::Nobody => Self::One(path),
            Self::One(one) if one == path => Self::One(one),
            _ => Self::Several,
        };
    }
}

/// The best folders for each path, or nothing if all of its folders are also the end of another path.
///
/// It looks at one folder of all the paths, then at two in a row, and so on until all of them have an answer.
fn shortest(paths: &[&Parts]) -> Vec<Option<Found>> {
    let mut best: Vec<Option<Found>> = vec![None; paths.len()];
    // The number of the row of folders that starts in each folder of each path. The same number is the same folders.
    let mut rows: Vec<Vec<usize>> = paths
        .iter()
        .map(|path| vec![0; path.folders.len()])
        .collect();
    let deepest = rows.iter().map(Vec::len).max().unwrap_or(0);
    for count in 1..=deepest {
        let mut numbers: HashMap<(usize, &str), usize> = HashMap::new();
        let mut owners: Vec<Owners> = Vec::new();
        for (place, (path, rows)) in paths.iter().zip(&mut rows).enumerate() {
            rows.truncate((path.folders.len() + 1).saturating_sub(count));
            let last = rows.len().saturating_sub(1);
            for (from, row) in rows.iter_mut().enumerate() {
                let new = numbers.len();
                *row = *numbers
                    .entry((*row, path.folder(from + count - 1)))
                    .or_insert(new);
                if *row == owners.len() {
                    owners.push(Owners::default());
                }
                owners[*row].any.add(place);
                if from == last {
                    owners[*row].next.add(place);
                }
            }
        }
        let mut is_complete = true;
        for (place, (path, rows)) in paths.iter().zip(&rows).enumerate() {
            for (from, &row) in rows.iter().enumerate() {
                let from_the_end = rows.len() - 1 - from;
                let is_next = from_the_end == 0;
                let owner = if is_next {
                    owners[row].next
                } else {
                    owners[row].any
                };
                if owner == Owner::One(place) {
                    let found = Found {
                        parts: count + usize::from(!is_next),
                        letters: path.letters(from, count) + usize::from(!is_next),
                        from_the_end,
                        from,
                        count,
                    };
                    best[place] = Some(best[place].map_or(found, |best| best.min(found)));
                }
            }
            // With more folders there cannot be fewer parts than `count + 1`.
            is_complete &= rows.len() <= 1 || best[place].is_some_and(|best| best.parts <= count);
        }
        if is_complete {
            break;
        }
    }
    best
}
