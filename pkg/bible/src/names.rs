use std::collections::HashSet;
use std::convert::TryInto;

use anyhow::Context;
use scraper::{ElementRef, Html};

use flavor_common::ReadPathsToStrings;

use crate::combinators::parse_title_html;
use crate::ingredient_html::IngredientHtml;
use crate::{Error, IngredientNames};
use itertools::Itertools;

pub fn ingredient_names() -> anyhow::Result<Vec<IngredientNames>, Error> {
    let p = crate::book_path();
    let strings = crate::file_paths_sorted(p)?
        .read_to_strings()
        .map_err(Error::IOError)?;

    let (_, htmls) = IngredientHtml::parse_lines(&strings);

    let count: i64 = htmls
        .len()
        .try_into()
        .context("failed to cast usize into i64")?;
    let ids: Vec<i64> = (0..count).into_iter().collect();

    let titles_raw: Vec<&str> = htmls.iter().map(|x| x.title.as_str()).collect();
    let titles_htmls: Vec<Html> =
        titles_raw.iter().map(|t| Html::parse_document(t)).collect();
    let titles_elems: Vec<ElementRef> =
        titles_htmls.iter().map(|doc| doc.root_element()).collect();
    let titles_verbatim = crate::get_titles_verbatim(&titles_elems)?;
    let titles_norm = crate::normalize_titles(&titles_verbatim)?;

    let sets: Vec<HashSet<String>> =
        titles_norm.clone().into_iter().map(crate::to_set).collect();

    let titles_aliases = titles_verbatim
        .iter()
        .map(|s| s.to_lowercase())
        .map(|s| parse_title_html(&s))
        .map_ok(|p| p.names())
        .zip(sets)
        .map(|(maybe, mut set)| {
            match maybe {
                Ok(names) => set.extend(names),
                Err(e) => {
                    log::warn!("title parse failure: {}", e);
                }
            }
            set
        })
        .collect_vec();

    let ret = ids
        .into_iter()
        .zip(titles_aliases)
        .map(IngredientNames::from)
        .collect();

    // TODO add assocs to the set
    // how to write assocs to disk? serde? rocksdb?

    return Ok(ret);
}

#[cfg(test)]
mod tests {
    use super::*;
    use itertools::Itertools;

    /// Initial ratchet value. Decrease as title parser coverage improves.
    const KNOWN_TITLE_ERROR_COUNT: usize = 131;

    #[test]
    fn test_title_parse_ratchet() {
        let p = crate::book_path();
        let strings = crate::file_paths_sorted(p)
            .unwrap()
            .read_to_strings()
            .unwrap();
        let (_, htmls) = IngredientHtml::parse_lines(&strings);

        let titles_raw: Vec<&str> =
            htmls.iter().map(|x| x.title.as_str()).collect();
        let titles_htmls: Vec<Html> =
            titles_raw.iter().map(|t| Html::parse_document(t)).collect();
        let titles_elems: Vec<ElementRef> =
            titles_htmls.iter().map(|doc| doc.root_element()).collect();
        let titles_verbatim = crate::get_titles_verbatim(&titles_elems).unwrap();

        let mut errors = Vec::new();
        let mut ok_count = 0;
        for title in &titles_verbatim {
            match parse_title_html(&title.to_lowercase()) {
                Ok(_) => ok_count += 1,
                Err(e) => errors.push(e.to_string()),
            }
        }

        let errors: Vec<String> = errors.into_iter().unique().collect();

        flavor_common::debug_write_sorted(
            &errors,
            "titles.parsed.err.txt",
        )
        .unwrap();

        eprintln!(
            "Title parse: {} ok, {} errors, {} total",
            ok_count,
            errors.len(),
            titles_verbatim.len()
        );

        assert!(
            errors.len() <= KNOWN_TITLE_ERROR_COUNT,
            "Title parse errors increased: got {}, expected <= {}. \
             Check debug/titles.parsed.err.txt for details.",
            errors.len(),
            KNOWN_TITLE_ERROR_COUNT,
        );
    }
}