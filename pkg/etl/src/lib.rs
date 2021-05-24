// #![allow(dead_code)]
// #![allow(warnings, unused)]

// TODO how many titles are in the A-Z index? 824
// what is the status of the assocs errors?
// TODO convert collect calls to collect vec where appropriate?

use std::cmp::{max, min};
use std::collections::HashSet;
use std::convert::{TryFrom, TryInto};
use std::fs;
use std::iter::repeat;
use std::iter::FromIterator;
use std::num::TryFromIntError;
use std::path::Path;
use std::path::PathBuf;

use anyhow::anyhow;
use anyhow::Result;
use itertools::{izip, Itertools};
use log::{error, info, warn};
use nom::lib::std::collections::HashMap;
use prost::Message;
use rayon::prelude::*;
use scraper::{ElementRef, Html};
use serde_json::json;

use bible::{
    book_path,
    combinators::{parse_assoc_html, ParseResult},
    file_paths_sorted, get_titles_verbatim,
    normalize_titles, DEBUG_UNUSED_FILES,
};
use flavor_common::{
    filter_oks, from_repo_root, graph, read_paths_to_strings,
    relative_to_repo_root, strip_tags, swap, zipcopy,
};
use nyt::index::Index;
use nyt::{json, index};
use nyt::searcher::RecipeIngredientsIndex;
use recipe_index_builder::RecipeIndexBuilder;
use bible::ingredient_html::IngredientHtml;

mod pb;
mod recipe_index_builder;

const DEBUG_ASSOCS_SAMPLE_RAW_PATH: &str =
    "debug/etl/assocs.first.raw.txt";
const DEBUG_ASSOCS_PARSED_ERR_PATH: &str =
    "debug/etl/assocs.parsed.err.txt";
const DEBUG_ASSOCS_PARSED_OK_PATH: &str =
    "debug/etl/assocs.parsed.ok.txt";
const DEBUG_TITLES_NORM_PATH: &str = "debug/etl/titles-norm.txt";
const DEBUG_TITLES_PATH: &str = "debug/etl/titles-verbatim.txt";
const DEBUG_TITLES_WO_ASSOCS_PATH: &str =
    "debug/etl/titles-woassocs.txt";

