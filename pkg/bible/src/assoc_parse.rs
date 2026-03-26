use anyhow::Result;
use itertools::Itertools;

use crate::combinators::{parse_assoc_html, Parse};
use flavor_common::strip_tags;

/// Preprocesses a raw association HTML string for parsing:
/// strips HTML tags, lowercases, and removes ebook presentation artifacts
/// (leading `*`, curly quotes).
pub fn preprocess_assoc(raw: &str) -> String {
    let s = strip_tags(raw);
    let s = s.to_lowercase();
    let s = s.trim_start_matches('*');
    let s = s.replace('\u{201c}', "");
    let s = s.replace('\u{201d}', "");
    s.trim().to_string()
}

pub struct AssocParseReport {
    pub ok_count: usize,
    pub err_count: usize,
    pub total: usize,
    /// Each error string in the ~~X~~> format showing where parsing failed
    pub errors: Vec<String>,
    /// Successfully parsed results as (input_string, Parse) pairs
    pub successes: Vec<(String, Parse)>,
}

/// Parses a flat list of pre-stripped association strings and returns a report.
pub fn parse_assocs(assocs: &[String]) -> AssocParseReport {
    let results: Vec<(String, Result<Parse>)> = assocs
        .iter()
        .map(|s| (s.clone(), parse_assoc_html(s)))
        .collect();

    let mut errors = Vec::new();
    let mut successes = Vec::new();

    for (input, result) in results {
        match result {
            Ok(parse) => successes.push((input, parse)),
            Err(e) => errors.push(e.to_string()),
        }
    }

    let errors: Vec<String> = errors.into_iter().unique().collect();

    AssocParseReport {
        ok_count: successes.len(),
        err_count: errors.len(),
        total: assocs.len(),
        errors,
        successes,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_preprocess_strips_star() {
        assert_eq!("garlic", preprocess_assoc("*garlic"));
        assert_eq!("basil", preprocess_assoc("*basil"));
    }

    #[test]
    fn test_preprocess_strips_curly_quotes() {
        assert_eq!("bacon", preprocess_assoc("\u{201c}bacon\u{201d}"));
        assert_eq!("cheese", preprocess_assoc("\u{201c}cheese\u{201d}"));
    }

    #[test]
    fn test_preprocess_strips_tags_and_lowercases() {
        assert_eq!("garlic", preprocess_assoc("<strong>GARLIC</strong>"));
        assert_eq!("bell peppers", preprocess_assoc("<em>Bell Peppers</em>"));
    }

    #[test]
    fn test_preprocess_combined() {
        assert_eq!("bacon", preprocess_assoc("*<strong>\u{201c}BACON\u{201d}</strong>"));
    }

    #[test]
    fn test_preprocess_passthrough() {
        assert_eq!("almonds", preprocess_assoc("almonds"));
    }
}
