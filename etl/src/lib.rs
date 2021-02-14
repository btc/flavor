#![allow(dead_code)]
#![allow(warnings, unused)]

use std::collections::HashSet;
use std::convert::TryInto;
use std::num::TryFromIntError;
use std::path::PathBuf;
use std::{fmt, fs, io};

use anyhow::{Context, Result};
use itertools::izip;
use lazy_static::lazy_static;
use literal::{set, SetLiteral};
use log::{debug, error, info, warn};
use regex::Regex;
use scraper::{ElementRef, Html, Selector};
use std::iter::FromIterator;
use walkdir::{DirEntry, WalkDir};

mod combinators;
mod food_data;
pub mod graph;
mod pb;

const BOOK_PATH: &str = "../book";
const DEBUG_ELEMENTS_PATH: &str = "../debug/etl/elements";
const DEBUG_TITLES_PATH: &str = "../debug/etl/titles-verbatim.txt";
const DEBUG_UNUSED_FILES: &str = "../debug/etl/unused-files.txt";

// type Result<T> = std::result::Result<T, Error>;

pub fn run() -> Result<()> {
    pretty_env_logger::init();
    preamble();

    let start = std::time::Instant::now();
    let paths = file_paths_sorted(BOOK_PATH)?;
    info!("num paths: {}", paths.len());
    let strings = files_to_strings(&paths)?;
    info!("parsing...");
    let parses = parse_html(&strings);
    info!("parsed. {:?}", start.elapsed());

    let (parse_indices, elements) = get_elements(&parses);

    let unused = unused_files(parse_indices, paths);
    debug_write_lines(DEBUG_UNUSED_FILES, &unused)?;

    // TODO: time the parsing stage
    // TODO: figure out which html files have no elements.
    //      filter these out from subsequent runs to speed up times.

    assert_eq!(700, elements.len());
    debug_write_elements_html(&elements)?;

    let titles_verbatim = get_titles_verbatim(&elements)?;
    debug_write_lines(DEBUG_TITLES_PATH, &titles_verbatim)?;

    let assocs_html = get_assoc_htmls(&titles_verbatim, &elements);
    let mut count_wo_assocs = debug_get_err_count(&assocs_html);
    assert_eq!(318, count_wo_assocs);

    let canonical_names = names_for_matching(&titles_verbatim);
    let titles_norm = normalize_titles(&titles_verbatim)?;

    let count: i64 = elements.len().try_into()?;
    let ids: Vec<i64> = (0..count).into_iter().collect();
    assert_eq!(700, ids.len());
    let raw_html: Vec<String>;
    let assocs_ids: Vec<Vec<i64>>;
    let titles_short: Vec<String>;
    let is_spice: Vec<bool>;
    let spice_timing: Vec<String>;
    let parse_errors_by_elem = (); // TODO

    let mut container = pb::TransferContainer::default();

    container.cliques.append(&mut cliques());

    Ok(())
}

fn unused_files(used_indices: Vec<usize>, paths: Vec<PathBuf>) -> Vec<String> {
    let used_indices = HashSet::<usize>::from_iter(used_indices.into_iter());
    paths
        .iter()
        .enumerate()
        .filter(|(i, _)| !used_indices.contains(i))
        .map(|(_, e)| e.to_string_lossy().into_owned())
        .collect::<Vec<String>>()
}

fn debug_get_err_count<T>(v: &[Result<T>]) -> usize {
    let mut count = 0;
    for (i, x) in v.iter().enumerate() {
        match x {
            Err(e) => {
                // println!("{}", e);
                count = count + 1;
            }
            Ok(_) => {}
        }
    }
    count
}

fn debug_write_lines(path: &str, xs: &[String]) -> anyhow::Result<()> {
    let out = xs.join("\n");
    fs::write(path, out)?;
    Ok(())
}