pub fn run() -> Result<()> {
    let start = std::time::Instant::now();
    let elapsed = |event: &str| {
        info!("{} by {:?}", event, start.elapsed());
    };
    pretty_env_logger::init();
    preamble();

    let book_path = book_path();
    let paths = file_paths_sorted(book_path)?;
    let strings = read_paths_to_strings(&paths)?;

    let num_titles = 824;
    let num_assocs = 29931;
    let assocs_per_title = 36;
    assert_eq!(assocs_per_title, num_assocs / num_titles);

    let (parse_indices, htmls) = IngredientHtml::parse_lines(&strings);
    elapsed("parsed");
    assert_eq!(num_titles, htmls.len());

    let count: i64 = htmls.len().try_into()?;
    let ids: Vec<i64> = (0..count).into_iter().collect();
    assert_eq!(htmls.len(), ids.len());
    assert_eq!(0, ids[0]);

    let unused = unused_files(&parse_indices, &paths);
    if unused.len() > 0 {
        info!("num files: {}", &paths.len());
        warn!(
            "NB: {} unused files. writing their names to disk",
            unused.len()
        );
        let unused = relativize_paths(unused)?;
        flavor_common::debug_write_lines_sorted_legacy(
            DEBUG_UNUSED_FILES,
            &unused,
        )?;
    }

    let titles_raw: Vec<&str> =
        htmls.iter().map(|x| x.title).collect();
    assert_eq!(titles_raw.iter().unique().count(), titles_raw.len());

    let titles_htmls: Vec<Html> =
        titles_raw.into_iter().map(Html::parse_document).collect();
    let titles_elems: Vec<ElementRef> =
        titles_htmls.iter().map(|doc| doc.root_element()).collect();
    let titles_verbatim = get_titles_verbatim(&titles_elems)?;
    let titles_norm = normalize_titles(&titles_verbatim)?;
    assert_eq!(num_titles, titles_verbatim.len());
    assert_eq!(
        titles_norm.iter().unique().count() + 1,
        titles_norm.len()
    );
    assert_eq!(titles_norm.len(), ids.len());

    // indices without assocs ought to be considered as aliases,
    // perhaps using the same parsing techniques as used on assocs
    let indices_without_assocs: Vec<usize> = htmls
        .iter()
        .enumerate()
        .filter(|(_, x)| x.assocs.len() == 0)
        .map(|(i, _)| i)
        .collect();

    let titles_without_assocs: Vec<String> = indices_without_assocs
        .iter()
        .map(|&i| titles_verbatim[i].clone())
        .collect();

    assert_eq!(187, titles_without_assocs.len());
    assert_eq!(637, htmls.len() - titles_without_assocs.len());

    flavor_common::debug_write_lines_sorted_legacy(
        DEBUG_TITLES_WO_ASSOCS_PATH,
        &titles_without_assocs,
    )?;
    flavor_common::debug_write_lines_sorted_legacy(
        DEBUG_TITLES_PATH,
        &titles_verbatim,
    )?;
    flavor_common::debug_write_lines_sorted_legacy(
        DEBUG_TITLES_NORM_PATH,
        &titles_norm,
    )?;

    elapsed("titles");

    let num_assocs_found: usize =
        htmls.iter().map(|x| x.assocs.len()).sum();
    assert_eq!(num_assocs, num_assocs_found);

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

    elapsed("assocs stripped");

    let first_raw: &Vec<String> =
        assocs_raw_stripped.first().unwrap();
    flavor_common::debug_write_lines_sorted_legacy(
        DEBUG_ASSOCS_SAMPLE_RAW_PATH,
        &first_raw,
    )?;

    let assocs_results: Vec<Vec<Result<ParseResult>>> =
        assocs_raw_stripped
            .par_iter()
            .map(|g| g.iter().map(|s| parse_assoc_html(s)).collect())
            .collect();

    elapsed("assocs parsed");

    let ids_assocs: Vec<(i64, String)> = assocs_results
        .iter()
        .map(filter_oks)
        .zip(ids.iter().cloned())
        .map(swap)
        .map(zipcopy)
        .flatten()
        .flat_map(|(id, r)| repeat(id).zip(r.names().into_iter()))
        .collect();
    elapsed("assocs zipped");

    // assocs (NB: unique) mapped to the ingredients they're referenced by
    let assocs: HashMap<&str, HashSet<i64>> = ids_assocs.iter().fold(
        Default::default(),
        |mut m, (id, assoc)| {
            m.entry(assoc).or_default().insert(*id);
            m
        },
    );
    assert_eq!(3607, assocs.len());

    let (ok, err) = assocs_results
        .into_iter()
        .flatten()
        .partition::<Vec<_>, _>(Result::is_ok);
    assert_eq!(25871, ok.len());
    assert_eq!(4060, err.len());
    assert_eq!(num_assocs, ok.len() + err.len());

    let oks: Vec<String> = ok
        .iter()
        .map(|x| x.as_ref().unwrap())
        .map(|x| x.names().iter().sorted().join(" | "))
        .unique()
        .collect();
    flavor_common::debug_write_lines_sorted_legacy(
        DEBUG_ASSOCS_PARSED_OK_PATH,
        &oks,
    )?;

    let errs: Vec<String> = err
        .iter()
        .map(|x| x.as_ref().unwrap_err())
        .map(|x| x.to_string())
        .unique()
        .collect();
    flavor_common::debug_write_lines_sorted_legacy(
        DEBUG_ASSOCS_PARSED_ERR_PATH,
        &errs,
    )?;

    /*
     TODO za'atar appears twice in book. right now, we treat titles as unique. the implication is that when we perform matching,
     one of the za'atar entries will fail to be matched to any assocs. all of the assocs will be matched to one of the za'atar entries.
     this means the outbound references from the za'atar ingredients will be incomplete:
     how?
     recall----> assocs: HashMap<&str, HashSet<i64>>
     well, one of the zatars has ID ZA. the other has ID ZB.

     when we match oregano to za'atar,
     we match za'atar from the title map to the key of assocs
     which links one zatar to all the other ingredients.
     so the other zatar doesn't matych to anything?
     does this have the effect of merging?
     i think so.

    ideally, we should have two vanity titles:
        za'atar, the herb
        za'atar, the spice blend

     this should be handled by parsing the tit
     */

    let title_terms: HashMap<i64, String> = ids
        .iter()
        .zip(titles_norm.iter())
        .fold(Default::default(), |mut m, (&id, s)| {
            m.insert(id, s.clone());
            m
        });

    let cxns: HashSet<(i64, i64)> = connect(&title_terms, &assocs);
    assert_eq!(17040, cxns.len());
    elapsed("cxns created");

    assert_eq!(0, cxns.iter().filter(|(a, b)| a == b).count());

    let matrix: Vec<f32> = make_matrix(title_terms.len(), &cxns)?;

    elapsed("matrix filled");

    let mut ingredients: Vec<pb::Ingredient> = Vec::new();
    for (id, title, norm) in izip!(ids, titles_verbatim, titles_norm)
    {
        let mut g = pb::Ingredient::default();
        g.id = id;
        g.title_original = title.to_string();
        g.title_normalized = norm.to_string();
        ingredients.push(g);
    }

    // TODO https://github.com/danburkert/prost/pull/232/files

    let recipes = json::recipes()?;
    elapsed("json recipes deserialized into memory");
    let identified = index::identify_recipes(&recipes);
    let ingredient_aliases = bible::names::ingredient_names()?;
    let searcher = RecipeIngredientsIndex::from_recipes(&identified);
    let ingredients_recipes =
        nyt::index::match_ingredients_to_recipes(
            &searcher,
            &ingredient_aliases,
        );

    // TODO Only for debugging
    nyt::index::write_ingredient_to_recipe_debug_files(
        &searcher,
        &ingredient_aliases,
    )?;
    println!("I RAN MOMMY!");
    elapsed("recipes matched to ingredients");
    let index = Index::<bible::IngredientID, nyt::RecipeID>::new(
        ingredients_recipes,
    );
    let builder = RecipeIndexBuilder::new(index);
    let postings = builder.build();
    let recipe_index = pb::RecipeIndex {
        ingredients: postings,
        recipe_url: identified
            .iter()
            .map(|(&id, recipe)| (id, recipe.url.clone()))
            .collect(),
        recipe_title: identified
            .iter()
            .map(|(&id, recipe)| (id, recipe.schema.name.clone()))
            .collect(),
    };
    elapsed("index built");
    let mut container = pb::TransferContainer::default();
    container.matrix = matrix;
    container.count = i64::try_from(title_terms.len())?;
    container.titles = title_terms;
    container.ingredients = ingredients;
    container.recipes = Some(recipe_index);

    write_protobuf(&container)?;

    elapsed("done");
    Ok(())
}

