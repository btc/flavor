// #![allow(dead_code)]
// #![allow(warnings, unused)]

// TODO how many titles are in the A-Z index?
// what is the status of the assocs errors?
// TODO convert collect calls to collect vec where appropriate?

use std::{fs, io};
use std::cmp::{max, min};
use std::collections::HashSet;
use std::convert::{TryFrom, TryInto};
use std::iter::FromIterator;
use std::iter::repeat;
use std::num::TryFromIntError;
use std::path::Path;
use std::path::PathBuf;

use serde_json::json;
use base64::encode;
use prost::Message;
use anyhow::{anyhow, Context, Result};
use itertools::{Itertools, izip};
use lazy_static::lazy_static;
use literal::{set, SetLiteral};
use log::{error, info, warn};
use nom::lib::std::collections::HashMap;
use rayon::prelude::*;
use regex::Regex;
use scraper::{ElementRef, Html, Selector};
use walkdir::{DirEntry, WalkDir};

use crate::combinators::{complete_title, parse_assoc_html, ParseResult};
use crate::line_parsing::IngredientHtml;

mod combinators;
mod food_data;
pub mod graph;
mod pb;
mod line_parsing;

const BOOK_PATH: &str = "../book";
const DEBUG_ASSOCS_PATH: &str = "../debug/etl/assocs";
const DEBUG_ASSOCS_SAMPLE_PATH: &str = "../debug/etl/assocs.first.parsed.txt";
const DEBUG_ASSOCS_SAMPLE_RAW_PATH: &str = "../debug/etl/assocs.first.raw.txt";
const DEBUG_ASSOCS_PARSED_ERR_PATH: &str = "../debug/etl/assocs.parsed.err.txt";
const DEBUG_ASSOCS_PARSED_OK_PATH: &str = "../debug/etl/assocs.parsed.ok.txt";
const DEBUG_TITLES_NORM_PATH: &str = "../debug/etl/titles-norm.txt";
const DEBUG_TITLES_PATH: &str = "../debug/etl/titles-verbatim.txt";
const DEBUG_TITLES_WO_ASSOCS_PATH: &str = "../debug/etl/titles-woassocs.txt";
const DEBUG_UNUSED_FILES: &str = "../debug/etl/unused-files.txt";

