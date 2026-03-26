use anyhow::Result;
use itertools::Itertools;

use crate::combinators::{parse_assoc_html, Parse};
use crate::ingredient_html::IngredientHtml;
use crate::{book_path, file_paths_sorted};
use flavor_common::{read_paths_to_strings, strip_tags};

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

/// Initial ratchet value. Decrease this as combinator coverage improves.
/// When this reaches 0, all association strings parse successfully.
pub const KNOWN_ASSOC_ERROR_COUNT: usize = 2320;

/// Parses all association strings from the real ebook data.
/// Bypasses the ETL cache — always re-parses from source.
pub fn parse_all_assocs_from_book() -> Result<AssocParseReport> {
    let paths = file_paths_sorted(book_path())?;
    let strings = read_paths_to_strings(&paths)?;
    let (_, htmls) = IngredientHtml::parse_lines(&strings);

    let all_assocs: Vec<String> = htmls
        .iter()
        .flat_map(|html| {
            html.assocs
                .iter()
                .map(|a| preprocess_assoc(a))
        })
        .collect();

    Ok(parse_assocs(&all_assocs))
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

    #[test]
    fn test_assoc_parse_ratchet() {
        let report = parse_all_assocs_from_book().unwrap();

        // Write errors to debug file for agent/developer inspection
        flavor_common::debug_write_sorted(
            &report.errors,
            "etl/assocs.parsed.err.txt",
        )
        .unwrap();

        // Write successes for reference
        let oks: Vec<String> = report
            .successes
            .iter()
            .map(|(_, p)| p.names().iter().sorted().join(" | "))
            .unique()
            .collect();
        flavor_common::debug_write_sorted(
            &oks,
            "etl/assocs.parsed.ok.txt",
        )
        .unwrap();

        eprintln!(
            "Assoc parse: {} ok, {} unique errors, {} total",
            report.ok_count, report.err_count, report.total
        );

        assert!(
            report.err_count <= KNOWN_ASSOC_ERROR_COUNT,
            "Assoc parse errors increased: got {}, expected <= {}. \
             Check debug/etl/assocs.parsed.err.txt for details.",
            report.err_count,
            KNOWN_ASSOC_ERROR_COUNT,
        );
    }
}