fn make_matrix(count: usize, cxns: &HashSet<(i64, i64)>) -> Result<Vec<f32>> {
    let mut out: Vec<f32> = vec![0.0; count * count];
    let mut insert = |a: usize, b: usize| {
        let r: usize = a;
        let c: usize = b;
        out[count * r + c] = 1.0;
    };
    for (a, b) in cxns.iter() {
        let a = (*a).try_into()?;
        let b = (*b).try_into()?;
        insert(a, b);
        insert(b, a);
    }
    Ok(out)
}

fn write_protobuf(container: &pb::TransferContainer) -> Result<()> {
    let mut buf: Vec<u8> = Vec::new();
    container.encode(&mut buf)?;
    let s = base64::encode(buf);
    let js = json!({
        "b64": s,
    });
    fs::write(
        from_repo_root("build/generated/ingredients.protodata.json"),
        js.to_string(),
    )?;
    Ok(())
}

fn connect(
    titles: &HashMap<i64, String>,
    assocs: &HashMap<&str, HashSet<i64>>,
) -> HashSet<(i64, i64)> {
    let mut out: HashSet<(i64, i64)> = Default::default();
    for (id, title) in titles.iter() {
        if assocs.contains_key(title.as_str()) {
            for id2 in assocs
                .get(title.as_str())
                .or(Default::default())
                .unwrap()
                .iter()
            {
                let fst = min(id, id2);
                let snd = max(id, id2);
                &out.insert((*fst, *snd));
            }
        }
    }
    return out;
}