pub fn run() -> Result<()> {
    let start = std::time::Instant::now();
    let elapsed = |event: &str| {
        info!("{} by {:?}", event, start.elapsed());
    };
    pretty_env_logger::init();
    preamble();

    let paths = file_paths_sorted(BOOK_PATH)?;
    let strings = files_to_strings(&paths)?;

    let num_titles = 824;
    let num_assocs = 29931;
    let assocs_per_title = 36;
    assert_eq!(assocs_per_title, num_assocs / num_titles);

    let (parse_indices, htmls) = line_parsing::parse_lines(&strings);
    elapsed("parsed");
    assert_eq!(num_titles, htmls.len());

    let count: i64 = htmls.len().try_into()?;
    let ids: Vec<i64> = (1..count + 1).into_iter().collect();
    assert_eq!(htmls.len(), ids.len());
    assert_eq!(1, ids[0]);

    let unused = unused_files(&parse_indices, &paths);
    if unused.len() > 0 {
        info!("num files: {}", &paths.len());
        warn!(
            "NB: {} unused files. writing their names to disk",
            unused.len()
        );
        debug_write_lines_sorted(DEBUG_UNUSED_FILES, &unused)?;
    }

    let titles_raw: Vec<&str> = htmls
        .iter().map(|x| x.title).collect();
    let titles_htmls: Vec<Html> = titles_raw
        .iter().map(|t| Html::parse_document(t)).collect();
    let titles_elems: Vec<ElementRef> = titles_htmls
        .iter().map(|doc| doc.root_element()).collect();
    let titles_verbatim = get_titles_verbatim(&titles_elems)?;
    let titles_norm = normalize_titles(&titles_verbatim)?;
    assert_eq!(num_titles, titles_verbatim.len());

    // indices without assocs ought to be considered as aliases,
    // perhaps using the same parsing techniques as used on assocs
    let indices_without_assocs: Vec<usize> = htmls
        .iter().enumerate()
        .filter(|(_, x)| x.assocs.len() == 0)
        .map(|(i, _)| i)
        .collect();

    let titles_without_assocs: Vec<String> = indices_without_assocs
        .iter().map(|&i| titles_verbatim[i].clone())
        .collect();

    assert_eq!(187, titles_without_assocs.len());
    assert_eq!(637, htmls.len() - titles_without_assocs.len());

    debug_write_lines_sorted(DEBUG_TITLES_WO_ASSOCS_PATH, &titles_without_assocs)?;
    debug_write_lines_sorted(DEBUG_TITLES_PATH, &titles_verbatim)?;
    debug_write_lines_sorted(DEBUG_TITLES_NORM_PATH, &titles_norm)?;

    elapsed("titles");

    let num_assocs_found: usize = htmls
        .iter().map(|x| x.assocs.len()).sum();
    assert_eq!(num_assocs, num_assocs_found);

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

    elapsed("assocs stripped");

    let first_raw: &Vec<String> = assocs_raw_stripped.first().unwrap();
    debug_write_lines_sorted(DEBUG_ASSOCS_SAMPLE_RAW_PATH, &first_raw)?;

    let assocs_results: Vec<Vec<Result<ParseResult>>> = assocs_raw_stripped
        .par_iter()
        .map(|g| g.iter().map(|s| parse_assoc_html(s)).collect())
        .collect();

    elapsed("assocs parsed");

    let ids_assocs: Vec<(i64, String)> = assocs_results.iter()
        .map(filter_oks)
        .zip(ids.iter().cloned())
        .map(swap)
        .map(zipcopy)
        .flatten()
        .flat_map(|(id, r)| repeat(id).zip(r.names().into_iter()))
        .collect();
    elapsed("assocs zipped");

    // assocs (NB: unique) mapped to the ingredients they're referenced by
    let assocs: HashMap<&str, HashSet<i64>> = ids_assocs.iter()
        .fold(Default::default(), |mut m, (id, assoc)| {
            m.entry(assoc).or_default().insert(*id);
            m
        });
    assert_eq!(1227, assocs.len());

    let (ok, err) = assocs_results
        .into_iter()
        .flatten()
        .partition::<Vec<_>, _>(Result::is_ok);
    assert_eq!(21285, ok.len());
    assert_eq!(8646, err.len());
    assert_eq!(num_assocs, ok.len() + err.len());

    let oks: Vec<String> = ok
        .iter()
        .map(|x| x.as_ref().unwrap())
        .map(|x| x.names().iter().sorted().join(" | "))
        .unique()
        .collect();
    debug_write_lines_sorted(DEBUG_ASSOCS_PARSED_OK_PATH, &oks)?;

    let errs: Vec<String> = err
        .iter()
        .map(|x| x.as_ref().unwrap_err())
        .map(|x| x.to_string())
        .unique()
        .collect();
    debug_write_lines_sorted(DEBUG_ASSOCS_PARSED_ERR_PATH, &errs)?;


    /*
    now that assocs are parsed in a proportion which is pretty substantial...
    must match them to titles to create the graph.

    create a list of stringsets which identify a particular ingredient
    for all assocs, if any of the parsed names match a term in another stringset
    then the two ingredients are connected. 1) the ingredient owning the assoc and
    2) the ingredient represented by the string set.

    maybe instead of list of sets, it's a hashtable (term -> ID)
    then

    maybe a hashtable of terms for matching
    term -> set of IDs
    then scan assocs and add


    two ingredients are connected if an assoc term matches a title term
     */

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
    assert_eq!(titles_norm.iter().unique().count() + 1, titles_norm.len());
    assert_eq!(titles_norm.len(), ids.len());
    assert_eq!(titles_raw.iter().unique().count(), titles_raw.len());

    let title_terms: HashMap<i64, String> = ids.iter().zip(titles_norm.iter())
        .fold(Default::default(), |mut m, (&id, s)| {
            m.insert(id, s.clone());
            m
        });

    let cxns: HashSet<(i64, i64)> = connect(&title_terms, &assocs);
    assert_eq!(13361, cxns.len());
    elapsed("cxns created");

    assert_eq!(0,
               cxns.iter().filter(|(a, b)| a == b).count()
    );

    let flattened_len = title_terms.len() * title_terms.len();
    let matrix: Vec<f32> = make_matrix(title_terms.len(), &cxns);

    elapsed("matrix filled");

    let mut container = pb::TransferContainer::default();
    container.matrix = matrix;
    container.count = i64::try_from(title_terms.len())?;
    container.titles = title_terms;

    let mut buf: Vec<u8> = Vec::new();
    container.encode(&mut buf);
    let s = base64::encode(buf);
    let js = json!({
        "b64": s,
    });
    fs::write("../build/generated/ingredients.protodata.json", js.to_string())?;

    /*
    TODO
    serialize to string
    b64 encode
    json {"b64": encoded}
    dump to string
    write to file
    ./build/generated/ingredients.protodata.json
     */

    elapsed("done");
    Ok(())
}

