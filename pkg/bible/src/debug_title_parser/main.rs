use bible::combinators::parse_title_html;
use bible::ingredient_html::IngredientHtml;
use bible::{book_path, file_paths_sorted, get_titles_verbatim};
use flavor_common::{read_paths_to_strings, debug_write_sorted};
use itertools::Itertools;
use scraper::{ElementRef, Html};
use std::convert::TryInto;

// https://unix.stackexchange.com/questions/45626/output-file-contents-while-they-change

// TODO rm aliases like:
// mixed
// button
//
fn main() -> anyhow::Result<()> {
    let book_path = book_path();
    let paths = file_paths_sorted(book_path)?;
    let strings = read_paths_to_strings(&paths)?;

    let num_titles = 824;
    let num_assocs = 29931;
    let assocs_per_title = 36;
    assert_eq!(assocs_per_title, num_assocs / num_titles);

    let (_, htmls) = IngredientHtml::parse_lines(&strings);
    assert_eq!(num_titles, htmls.len());

    let count: i64 = htmls.len().try_into()?;
    let ids: Vec<i64> = (0..count).into_iter().collect();
    assert_eq!(htmls.len(), ids.len());
    assert_eq!(0, ids[0]);

    let titles_raw: Vec<&str> = htmls.iter().map(|x| x.title.as_str()).collect();
    assert_eq!(titles_raw.iter().unique().count(), titles_raw.len());

    let titles_htmls: Vec<Html> =
        titles_raw.into_iter().map(Html::parse_document).collect();
    let titles_elems: Vec<ElementRef> =
        titles_htmls.iter().map(|doc| doc.root_element()).collect();
    let titles_verbatim = get_titles_verbatim(&titles_elems)?;

    let mut aliases = Vec::new();
    let mut failed = Vec::new();
    let mut succeeded = Vec::new();
    for title in titles_verbatim {
        let maybe = parse_title_html(&title.to_lowercase());
        if maybe.is_err() {
            failed.push(maybe.err().unwrap().to_string());
        } else {
            succeeded.push(title);
            let alias_list = maybe.unwrap().names().iter().sorted().join(" | ");
            aliases.push(alias_list);
        }
    }
    debug_write_sorted(&failed, "titles.parsed.err.txt")?;
    debug_write_sorted(&succeeded, "titles.parsed.ok.txt")?;
    debug_write_sorted(&aliases, "titles.parsed.aliases.txt")?;
    Ok(())
}