use std::collections::HashSet;
use std::convert::TryInto;
use std::fmt::Debug;
use std::fs;
use std::hash::Hash;
use std::iter::repeat;
use std::path::{Path, PathBuf};

use anyhow::anyhow;
use anyhow::Context;
use anyhow::Result;
use lazy_static::lazy_static;
use rayon::prelude::*;
use regex::Regex;
use scraper::{ElementRef, Html, Selector};
use thiserror::Error;
use walkdir::{DirEntry, WalkDir};

use flavor_common::{
    filter_oks, from_repo_root, strip_tags, swap, zipcopy,
    ReadPathsToStrings,
};

use crate::combinators::*;
use crate::line_parsing::*;

pub mod combinators;
mod food_data;
pub mod line_parsing;

const BOOK_PATH: &str = "book";
pub const DEBUG_UNUSED_FILES: &str = "debug/etl/unused-files.txt";

#[derive(Error, Debug)]
pub enum Error {
    #[error("error regarding the location of the book on disk")]
    BookPathError,
    #[error("IO Error")]
    IOError(#[from] std::io::Error),
    #[error(transparent)]
    MiscError(#[from] anyhow::Error),
    #[error("error extracting ingredient (0-index: {index}) title from html:\n{html}")]
    GetTitleHtml { index: usize, html: String },
}

// TODO use struct newtype impl
pub type IngredientID = i64;

pub struct IngredientNames {
    pub id: IngredientID,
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

fn pathbuf_to_string(p: PathBuf) -> Result<String, anyhow::Error> {
    p.into_os_string()
        .into_string()
        .map_err(|_| anyhow!("failed to convert PathBuf to String"))
}

fn is_xhtml(entry: &DirEntry) -> bool {
    entry
        .file_name()
        .to_str()
        .map(|s| s.ends_with("xhtml"))
        .unwrap_or(false)
}

pub fn normalize_titles(titles: &Vec<String>) -> Result<Vec<String>> {
    let mut out = Vec::new();
    for t in titles {
        out.push(normalize_title(t));
    }
    Ok(out)
}

fn files_to_skip() -> Result<HashSet<String>> {
    let f = fs::read_to_string(from_repo_root(DEBUG_UNUSED_FILES))?;
    let xs = f
        .lines()
        .map(from_repo_root)
        .map(pathbuf_to_string)
        .collect::<Result<HashSet<_>>>()?;
    Ok(xs)
}

fn normalize_title(title: &str) -> String {
    lazy_static! {
        static ref DROP_PARENS: Regex =
            Regex::new(r"([^\(]+) \(").unwrap();
        static ref DROP_IN_GENERAL: Regex =
            Regex::new(r"(.+)—IN GENERAL").unwrap();
    }
    let f = |input: &str| -> String {
        let input = DROP_PARENS.capture_first_group_or_default(input);
        let input =
            DROP_IN_GENERAL.capture_first_group_or_default(&input);
        let input = input.to_lowercase();
        let input = input.trim();
        return input.to_string();
    };
    f(title)
}

trait CaptureExt {
    fn capture_first_group_or_default(&self, s: &str) -> String;
}

impl CaptureExt for Regex {
    fn capture_first_group_or_default(&self, s: &str) -> String {
        let caps = self.captures(s);
        let out = if caps.is_some() {
            let caps = caps.unwrap(); // safe because we first check `is_some()`
            caps.get(1).map_or(s, |m| m.as_str())
        } else {
            s
        };
        out.to_string()
    }
}

pub fn get_titles_verbatim(
    elems: &[ElementRef],
) -> Result<Vec<String>> {
    let sel = Selector::parse(".recipe-title span.b1").unwrap(); // TODO
    let mut out: Vec<String> = Vec::new();
    for (i, elem) in elems.iter().enumerate() {
        let name = elem
            .select(&sel)
            .next()
            .ok_or(Error::GetTitleHtml {
                index: i,
                html: elem.html(),
            })
            .context(format!(
                "last successful title was {}",
                out.last().unwrap_or(&"<NIL>".to_string()).clone(),
            ))?
            .inner_html();

        out.push(name);
    }
    Ok(out)
}

pub fn ingredient_names() -> Result<Vec<IngredientNames>, Error> {
    let p = book_path();
    let strings = file_paths_sorted(p)?
        .read_to_strings()
        .map_err(Error::IOError)?;

    let (_, htmls) = line_parsing::parse_lines(&strings);

    let count: i64 = htmls
        .len()
        .try_into()
        .context("failed to cast usize into i64")?;
    let ids: Vec<i64> = (0..count).into_iter().collect();

    let titles_raw: Vec<&str> =
        htmls.iter().map(|x| x.title).collect();
    let titles_htmls: Vec<Html> =
        titles_raw.iter().map(|t| Html::parse_document(t)).collect();
    let titles_elems: Vec<ElementRef> =
        titles_htmls.iter().map(|doc| doc.root_element()).collect();
    let titles_verbatim = get_titles_verbatim(&titles_elems)?;
    let titles_norm = normalize_titles(&titles_verbatim)?;

    let sets: Vec<HashSet<String>> =
        titles_norm.into_iter().map(to_set).collect();

    let ret = ids
        .into_iter()
        .zip(sets)
        .map(IngredientNames::from)
        .collect();

    // TODO add assocs to the set
    // how to write assocs to disk? serde? rocksdb?

    return Ok(ret);
}

fn assocs(ids: Vec<i64>, htmls: &[IngredientHtml]) {
    let preprocess_assoc_for_parsing =
        |&assoc| strip_tags(assoc).to_lowercase();
    let assocs_raw_stripped: Vec<Vec<String>> = htmls
        .iter()
        .map(|html| {
            html.assocs
                .iter()
                .map(preprocess_assoc_for_parsing)
                .collect()
        })
        .collect();

    let assocs_results: Vec<Vec<Result<ParseResult>>> =
        assocs_raw_stripped
            .par_iter()
            .map(|g| g.iter().map(|s| parse_assoc_html(s)).collect())
            .collect();

    // TODO add assocs to computation
    let _ids_assocs: Vec<(i64, String)> = assocs_results
        .iter()
        .map(filter_oks)
        .zip(ids.iter().cloned())
        .map(swap)
        .map(zipcopy)
        .flatten()
        .flat_map(|(id, r)| repeat(id).zip(r.names().into_iter()))
        .collect();
}

fn get_elements(parses: &Vec<Html>) -> (Vec<usize>, Vec<ElementRef>) {
    let sel = Selector::parse(".recipe").unwrap(); // TODO
    let mut out = Vec::new();
    let mut idxs = Vec::new();
    for (i, parse) in parses.iter().enumerate() {
        for elem in parse.select(&sel) {
            out.push(elem);
            idxs.push(i);
        }
    }
    (idxs, out)
}

fn parse_html(strings: &[String]) -> Vec<Html> {
    return strings
        .iter()
        .map(|s| Html::parse_document(&s))
        .collect();
}

pub fn get_some_titles() -> Result<Vec<String>> {
    let paths =
        &file_paths_sorted(from_repo_root(BOOK_PATH))?[11..12];
    assert_eq!(1, paths.len());
    let strings = paths.to_vec().read_to_strings()?;
    let parses = parse_html(&strings);
    let (_, elements) = get_elements(&parses);
    assert_eq!(14, elements.len());
    let titles_verbatim = get_titles_verbatim(&elements)?;
    Ok(titles_verbatim)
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

pub fn file_paths_sorted<P: AsRef<Path>>(
    book_path: P,
) -> Result<Vec<PathBuf>> {
    let exclude = files_to_skip()?;
    let to_string = |e: &PathBuf| {
        // NB: this assumes path is UTF-8 which is true for the etl use-case
        e.to_str().unwrap().to_string()
    };
    let mut paths: Vec<PathBuf> = WalkDir::new(book_path)
        .into_iter()
        .collect::<std::result::Result<Vec<_>, walkdir::Error>>()?
        .iter()
        .filter(|e| is_xhtml(&e))
        .map(|e| e.path().to_owned())
        .filter(|e| !exclude.contains(&to_string(e)))
        .collect();
    paths.sort();
    Ok(paths)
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
        let gid = IngredientID::from(1);
        let other = IngredientID::from(2);
        let mut h = HashSet::new();
        h.insert(gid);
        assert_eq!(gid, gid);
        assert_ne!(gid, other);
        Ok(())
    }
}