fn debug_write_elements_html(xs: &Vec<ElementRef>) -> anyhow::Result<()> {
    for (i, x) in xs.iter().enumerate() {
        let path = format!("{0}/{1}.xhtml", DEBUG_ELEMENTS_PATH, i);
        fs::write(&path, x.html())?;
    }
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
    # SQUASH, WINTER—IN GENERAL, OR MIXED SQUASHES (see also PUMPKIN; SQUASH, ACORN; SQUASH, BUTTERCUP; SQUASH, BUTTERNUT; SQUASH, DELICATA; SQUASH, HUBBARD; SQUASH, KABOCHA)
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
    let mut out = Vec::new();
    for t in titles {
        out.push(f(t));
    }
    Ok(out)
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

// TODO convert collect calls to collect vec where appropriate?

fn file_paths_sorted(book_path: &str) -> Result<Vec<PathBuf>> {
    let exclude = files_to_skip();
    let mut paths: Vec<PathBuf> = WalkDir::new(book_path)
        .into_iter()
        .collect::<std::result::Result<Vec<_>, walkdir::Error>>()?
        .iter()
        .filter(|e| is_xhtml(&e))
        .map(|e| e.path().to_owned())
        .filter(|e| !exclude.contains(&e.to_str().unwrap()))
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

fn files_to_skip() -> HashSet<&'static str> {
    static FILES: &str = r#"
../book/OEBPS/A-Z.xhtml
../book/OEBPS/acknowledgements.xhtml
../book/OEBPS/ad-card.xhtml
../book/OEBPS/appendix001.xhtml
../book/OEBPS/appendix003.xhtml
../book/OEBPS/appendix004.xhtml
../book/OEBPS/chapter001.xhtml
../book/OEBPS/chapter001a.xhtml
../book/OEBPS/chapter002.xhtml
../book/OEBPS/chapter002a.xhtml
../book/OEBPS/chapter003.xhtml
../book/OEBPS/chapter003b.xhtml
../book/OEBPS/chapter003d.xhtml
../book/OEBPS/chapter003f.xhtml
../book/OEBPS/chapter003h.xhtml
../book/OEBPS/chapter003j.xhtml
../book/OEBPS/chapter003l.xhtml
../book/OEBPS/chapter003n.xhtml
../book/OEBPS/chapter003va1.xhtml
../book/OEBPS/chapter003vb.xhtml
../book/OEBPS/chapter003vd.xhtml
../book/OEBPS/chapter003ve1.xhtml
../book/OEBPS/chapter003vf.xhtml
../book/OEBPS/chapter003vg1.xhtml
../book/OEBPS/chapter003vh1.xhtml
../book/OEBPS/chapter003vh3.xhtml
../book/OEBPS/chapter003vi.xhtml
../book/OEBPS/chapter003vl.xhtml
../book/OEBPS/chapter003vm1.xhtml
../book/OEBPS/chapter003vn1.xhtml
../book/OEBPS/chapter003vn3.xhtml
../book/OEBPS/chapter003vn5.xhtml
../book/OEBPS/chapter004a.xhtml
../book/OEBPS/chapter004c.xhtml
../book/OEBPS/chapter004e.xhtml
../book/OEBPS/chapter004g.xhtml
../book/OEBPS/chapter004i.xhtml
../book/OEBPS/chapter004k.xhtml
../book/OEBPS/chapter004m.xhtml
../book/OEBPS/chapter004o.xhtml
../book/OEBPS/chapter004q.xhtml
../book/OEBPS/chapter004s.xhtml
../book/OEBPS/chapter004u.xhtml
../book/OEBPS/chapter004w.xhtml
../book/OEBPS/chapter004y.xhtml
../book/OEBPS/chapter004za.xhtml
../book/OEBPS/copyright.xhtml
../book/OEBPS/cover.xhtml
../book/OEBPS/dedication.xhtml
../book/OEBPS/epigraph.xhtml
../book/OEBPS/epigraph1.xhtml
../book/OEBPS/introduction.xhtml
../book/OEBPS/newsletterSignup.xhtml
../book/OEBPS/personblurb.xhtml
../book/OEBPS/preface003.xhtml
../book/OEBPS/preface004.xhtml
../book/OEBPS/preface005.xhtml
../book/OEBPS/titlepage.xhtml
../book/OEBPS/toc.xhtml
../book/OEBPS/welcome.xhtml
   "#;
    let lines = FILES.lines();
    return HashSet::from_iter(lines.into_iter());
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

    #[test]
    fn test_readfiles() {
        let htmls = file_paths_sorted(BOOK_PATH).unwrap();
        let files = htmls.into_iter().map(|p| fs::read_to_string(&p));
        assert_eq!(100, files.len());
    }

    #[test]
    fn test_filepaths() {
        let htmls = file_paths_sorted(BOOK_PATH);
        let expected_num_files = 100;
        match htmls {
            Ok(htmls) => assert_eq!(expected_num_files, htmls.len()),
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

    #[test]
    #[ignore]
    fn test_canonical_names() -> Result<(), anyhow::Error> {
        let cases: Vec<(&str, HashSet<&str>)> = vec![
            ("APPLES (and APPLE CIDER, APPLE JUICE and/or APPLESAUCE)",
             set!{"apples", "apple cider", "apple juice", "applesauce"}),
            ("SESAME SEEDS—IN GENERAL (aka GOMA)",
             set!{"sesame seeds", "goma"}),
            ("SQUASH, WINTER—IN GENERAL, OR MIXED SQUASHES (see also PUMPKIN; SQUASH, ACORN; SQUASH, BUTTERCUP; SQUASH, BUTTERNUT; SQUASH, DELICATA; SQUASH, HUBBARD; SQUASH, KABOCHA)",
             set!{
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