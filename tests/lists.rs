//! Against a model in Python, which writes all the possible labels, reads them as a person, and takes the best.

use homonym::labels;

#[test]
fn model() {
    let mut count = 0;
    let mut wrong = Vec::new();
    for line in include_str!("data/lists.txt").lines() {
        let (paths, expected) = line.split_once('\t').unwrap();
        let paths: Vec<&str> = paths.split('|').collect();
        let found: Vec<String> = labels(&paths, |c| c == '/')
            .iter()
            .map(ToString::to_string)
            .collect();
        count += 1;
        if found.join("|") != expected {
            wrong.push((paths, expected, found));
        }
    }
    assert!(count >= 2_500);
    assert!(
        wrong.is_empty(),
        "{} of {count}: {:#?}",
        wrong.len(),
        &wrong[..wrong.len().min(9)]
    );
}
