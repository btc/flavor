use anyhow::Result;
use itertools::Itertools;

use crate::combinators::{parse_assoc_html, Parse};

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