fn unused_files(
    used_indices: &[usize],
    paths: &[PathBuf],
) -> Vec<String> {
    let used_indices =
        HashSet::<&usize>::from_iter(used_indices.iter());
    paths
        .iter()
        .enumerate()
        .filter(|(i, _)| !used_indices.contains(i))
        .map(|(_, e)| e.to_string_lossy().into_owned())
        .collect::<Vec<String>>()
}

fn names_for_matching(_titles_og: &[String]) -> Vec<HashSet<String>> {
    /*
            # TODO
    #
    # for ingredient with title:
    # APPLES (and APPLE CIDER, APPLE JUICE and/or APPLESAUCE)
    # index tokens: apples, apple cider, apple juice, applesauce to GID
    # TODO check that token doesn't already exist (would be a sign of collision)

    # if g.title contains (aka .*) or (see also .*) as in
    #
    # RADISHES—IN GENERAL (see also DAIKON)
    # SESAME SEEDS—IN GENERAL (aka GOMA)
    #
    # then treat GOMA as an alternative title for the purpose of linking assocs
    # so the assoc title extractor should return a list of tokens for indexing

     */
    unimplemented!()
}

fn preamble() {
    println!(
        r#"
   __ _                       _____  ____
  / _| |                     |  __ \|  _ \
 | |_| | __ ___   _____  _ __| |  | | |_) |
 |  _| |/ _` \ \ / / _ \| '__| |  | |  _ <
 | | | | (_| |\ V / (_) | |  | |__| | |_) |
 |_| |_|\__,_| \_/ \___/|_|  |_____/|____/

        "#
    );
}

pub fn cliques() -> Vec<pb::Clique> {
    /* TODO
    self.graph.add_node(g.id);
    for &v in &g.assocs_ids {
        self.graph.add_edge(g.id, v);
    }
     */
    let graph = graph::Graph::new();
    let mut cliques = Vec::new();
    for clique in graph.find_cliques() {
        cliques.push(pb::Clique {
            ids: clique.iter().cloned().collect(),
        });
    }
    return cliques;
}

fn relativize_paths<T: AsRef<Path>>(
    xs: Vec<T>,
) -> Result<Vec<String>> {
    let out = xs
        .into_iter()
        .map(relative_to_repo_root)
        .collect::<Option<Vec<_>>>()
        .ok_or(anyhow!("failed to relativize paths"))?
        .into_iter()
        .map(pathbuf_to_string)
        .collect::<Result<Vec<String>>>()?;
    Ok(out)
}

fn pathbuf_to_string(p: PathBuf) -> Result<String, anyhow::Error> {
    p.into_os_string()
        .into_string()
        .map_err(|_| anyhow!("failed to convert PathBuf to String"))
}

#[derive(thiserror::Error, Debug)]
pub enum Error {
    #[error(transparent)]
    IOError(#[from] std::io::Error),
    #[error(transparent)]
    TryFromIntError(#[from] TryFromIntError),
    #[error(transparent)]
    Regex(#[from] regex::Error),
    #[error("failed to normalize title ({0})")]
    TitleNormalization(String),
    #[error("ingredient {title:?} has no assocs. html: {html:?}")]
    IngredientHasNoAssocs { title: String, html: String },
    #[error(
        "failed to capture regex group (op {op:?}, str {str:?})"
    )]
    RegexCapture { op: String, str: String },
    #[error(transparent)]
    Walkdir(#[from] walkdir::Error),
    #[error("error extracting ingredient (0-index: {index}) title from html:\n{html}")]
    GetTitleHtml { index: usize, html: String },
}

#[cfg(test)]
mod tests {
    use anyhow::anyhow;
    use literal::{set, SetLiteral};
    use scraper::Selector;

    use super::*;

    fn assert_num_files(got: usize) {
        // TODO: may need to report more information.
        // 40 if exclusion information is cached. 100 otherwise.
        assert!(got == 100 || got == 40);
    }

    #[test]
    fn test_readfiles() -> anyhow::Result<()> {
        let htmls = file_paths_sorted(book_path()).unwrap();
        let files = htmls.into_iter().map(|p| fs::read_to_string(&p));
        assert_num_files(files.len());
        Ok(())
    }

    #[test]
    fn test_filepaths() {
        let htmls = file_paths_sorted(book_path());
        match htmls {
            Ok(htmls) => assert_num_files(htmls.len()),
            Err(e) => println!("{}", e),
        }
    }

    #[test]
    #[ignore]
    fn test_run() -> Result<(), String> {
        match run() {
            Err(e) => {
                eprintln!("Error: {:?}", e);
                panic!("");
            }
            _ => Ok(()),
        }
    }

    #[test]
    fn test_normalize_titles() -> Result<(), anyhow::Error> {
        let cases = vec![
            ("Acai—IN GENERAL (a)", "acai"),
            ("ACAI", "acai"),
            ("Acai ", "acai"),
            ("Acai (acai) ", "acai"),
        ];
        for test_case in cases {
            let out =
                normalize_titles(&vec![test_case.0.to_owned()])?;
            if let out = out.first().ok_or(anyhow!("w/e"))? {
                assert_eq!(out, test_case.1);
                continue;
            }
        }
        Ok(())
    }

    fn select_html_az_title() -> Selector {
        Selector::parse("tr td.oc a").unwrap()
    }

    #[test]
    fn test_a_to_z_extraction_all_titles() -> Result<(), anyhow::Error>
    {
        let from = book_path().join("OEBPS/A-Z.xhtml");
        let f = fs::read_to_string(from)?;
        let doc = Html::parse_document(&f);
        let sel = select_html_az_title();

        let selection = doc.select(&sel);
        let titles: Vec<String> =
            selection.into_iter().map(|e| e.inner_html()).collect();
        assert_eq!(829, titles.len());
        Ok(())
    }

    #[test]
    fn test_a_to_z_extraction_simple() -> Result<(), anyhow::Error> {
        let from = book_path().join("OEBPS/A-Z.xhtml");
        let f = fs::read_to_string(from)?;
        let doc = Html::parse_document(&f);
        let sel = select_html_az_title();

        let selection = doc.select(&sel);
        let last = &selection.into_iter().last().unwrap();
        let txt = last.inner_html();
        assert_eq!("ZUCCHINI BLOSSOMS", txt);
        Ok(())
    }

    #[test]
    fn test_strip_tags() -> anyhow::Result<()> {
        let cases: Vec<(&str, &str)> = vec![
            ("<em><p>cheese</p></em> and eggs", "cheese and eggs"),
            ("cheese and eggs", "cheese and eggs"),
            ("<p>cheese and eggs</p>", "cheese and eggs"),
            ("<>cheese and eggs</p>", "cheese and eggs"),
            (
                "<p>cheese and <strong>eggs</strong></p>",
                "cheese and eggs",
            ),
        ];
        for case in cases {
            let got = strip_tags(case.0);
            assert_eq!(case.1, got);
        }
        Ok(())
    }

    #[test]
    #[ignore]
    fn test_canonical_names() -> Result<(), anyhow::Error> {
        let cases: Vec<(&str, HashSet<&str>)> = vec![
            ("APPLES (and APPLE CIDER, APPLE JUICE and/or APPLESAUCE)",
             set! {"apples", "apple cider", "apple juice", "applesauce"}),
            ("SESAME SEEDS—IN GENERAL (aka GOMA)",
             set! {"sesame seeds", "goma"}),
            ("SQUASH, WINTER—IN GENERAL, OR MIXED SQUASHES (see also PUMPKIN; SQUASH, ACORN; SQUASH, BUTTERCUP; SQUASH, BUTTERNUT; SQUASH, DELICATA; SQUASH, HUBBARD; SQUASH, KABOCHA)",
             set! {
                  "squash, winter", "winter squash", "mixed squashes", "pumpkin",
                 "squash, acorn", "acorn squash", "squash, buttercup", "buttercup squash",
                 "squash, butternut", "butternut squash", "squash, delicata", "delicata squash",
                 "squash, hubbard", "hubbard squash", "squash, kabocha", "kabocha squash" }),
        ];
        for test_case in cases {
            let out =
                names_for_matching(&vec![test_case.0.to_owned()]);
            if let out = out.first().ok_or(anyhow!("w/e"))? {
                let out: HashSet<&str> =
                    out.iter().map(|s| s.as_str()).collect();
                assert_eq!(out, test_case.1);
                continue;
            }
        }
        Ok(())
    }
}