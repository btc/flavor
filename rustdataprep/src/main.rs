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
    use regex::Regex;
    use scraper::{ElementRef, Html, Selector};
    use std::convert::TryInto;
    use std::num::TryFromIntError;
    use std::path::PathBuf;
    use std::{fmt, fs, io};
    use walkdir::{DirEntry, WalkDir};

    const BOOK_PATH: &str = "../book";

    // type Result<T> = std::result::Result<T, Error>;

    pub fn run() -> Result<()> {
        let paths = {
            let mut p = filepaths(BOOK_PATH)?;
            p.sort();
            p
        };
        let strings = files_to_strings(&paths)?;
        let parses = parse_html(&strings);

        let elements = get_elements(&parses);
        let count: i64 = elements.len().try_into()?;
        let ids: Vec<i64> = (0..count).into_iter().collect();
        assert_eq!(700, ids.len());
        let titles_verbatim = get_titles_verbatim(&elements)?;
        let assocs_html = get_assoc_htmls(&elements)?;
        let titles_norm = normalize_titles(&titles_verbatim)?;
        let assocs_ids: Vec<Vec<i64>>;
        let titles_short: Vec<String>;
        let cliques: Vec<pb::Clique>;
        let raw_html: Vec<String>;
        let is_spice: Vec<bool>;
        let spice_timing: Vec<String>;

        let mut container = pb::TransferContainer::default();
        let clique_visitor = Cliques::default();

        let mut cliques = clique_visitor.cliques();
        container.cliques.append(&mut cliques);

        Ok(())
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
        let drop_parens = Regex::new(r"([^\(]+) \(")?;
        let drop_in_general = Regex::new(r"(.+)—IN GENERAL")?;
        let f = |t| -> Result<String> {
            for caps in drop_parens.captures_iter(t) {
                let wo_parens = caps
                    .get(1)
                    .ok_or(Error::RegexCapture {
                        op: "drop parens".to_owned(),
                        str: t.to_owned(),
                    })?
                    .as_str();

                for caps in drop_in_general.captures_iter(wo_parens) {
                    let wo_in_general = caps
                        .get(1)
                        .ok_or(Error::RegexCapture {
                            op: "drop `in general`".to_owned(),
                            str: t.to_owned(),
                        })?
                        .as_str();

                    let lowered = wo_in_general.to_lowercase();
                    return Ok(lowered);
                }
            }
            Err(Error::TitleNormalization(t.to_owned()).into())
        };
        let mut out = Vec::new();
        for t in titles {
            out.push(f(t)?);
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
            let val = f(elem)
                .context(format!("0-index: {}", i))?;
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

    fn filepaths(book_path: &str) -> Result<Vec<PathBuf>> {
        Ok(WalkDir::new(book_path)
            .into_iter()
            .collect::<std::result::Result<Vec<_>, walkdir::Error>>()?
            .iter()
            .filter(|e| is_xhtml(&e))
            .map(|e| e.path().to_owned())
            .collect())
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

        #[test]
        fn test_readfiles() {
            let htmls = filepaths(BOOK_PATH).unwrap();
            let files = htmls.into_iter().map(|p| fs::read_to_string(&p));
            assert_eq!(100, files.len());
        }

        #[test]
        fn test_filepaths() {
            let htmls = filepaths(BOOK_PATH);
            let expected_num_files = 100;
            match htmls {
                Ok(htmls) => assert_eq!(expected_num_files, htmls.len()),
                Err(e) => println!("{}", e),
            }
        }

        #[test]
        fn test_run() {
            match run() {
                Err(e) => {
                    eprintln!("Error: {:?}", e);
                    panic!("");
                }
                _ => {}
            }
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
