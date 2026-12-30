//! A path and where its folders are.

use std::hash::{Hash, Hasher};

/// Two are equal if they are the same path, written with more or fewer separators.
#[derive(Debug)]
pub struct Parts<'a> {
    path: &'a str,
    pub name: &'a str,
    /// Where each folder starts and ends.
    pub folders: Vec<(usize, usize)>,
    /// The one just before the name, or empty if there is none.
    pub separator: &'a str,
    starts_with_separator: bool,
}

impl<'a> Parts<'a> {
    pub fn new(path: &'a str, is_separator: impl Fn(char) -> bool) -> Self {
        let mut folders = Vec::new();
        let mut start = 0;
        for (at, c) in path.char_indices() {
            if is_separator(c) {
                folders.push((start, at));
                start = at + c.len_utf8();
            }
        }
        folders.push((start, path.len()));
        // `a//b` and `a/./b` are `a/b`.
        folders.retain(|&(start, end)| !matches!(&path[start..end], "" | "."));

        let Some((start, end)) = folders.pop() else {
            // Such as `/`. It does not have a name, so it is shown as it is.
            return Self {
                path,
                name: path,
                folders,
                separator: "",
                starts_with_separator: false,
            };
        };
        let before = path[..start].trim_end_matches(&is_separator);
        Self {
            path,
            name: &path[start..end],
            folders,
            separator: &path[before.len()..start],
            starts_with_separator: path.starts_with(is_separator),
        }
    }

    pub fn folder(&self, index: usize) -> &'a str {
        let (start, end) = self.folders[index];
        &self.path[start..end]
    }

    /// Several folders in a row, as they were written.
    pub fn text(&self, from: usize, count: usize) -> &'a str {
        &self.path[self.folders[from].0..self.folders[from + count - 1].1]
    }

    /// How many letters several folders in a row have, without what separates them.
    pub fn letters(&self, from: usize, count: usize) -> usize {
        (from..from + count)
            .map(|index| self.folder(index).chars().count())
            .sum()
    }

    /// All before the name, without the last separator if there is something else.
    pub fn text_before_name(&self) -> &'a str {
        let start = if self.starts_with_separator {
            0
        } else {
            self.folders.first().map_or(0, |folder| folder.0)
        };
        match self.folders.last() {
            Some(&(_, end)) => &self.path[start..end],
            None if self.starts_with_separator => self.separator,
            None => "",
        }
    }

    /// It starts with `/`, `C:` or `https:`.
    pub fn has_root(&self) -> bool {
        self.starts_with_separator || (!self.folders.is_empty() && self.folder(0).ends_with(':'))
    }

    fn all(&self) -> impl Iterator<Item = &'a str> {
        let folders = self
            .folders
            .iter()
            .map(|&(start, end)| &self.path[start..end]);
        folders.chain([self.name])
    }
}

impl PartialEq for Parts<'_> {
    fn eq(&self, other: &Self) -> bool {
        self.starts_with_separator == other.starts_with_separator && self.all().eq(other.all())
    }
}

impl Eq for Parts<'_> {}

impl Hash for Parts<'_> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.starts_with_separator.hash(state);
        self.all().for_each(|part| part.hash(state));
    }
}
