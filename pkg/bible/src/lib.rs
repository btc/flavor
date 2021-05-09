use std::collections::{HashSet, HashMap};
use std::convert::TryInto;
use std::hash::Hash;
use std::path::PathBuf;

use anyhow::Context;
use scraper::{ElementRef, Html};
use thiserror::Error;

use etl::{file_paths_sorted, files_to_strings, get_titles_verbatim, line_parsing, normalize_titles};

pub struct Dataset {
    ids: Vec<ID>,
    aliases: HashMap<ID, HashSet<String>>,
}

impl Dataset {
    pub fn load() -> Self {
        Self {
            ids: Default::default(),
            aliases: Default::default(),
        }
    }

    pub fn number_of_ingredients(&self) -> usize {
        self.ids.len()
    }

    pub fn names(&self) -> Result<Vec<IngredientNames>, BibleError> {
        if self.aliases.is_empty() {
            self.aliases = ingredient_names();
        }
        self.aliases.iter().q
    }
}

#[derive(Error, Debug)]
pub enum BibleError {
    #[error("error regarding the location of the book on disk")]
    BookPathError,
    #[error("IO Error")]
    IOError(#[from] std::io::Error),
    #[error(transparent)]
    MiscError(#[from] anyhow::Error),
}

#[derive(Copy, Clone, Debug, Eq, Hash, PartialOrd, PartialEq)]
pub struct ID {
    raw: i64,
}

impl ID {
    pub fn to_string(&self) -> String { self.raw.to_string() }
}

impl From<i64> for ID {
    fn from(id: i64) -> Self {
        Self { raw: id }
    }
}

impl Into<i64> for ID {
    fn into(self) -> i64 {
        self.raw
    }
}

pub struct IngredientNames {
    pub id: ID,
    pub aliases: HashSet<String>,
}

impl From<(i64, HashSet<String>)> for IngredientNames {
    fn from((id, set): (i64, HashSet<String>)) -> Self {
        Self {
            id: ID::from(id),
            aliases: set,
        }
    }
}

pub fn ingredient_names() -> Result<Vec<IngredientNames>, BibleError> {
    let p = book_path();
    let paths = file_paths_sorted(p)?;
    let strings = files_to_strings(&paths)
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

    return Ok(ret);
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