fn make_matrix(count: usize, cxns: &HashSet<(i64, i64)>) -> Vec<f32> {
    let mut out: Vec<f32> = vec![0.0; count * count];
    let mut insert = |a: usize, b: usize| {
        let r: usize = a - 1;
        let c: usize = b - 1;
        out[count * r + c] = 1.0;
    };
    for (a, b) in cxns.iter() {
        let a = (*a).try_into().unwrap();
        let b = (*b).try_into().unwrap();
        insert(a, b);
        insert(b, a);
    }
    out
}

fn connect(titles: &HashMap<i64, String>, assocs: &HashMap<&str, HashSet<i64>>) -> HashSet<(i64, i64)> {
    let mut out: HashSet<(i64, i64)> = Default::default();
    for (id, title) in titles.iter() {
        if assocs.contains_key(title.as_str()) {
            for id2 in assocs.get(title.as_str()).or(Default::default()).unwrap().iter() {
                let fst = min(id, id2);
                let snd = max(id, id2);
                &out.insert((*fst, *snd));
            }
        }
    }
    return out;
}

fn swap<T, U>((a, b): (T, U)) -> (U, T) {
    (b, a)
}

fn filter_oks<T>(vec: &Vec<Result<T>>) -> Vec<&T> {
    vec.iter().filter_map(|x| x.as_ref().ok()).collect()
}

// zips vec with copies of c
fn zipcopy<C: Copy, T>((c, vec): (C, Vec<&T>)) -> Vec<(C, &T)> {
    vec.into_iter().map(|t| (c, t)).collect()
}

fn unused_files(used_indices: &[usize], paths: &[PathBuf]) -> Vec<String> {
    let used_indices = HashSet::<&usize>::from_iter(used_indices.iter());
    paths
        .iter()
        .enumerate()
        .filter(|(i, _)| !used_indices.contains(i))
        .map(|(_, e)| e.to_string_lossy().into_owned())
        .collect::<Vec<String>>()
}


fn debug_write_lines_sorted(path: &str, xs: &[String]) -> anyhow::Result<()> {
    let sorted: Vec<String> = xs.to_vec().into_iter().sorted().collect();
    let out = sorted.join("\n");
    fs::write(path, out)?;
    Ok(())
}

pub fn get_some_titles() -> Result<Vec<String>> {
    let paths = &file_paths_sorted(BOOK_PATH)?[11..12];
    assert_eq!(1, paths.len());
    let strings = files_to_strings(paths)?;
    let parses = parse_html(&strings);
    let (_, elements) = get_elements(&parses);
    assert_eq!(14, elements.len());
    let titles_verbatim = get_titles_verbatim(&elements)?;
    Ok(titles_verbatim)
}

