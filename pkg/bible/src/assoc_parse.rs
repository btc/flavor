use anyhow::Result;
use itertools::Itertools;

use crate::combinators::{parse_assoc_html, Parse};
use crate::ingredient_html::IngredientHtml;
use crate::{book_path, file_paths_sorted};
use flavor_common::{read_paths_to_strings, strip_tags};

/// Preprocesses a raw association HTML string for parsing:
/// strips HTML tags, lowercases, and removes ebook presentation artifacts
/// (leading `*`, curly quotes, region-prefix parens, bracket qualifiers).
pub fn preprocess_assoc(raw: &str) -> String {
    let s = strip_tags(raw);
    let s = s.to_lowercase();
    let s = s.replace('\u{201c}', "");
    let s = s.replace('\u{201d}', "");
    let s = s.trim().to_string();
    // Strip leading `*` after trimming (some entries have leading whitespace before `*`)
    let s = s.trim_start_matches('*').trim_start().to_string();
    // Strip leading parenthesized region qualifiers: "(northern) indian cuisine" → "indian cuisine"
    // Also handles "(central and northern) european cuisines", "(native and north) american cuisines"
    let s = strip_leading_delimited(s, '(', ')');
    // Strip leading bracketed qualifiers: "[eastern] mediterranean cuisines" → "mediterranean cuisines"
    let s = strip_leading_delimited(s, '[', ']');
    // Strip mid-string parenthetical country/region qualifiers:
    // "southwestern (u.s.) cuisine" → "southwestern cuisine"
    // "provençal (french) cuisine" → "provençal cuisine"
    let s = strip_mid_paren_qualifier(&s);
    s
}

/// Strips a leading `<open>...<close> ` pattern from the string.
/// E.g. "(northern) indian cuisine" → "indian cuisine"
fn strip_leading_delimited(s: String, open: char, close: char) -> String {
    if s.starts_with(open) {
        if let Some(idx) = s.find(close) {
            let rest = s[idx + close.len_utf8()..].trim_start();
            if !rest.is_empty() {
                return rest.to_string();
            }
        }
    }
    s // moved, no clone on passthrough
}

/// Removes parenthetical country/region qualifiers that appear mid-string.
/// e.g. "southwestern (u.s.) cuisine" → "southwestern cuisine"
/// Only strips when the parenthetical is followed by a space and a word
/// (not a comma or end of string), to avoid breaking list structures like
/// "apples (dried and fresh), apple cider".
fn strip_mid_paren_qualifier(s: &str) -> String {
    // Remove parenthetical country/region qualifiers mid-string.
    // Explicit patterns to avoid over-matching.
    s.replace(" (u.s.) ", " ")
        .replace(" (american) ", " ")
        .replace(" (french) ", " ")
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
    let mut errors = Vec::new();
    let mut successes = Vec::new();

    for s in assocs {
        match parse_assoc_html(s) {
            Ok(parse) => successes.push((s.clone(), parse)),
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
pub const KNOWN_ASSOC_ERROR_COUNT: usize = 0;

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
    fn test_preprocess_strips_leading_paren_region() {
        assert_eq!(
            "indian cuisine",
            preprocess_assoc("(northern) indian cuisine")
        );
        assert_eq!(
            "european cuisines",
            preprocess_assoc("(central and northern) european cuisines")
        );
        assert_eq!(
            "asian cuisines",
            preprocess_assoc("(east) asian cuisines")
        );
    }

    #[test]
    fn test_preprocess_strips_leading_bracket() {
        assert_eq!(
            "mediterranean cuisines",
            preprocess_assoc("[eastern] mediterranean cuisines")
        );
    }

    #[test]
    fn test_preprocess_strips_mid_paren_qualifier() {
        assert_eq!(
            "southwestern cuisine",
            preprocess_assoc("southwestern (u.s.) cuisine")
        );
        assert_eq!(
            "southern cuisine",
            preprocess_assoc("southern (u.s.) cuisine")
        );
        assert_eq!(
            "provençal cuisine",
            preprocess_assoc("provençal (french) cuisine")
        );
        // Should NOT strip parentheticals that don't match known patterns
        assert_eq!(
            "apples (dried and fresh), apple cider",
            preprocess_assoc("apples (dried and fresh), apple cider")
        );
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

        // Write verbose audit: input → extracted names for every string
        let audit: Vec<String> = report
            .successes
            .iter()
            .map(|(input, p)| {
                format!("{}\t{}", input, p.names().iter().sorted().join(" | "))
            })
            .collect();
        flavor_common::debug_write(
            &audit,
            "etl/assocs.parsed.audit.tsv",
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
