use std::process::exit;

fn main() {
    match etl::run() {
        Err(e) => {
            eprintln!("Error: {:#?}", e);
            exit(1);
        }
        _ => {}
    }
}

pub mod etl {
    use crate::graph;
    use crate::pb;
    use anyhow::{Context, Result};
    use lazy_static::lazy_static;
    use literal::{set, SetLiteral};
    use regex::Regex;
    use scraper::{ElementRef, Html, Selector};
    use std::collections::HashSet;
    use std::convert::TryInto;
    use std::num::TryFromIntError;
    use std::path::PathBuf;
    use std::{fmt, fs, io};
    use walkdir::{DirEntry, WalkDir};

    const BOOK_PATH: &str = "../book";

    // type Result<T> = std::result::Result<T, Error>;

    pub fn run() -> Result<()> {
        preamble();

        let paths = file_paths_sorted(BOOK_PATH)?;
        let strings = files_to_strings(&paths)?;
        let parses = parse_html(&strings);

        let elements = get_elements(&parses);
        let count: i64 = elements.len().try_into()?;
        let ids: Vec<i64> = (0..count).into_iter().collect();
        assert_eq!(700, ids.len());
        let titles_verbatim = get_titles_verbatim(&elements)?;
        let titles_norm = normalize_titles(&titles_verbatim)?;
        let raw_html: Vec<String>;
        let assocs_html = get_assoc_htmls(&elements)?;
        let assocs_ids: Vec<Vec<i64>>;
        let titles_short: Vec<String>;
        let cliques: Vec<pb::Clique>;
        let is_spice: Vec<bool>;
        let spice_timing: Vec<String>;
        let canonical_names = canonical_names(&titles_verbatim);

        let mut container = pb::TransferContainer::default();
        let clique_visitor = Cliques::default();

        let mut cliques = clique_visitor.cliques();
        container.cliques.append(&mut cliques);

        Ok(())
    }

    fn canonical_names(titles_og: &[String]) -> Vec<HashSet<String>> {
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

    fn get_elements(parses: &Vec<Html>) -> Vec<ElementRef> {
        let sel = Selector::parse(".recipe").unwrap(); // TODO
        let mut out = Vec::new();
        for parse in parses {
            for elem in parse.select(&sel) {
                out.push(elem);
            }
        }
        assert_eq!(700, out.len());
        out
    }

    fn get_assoc_htmls(elems: &[ElementRef]) -> Result<Vec<Vec<String>>> {
        let sel = Selector::parse(".ingredient").unwrap(); // TODO
        let f = |elem: &ElementRef| {
            let mut inner = Vec::new();
            for assoc in elem.select(&sel) {
                let s = assoc.inner_html();
                inner.push(s);
            }
            if inner.is_empty() {
                // TODO maybe we want the title for debugging,
                // or maybe return an error that includes the index of the erroneous element
                return Err(Error::IngredientHasNoAssocs);
            }
            Ok(inner)
        };
        let mut v = Vec::new();
        for (i, elem) in elems.iter().enumerate() {
            let val = f(elem).context(format!("0-index: {}", i))?;
            v.push(val);
        }
        Ok(v)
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
        let mut paths: Vec<PathBuf> = WalkDir::new(book_path)
            .into_iter()
            .collect::<std::result::Result<Vec<_>, walkdir::Error>>()?
            .iter()
            .filter(|e| is_xhtml(&e))
            .map(|e| e.path().to_owned())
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

    #[derive(Default)]
    pub struct Cliques {
        graph: graph::Graph,
    }

    impl Cliques {
        pub fn cliques(&self) -> Vec<pb::Clique> {
            let mut cliques = Vec::new();
            for clique in self.graph.find_cliques() {
                cliques.push(pb::Clique { ids: clique });
            }
            return cliques;
        }
        /*
        self.graph.add_node(g.id);
        for &v in &g.assocs_ids {
            self.graph.add_edge(g.id, v);
        }

         */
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
        #[error("ingredient has no assocs")]
        IngredientHasNoAssocs,
        #[error("failed to capture regex group (op {op:?}, str {str:?})")]
        RegexCapture { op: String, str: String },
        #[error(transparent)]
        Walkdir(#[from] walkdir::Error),
        #[error("error extracting ingredient (0-index: {index}) title from html:\n{html}")]
        GetTitleHtml { index: usize, html: String },
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        use anyhow::anyhow;
        use literal::{set, SetLiteral};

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
                let out = canonical_names(&vec![test_case.0.to_owned()]);
                if let out = out.first().ok_or(anyhow!("w/e"))? {
                    let out: HashSet<&str> = out.iter().map(|s| s.as_str()).collect();
                    assert_eq!(out, test_case.1);
                    continue;
                }
            }
            Ok(())
        }
    }
}

pub mod pb {
    include!(concat!(env!("OUT_DIR"), "/flavordb.rs"));
}

pub mod graph {

    #[derive(Default)]
    pub struct Graph {} // TODO

    impl Graph {
        pub fn add_node(&mut self, n: i64) {} // TODO
        pub fn add_edge(&mut self, u: i64, v: i64) {} // TODO
        pub fn find_cliques(&self) -> Vec<Vec<i64>> {
            return Vec::default(); // TODO
        }
    }
}