fn names_for_matching(titles_og: &[String]) -> Vec<HashSet<String>> {
    // TODO: import nom. create an initial parser that can handle some simple case
    //
    // https://github.com/Geal/nom
    //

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
    return titles_og.iter().map(|s| set! {s.to_owned()}).collect();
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

// transforms...
// "<p>cheese and <strong>eggs</strong></p>"
// to
// "cheese and eggs"
fn strip_tags(s: &str) -> String {
    let mut within_tag = false;
    let mut out = String::new();
    for ch in s.chars() {

        // enter tag state anytime '<' is encountered
        if ch == '<' {
            within_tag = true;
        }

        // write chars if not in tag state
        if !within_tag {
            out.push(ch);
        }

        // exit if '>' is encountered
        if ch == '>' {
            within_tag = false;
        }
    }
    return out;
}

fn files_to_strings(paths: &[PathBuf]) -> std::result::Result<Vec<String>, io::Error> {
    return paths.into_iter().map(fs::read_to_string).collect();
}

fn parse_html(strings: &[String]) -> Vec<Html> {
    return strings.iter().map(|s| Html::parse_document(&s)).collect();
}

fn is_spice() { // TODO
    /*
    TODO SPICES
    ===========
    let static spices = "spices_raw.json"

    # TODO dont depend on title_normalized as it is just for vanity
    current impl: g.title_norm in self.spices
    # TODO right now, "parsley, generally italian" should be reduced down
    to parsley, so dropping what comes after the comma.
    # TODO also try reversing what's before and after the comma
     */
}

fn normalize_titles(titles: &Vec<String>) -> Result<Vec<String>> {
    let mut out = Vec::new();
    for t in titles {
        out.push(normalize_title(t));
    }
    Ok(out)
}

fn normalize_title(title: &str) -> String {
    lazy_static! {
        static ref drop_parens: Regex = Regex::new(r"([^\(]+) \(").unwrap();
        static ref drop_in_general: Regex = Regex::new(r"(.+)—IN GENERAL").unwrap();
    }
    let f = |input: &str| -> String {
        let input = drop_parens.capture_first_group_or_default(input);
        let input = drop_in_general.capture_first_group_or_default(&input);
        let input = input.to_lowercase();
        let input = input.trim();
        return input.to_string();
    };
    f(title)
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

fn get_assoc_htmls(titles: &[String], elems: &[ElementRef]) -> Vec<Result<Vec<String>>> {
    let sel = Selector::parse(".ingredient").unwrap(); // TODO
    let f = |title: &str, elem: &ElementRef| {
        let mut inner = Vec::new();
        for assoc in elem.select(&sel) {
            let s = assoc.inner_html();
            inner.push(s);
        }
        if inner.is_empty() {
            return Err(Error::IngredientHasNoAssocs {
                title: title.to_string(),
                html: elem.html(),
            });
        }
        Ok(inner)
    };
    let mut v = Vec::new();
    for (i, (title, elem)) in izip!(titles, elems).enumerate() {
        let val = f(title, elem).context(format!("0-index: {}", i));
        v.push(val);
    }
    v
}

fn get_titles_verbatim(elems: &[ElementRef]) -> Result<Vec<String>> {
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

fn file_paths_sorted(book_path: &str) -> Result<Vec<PathBuf>> {
    let book_path = package_rel_path(book_path);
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

fn is_xhtml(entry: &DirEntry) -> bool {
    entry
        .file_name()
        .to_str()
        .map(|s| s.ends_with("xhtml"))
        .unwrap_or(false)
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

fn files_to_skip() -> Result<HashSet<String>> {
    let f = fs::read_to_string(DEBUG_UNUSED_FILES)?;
    let lines = f.lines().into_iter().map(|s| s.to_string());
    Ok(HashSet::from_iter(lines.into_iter()))
}

fn package_rel_path(path: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(path)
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
    #[error("failed to capture regex group (op {op:?}, str {str:?})")]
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

    use super::*;

    fn assert_num_files(got: usize) {
        // TODO: may need to report more information.
        // 40 if exclusion information is cached. 100 otherwise.
        assert!(got == 100 || got == 40);
    }

    #[test]
    fn test_readfiles() {
        let htmls = file_paths_sorted(BOOK_PATH).unwrap();
        let files = htmls.into_iter().map(|p| fs::read_to_string(&p));
        assert_num_files(files.len());
    }

    #[test]
    fn test_filepaths() {
        let htmls = file_paths_sorted(BOOK_PATH);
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
            let out = normalize_titles(&vec![test_case.0.to_owned()])?;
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
    fn test_a_to_z_extraction_all_titles() -> Result<(), anyhow::Error> {
        let from = package_rel_path("../book/OEBPS/A-Z.xhtml");
        let f = fs::read_to_string(from)?;
        let doc = Html::parse_document(&f);
        let sel = select_html_az_title();

        let selection = doc.select(&sel);
        let titles: Vec<String> = selection
            .into_iter()
            .map(|e| e.inner_html())
            .collect();
        assert_eq!(829, titles.len());
        Ok(())
    }


    #[test]
    fn test_a_to_z_extraction_simple() -> Result<(), anyhow::Error> {
        let from = package_rel_path("../book/OEBPS/A-Z.xhtml");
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
            ("<p>cheese and <strong>eggs</strong></p>", "cheese and eggs"),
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
            let out = names_for_matching(&vec![test_case.0.to_owned()]);
            if let out = out.first().ok_or(anyhow!("w/e"))? {
                let out: HashSet<&str> = out.iter().map(|s| s.as_str()).collect();
                assert_eq!(out, test_case.1);
                continue;
            }
        }
        Ok(())
    }
}