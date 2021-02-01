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

pub mod flavordb {
    use std::error::Error;
    use scraper::{Html, Selector};
    use std::{io, fs};
    use crate::pb;
    use crate::visitors;
    use crate::parse;
    use std::path::PathBuf;
    use walkdir::{WalkDir, DirEntry};

    const BOOK_PATH: &str = "../book";

    pub fn run() -> Result<(), Box<dyn Error>> {

        let mut paths = filepaths(BOOK_PATH)?;
        paths.sort();

        let files: Result<Vec<String>, io::Error> = paths
            .into_iter()
            .map(fs::read_to_string)
            .collect();

        let visitors: Vec<Box<dyn parse::Visitor>> = Vec::new();
        let mut parser = parse::Parser::new();

        let cliques = visitors::Cliques::default();
        let assocs = visitors::Assocs::default();

        parser.visitors.push(Box::new(assocs));
        parser.visitors.push(Box::new(cliques));

        /*
        let recipes: Vec<Recipe> = files?
            .into_iter()
            .map(parse_recipes).flatten().collect();

        println!("num recipes: {}", recipes.len());
         */

        let ingredients = Vec::new();
        let mut container = pb::TransferContainer::default();
        for g in ingredients {
            container.ingredients.push(g);
        }
        for mut v in visitors {
            v.visit_container(&mut container);
        }
        return Ok(())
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

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn test_readfiles() {
            let htmls = filepaths(BOOK_PATH).unwrap();
            let files = htmls
                .into_iter()
                .map(|p|fs::read_to_string(&p));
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

pub mod visitors {
    use crate::graph;
    use crate::parse;
    use crate::pb;

    #[derive(Default)]
    pub struct Assocs {
    }

    impl parse::Visitor for Assocs {
        fn visit_ingredient(&mut self, parse: &parse::Ingredient, pb: &mut pb::Ingredient) {
            // TODO go through affinities and assocs
        }
    }

    #[derive(Default)]
    pub struct Cliques {
        graph: graph::Graph,
    }

    impl parse::Visitor for Cliques {
        fn visit_ingredient(&mut self, _: &parse::Ingredient, g: &mut pb::Ingredient) {
            self.graph.add_node(g.id);
            for &v in &g.assocs_ids {
                self.graph.add_edge(g.id, v);
            }
        }

        fn visit_container(&mut self, pb: &mut pb::TransferContainer) {
            for clique in self.graph.find_cliques() {
                pb.cliques.push(pb::Clique{ids: clique});
            }
        }
    }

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

mod parse {

    use crate::pb;
    use std::error::Error;
    use scraper::{Html, Selector, ElementRef};
    use walkdir::{WalkDir, DirEntry};

    pub trait Visitor {
        fn visit_ingredient(&mut self, parse: &Ingredient, pb: &mut pb::Ingredient) {}
        fn visit_assoc(&mut self, text: &str, rating: u8) {}
        fn visit_affinity(&mut self, text: &str) {}
        fn visit_container(&mut self, pb: &mut pb::TransferContainer) {}
    }

    pub struct Parser {
        next_id: i64,
        pub visitors: Vec<Box<dyn Visitor>>,
        sel_ingredient: Selector,
        sel_assoc_htmls: Selector,
        sel_ing_title: Selector,
    }

    impl Parser {

        pub fn new() -> Self {

            // TODO find alternative way to handle errors for these selector parses
            Self{
                next_id: 1,
                visitors: vec![],
                sel_ingredient: Selector::parse(".recipe")
                    .unwrap(),
                sel_assoc_htmls: Selector::parse( ".ingredient" )
                    .unwrap(),
                sel_ing_title: Selector::parse( ".recipe-title span.b1" )
                    .unwrap(),
            }
        }

        pub fn parse(&mut self, file: String) -> Result<(), Box<dyn Error>> {

            let parse = Html::parse_document(&file);

            for ingredient_elem in parse.select(&self.sel_ingredient) {

                let mut g = Ingredient{
                    id: self.next_id,
                    sel: ingredient_elem,
                };
                self.next_id += 1;


                // TODO ID generation
                // TODO visit ingredient
                let title = ingredient_elem
                    .select(&self.sel_ing_title)
                    .next()
                    .unwrap() // TODO map_err?
                    .inner_html();
                for assoc_elem in ingredient_elem.select(&self.sel_assoc_htmls) {
                    // TODO visit assoc
                    let text = assoc_elem.inner_html();
                }
            }

            Ok(())
        }
    }

    pub struct Ingredient<'a> {
        id: i64,
        sel: ElementRef<'a>,
    }

    impl Ingredient<'_> {
        pub fn title_normalized() -> String { // TODO ref?
            // m = re.match(\"([^\(]+) \(\", title) grp1
            // m = re.match(\"(.+)—IN GENERAL\", title) grp1
            // title.lower()
            // TODO
            "TODO".to_string()
        }

        // TODO pub fn spices() ?
    }

    /*
    ID GENERATION
    =============
    must happen before visitors receive data

    PROTO WRITES
    ============
        int64 id = 1;
            - TODO. happens when? NB: depends on id generation
        bool is_spice = 2;
        string title_original = 3;
        string title_normalized = 4;
        repeated int64 assocs_ids = 5;
        repeated Assoc assocs = 9;
        string raw_html = 8;
        string spice_timing_string = 10;
     */
}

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


