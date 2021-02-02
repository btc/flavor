use std::process::exit;

fn main() {
    match flavordb::run() {
        Err(e) => {
            println!("{}", e);
            exit(1);
        }
        _ => {}
    }
}

pub mod flavordb {
    use std::error::Error;
    use crate::graph;
    use scraper::{Html, Selector, ElementRef};
    use std::{io, fs, mem};
    use crate::pb;
    use std::path::PathBuf;
    use walkdir::{WalkDir, DirEntry};
    use std::convert::TryInto;
    use regex::Regex;

    const BOOK_PATH: &str = "../book";

    pub fn run() -> Result<(), Box<dyn Error>> {

        let paths = {
            let mut p = filepaths(BOOK_PATH)?;
            p.sort();
            p
        };
        let strings = files_to_strings(&paths)?;
        let parses = parse_html(&strings);

        let elements = get_elements(&parses);
        let count: i64 = elements.len().try_into()?;
        let ids: Vec<i64> = (1..count).into_iter().collect();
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

    fn files_to_strings(paths: &[PathBuf]) -> Result<Vec<String>, io::Error> {
        return paths
            .into_iter()
            .map(fs::read_to_string)
            .collect();
    }

    fn parse_html(strings: &[String]) -> Vec<Html> {
        return strings
            .iter()
            .map(|s| Html::parse_document(&s))
            .collect();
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

    fn normalize_titles(titles: & Vec<String>) -> Result<Vec<String>, Box<dyn Error>> {
        let drop_parens = Regex::new(r"([^\(]+) \(")?;
        let drop_in_general = Regex::new( r"(.+)—IN GENERAL")?;
        let f = |t| {
            for caps in drop_parens.captures_iter(t) {
                let wo_parens = caps.get(1)
                    .ok_or(format!("err dropping parens from title: {}", t))?.as_str();

                for caps in drop_in_general.captures_iter(wo_parens) {
                    let wo_in_general = caps.get(1)
                        .ok_or(format!("err dropping `in general` from title: {}", t))?.as_str();

                    let lowered = wo_in_general.to_lowercase();
                    return Ok(lowered);
                }
            }
            Err(format!("failed to normalize title: {}", t))
        };
        let mut out = Vec::new();
        for t in titles {
            out.push(f(t)?);
        }
        Ok(out)
    }

    fn get_elements(parses: & Vec<Html>) -> Vec<ElementRef> {
        let sel = Selector::parse(".recipe")
            .unwrap(); // TODO
        let mut out = Vec::new();
        for parse in parses {
            for elem in parse.select(&sel) {
                out.push(elem);
            }
        }
        out
    }

    fn get_assoc_htmls(elems: &[ElementRef]) -> Result<Vec<Vec<String>>, String> {
        let sel = Selector::parse(".ingredient")
            .unwrap(); // TODO
        let f = |elem: &ElementRef| {
            let mut inner = Vec::new();
            for assoc in elem.select(&sel) {
                let s = assoc.inner_html();
                inner.push(s);
            }
            if inner.is_empty() {
                // TODO maybe we want the title for debugging,
                // or maybe return an error that includes the index of the erroneous element
                return Err(String::from("ingredient has no assoc htmls"));
            }
            Ok(inner)
        };
        let mut v = Vec::new();
        for elem in elems {
            v.push(f(elem)?);
        }
        Ok(v)
    }

    fn get_titles_verbatim(elems: &[ElementRef]) -> Result<Vec<String>, String> {
        let sel = Selector::parse(".recipe-title span.b1")
            .unwrap();// TODO
        let mut out = Vec::new();
        for elem in elems {
            let name = elem
                .select(&sel)
                .next()
                .ok_or("error generating ingredient titles")?
                .inner_html();

            out.push(name);
        }
        Ok(out)
    }

    fn filepaths(book_path: &str) -> Result<Vec<PathBuf>, walkdir::Error> {
        let mut v = Vec::new();
        for entry in WalkDir::new(book_path)
            .into_iter() {
            match entry {
                Ok(e) => {
                    if is_xhtml(&e) {
                        v.push(e.path().to_owned());
                    }
                },
                Err(e) => return Err(e),
            }
        }
        return Ok(v);
    }

    fn is_xhtml(entry: &DirEntry) -> bool {
        entry.file_name()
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
                cliques.push(pb::Clique{ids: clique});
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

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn test_readfiles() {
            let htmls = filepaths(BOOK_PATH).unwrap();
            let files = htmls
                .into_iter()
                .map(|p| fs::read_to_string(&p));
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
    }
}

pub mod pb {
    include!(concat!(env!("OUT_DIR"), "/flavordb.rs"));
}

pub mod graph {

    #[derive(Default)]
    pub struct Graph { } // TODO

    impl Graph {
        pub fn add_node(&mut self, n: i64) {}  // TODO
        pub fn add_edge(&mut self, u: i64, v: i64) {} // TODO
        pub fn find_cliques(&self) -> Vec<Vec<i64>> {
            return Vec::default(); // TODO
        }
    }
}
