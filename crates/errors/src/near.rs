//! The names nearest to a word that purba does not know: the edits of rustc's
//! `edit_distance`, and the cutoff of a third of the word of its
//! `find_best_match_for_name_impl`.
//! <https://github.com/rust-lang/rust/blob/1.100.1/compiler/rustc_span/src/edit_distance.rs>

use std::fmt::Display;

/// The edits from `one` to `other`, character by character. An edit changes,
/// adds or drops one character, or swaps two neighbours, and no character moves
/// twice. Case counts.
#[must_use]
pub fn edits(one: &str, other: &str) -> usize {
    let one: Vec<char> = one.chars().collect();
    let other: Vec<char> = other.chars().collect();
    // `rows[i][j]` is the edits from the first `i` characters of `one` to the
    // first `j` characters of `other`.
    let mut rows: Vec<Vec<usize>> = (0..=one.len())
        .map(|i| {
            (0..=other.len())
                .map(|j| if i == 0 { j } else { i })
                .collect()
        })
        .collect();
    for (i, &letter) in one.iter().enumerate() {
        for (j, &against) in other.iter().enumerate() {
            let mut fewest = (rows[i][j + 1] + 1)
                .min(rows[i + 1][j] + 1)
                .min(rows[i][j] + usize::from(letter != against));
            if i > 0 && j > 0 && letter == other[j - 1] && one[i - 1] == against {
                fewest = fewest.min(rows[i - 1][j - 1] + 1);
            }
            rows[i + 1][j + 1] = fewest;
        }
    }
    rows[one.len()][other.len()]
}

/// Each of `names` that the fewest [`edits`] reach from `word`, at any
/// distance, in the order of `names`. A name given twice is one name.
#[must_use]
pub fn nearest<'a>(word: &str, names: &[&'a str]) -> Vec<&'a str> {
    let counted: Vec<(&str, usize)> = names
        .iter()
        .map(|&name| (name, edits(word, name)))
        .collect();
    let Some(fewest) = counted.iter().map(|&(_, count)| count).min() else {
        return Vec::new();
    };
    let mut tied: Vec<&str> = Vec::new();
    for (name, count) in counted {
        if count == fewest && !tied.contains(&name) {
            tied.push(name);
        }
    }
    tied
}

/// The [`nearest`] names, when they are at most ⌊max(n, 3) / 3⌋ edits from
/// `word`, whose characters number n; else none.
#[must_use]
pub fn near<'a>(word: &str, names: &[&'a str]) -> Vec<&'a str> {
    let most = word.chars().count().max(3) / 3;
    let tied = nearest(word, names);
    // Each tied name is as many edits away as the first.
    if tied.first().is_some_and(|name| edits(word, name) <= most) {
        tied
    } else {
        Vec::new()
    }
}

/// `names` joined as `a`, `a or b`, or `a, b or c`, or `None` when there is no
/// name.
#[must_use]
pub fn either(names: &[impl Display]) -> Option<String> {
    let (last, rest) = names.split_last()?;
    if rest.is_empty() {
        return Some(last.to_string());
    }
    let rest: Vec<String> = rest.iter().map(ToString::to_string).collect();
    Some(format!("{} or {last}", rest.join(", ")))
}
