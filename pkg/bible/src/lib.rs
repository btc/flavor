use std::collections::HashSet;
use std::convert::TryInto;
use std::fmt::Debug;
use std::hash::Hash;
use std::path::PathBuf;
use std::iter::repeat;

use rayon::prelude::*;
use anyhow::Context;
use scraper::{ElementRef, Html};
use thiserror::Error;

use etl::{combinators, file_paths_sorted, get_titles_verbatim, line_parsing, normalize_titles};
use flavor_common::{read_paths_to_strings, strip_tags, filter_oks, swap, zipcopy, ReadPathsToStrings};
use anyhow::Result;
use etl::combinators::{ParseResult, parse_assoc_html};
use etl::line_parsing::IngredientHtml;

#[derive(Error, Debug)]
pub enum BibleError {
    #[error("error regarding the location of the book on disk")]
    BookPathError,
    #[error("IO Error")]
    IOError(#[from] std::io::Error),
    #[error(transparent)]
    MiscError(#[from] anyhow::Error),
}

pub type ID = i64;

pub struct IngredientNames {
    pub id: ID,
    pub aliases: HashSet<String>,
}

impl From<(i64, HashSet<String>)> for IngredientNames {
    fn from((id, set): (i64, HashSet<String>)) -> Self {
        Self {
            id: id,
            aliases: set,
        }
    }
}

pub fn ingredient_names() -> Result<Vec<IngredientNames>, BibleError> {
    let p = book_path();
    let strings = file_paths_sorted(p)?
        .read_to_strings()
        .map_err(BibleError::IOError)?;

    let (_, htmls) = line_parsing::parse_lines(&strings);

    let count: i64 = htmls.len().try_into()
        .context("failed to cast usize into i64")?;
    let ids: Vec<i64> = (0..count).into_iter().collect();

    let titles_raw: Vec<&str> = htmls
        .iter().map(|x| x.title).collect();
    let titles_htmls: Vec<Html> = titles_raw
        .iter().map(|t| Html::parse_document(t)).collect();
    let titles_elems: Vec<ElementRef> = titles_htmls
        .iter().map(|doc| doc.root_element()).collect();
    let titles_verbatim = get_titles_verbatim(&titles_elems)?;
    let titles_norm = normalize_titles(&titles_verbatim)?;

    let sets: Vec<HashSet<String>> = titles_norm
        .into_iter()
        .map(to_set)
        .collect();

    let ret = ids.into_iter()
        .zip(sets)
        .map(IngredientNames::from)
        .collect();

    // TODO add assocs to the set
    // how to write assocs to disk? serde? rocksdb?

    return Ok(ret);
}

fn assocs(ids: Vec<i64>, htmls: &[IngredientHtml]) {
    let preprocess_assoc_for_parsing = |&assoc| {
        strip_tags(assoc)
            .to_lowercase()
    };
    let assocs_raw_stripped: Vec<Vec<String>> = htmls
        .iter().map(|html| {
        html.assocs.iter()
            .map(preprocess_assoc_for_parsing)
            .collect()
    })
        .collect();

    let assocs_results: Vec<Vec<Result<ParseResult>>> = assocs_raw_stripped
        .par_iter()
        .map(|g| g.iter().map(|s| parse_assoc_html(s)).collect())
        .collect();

    let ids_assocs: Vec<(i64, String)> = assocs_results.iter()
        .map(filter_oks)
        .zip(ids.iter().cloned())
        .map(swap)
        .map(zipcopy)
        .flatten()
        .flat_map(|(id, r)| repeat(id).zip(r.names().into_iter()))
        .collect();
}

fn to_set<T: Eq + Hash>(s: T) -> HashSet<T> {
    let mut set = HashSet::new();
    set.insert(s);
    return set;
}

// TODO: remove
pub fn noop() {}

fn book_path() -> PathBuf {
    flavor_common::from_repo_root("book")
}

#[cfg(test)]
mod tests {
    use crate::*;

    #[test]
    fn test_ingredient_names() -> anyhow::Result<()> {
        let names = ingredient_names()?;
        let count = names.len();
        assert_eq!(824, count);
        Ok(())
    }

    #[test]
    fn test_gids_have_useful_properties() -> anyhow::Result<()> {
        // i.e. can be used as hash keys and be compared
        let gid = ID::from(1);
        let other = ID::from(2);
        let mut h = HashSet::new();
        h.insert(gid);
        assert_eq!(gid, gid);
        assert!(gid != other);
        Ok(())
    }
}