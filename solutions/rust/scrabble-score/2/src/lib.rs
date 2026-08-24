use std::{collections::HashMap, sync::OnceLock};

static SCORES: OnceLock<HashMap<char, u64>> = OnceLock::new();
fn get_scores() -> &'static HashMap<char, u64> {
    SCORES.get_or_init(|| {
        [
            ("AEIOULNRST", 1),
            ("DG", 2),
            ("BCMP", 3),
            ("FHVWY", 4),
            ("K", 5),
            ("JX", 8),
            ("QZ", 10),
        ]
        .into_iter()
        .flat_map(|(letters, points)| letters.chars().map(move |c| (c, points)))
        .collect()
    })
}

/// Compute the Scrabble score for a word.
pub fn score(word: &str) -> u64 {
    let scores = get_scores();
    word.chars()
        .filter_map(|c| scores.get(&c.to_ascii_uppercase()))
        .sum()
}
