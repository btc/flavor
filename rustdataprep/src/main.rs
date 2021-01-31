
use walkdir::{DirEntry, WalkDir};
use std::{fs, io};
use std::path::{PathBuf, };
use scraper::{Html, Selector, ElementRef};
use scraper::node::Element;
use std::process::exit;
use std::error::Error;


pub mod pb {
    include!(concat!(env!("OUT_DIR"), "/flavordb.rs"));
}

fn main() {

    match run() {
        Err(e) => {
            println!("{}", e);
            exit(1);
        }
        _ => {}
    }
}

fn run() -> Result<(), Box<dyn Error>> {

    let paths = filepaths(&book_path())?;

    let files: Result<Vec<String>, io::Error> = paths
        .into_iter()
        .map(fs::read_to_string)
        .collect();

    let recipes: Vec<Recipe> = files?
        .into_iter()
        .map(parse_recipes).flatten().collect();

    println!("num recipes: {}", recipes.len());
    return Ok(());
}

struct Parse {
}

struct Recipe{
    assocs: Vec<Assoc>,
}

struct Assoc{
}

impl Assoc {
    fn text(&self) -> String {
        "".to_string()
    }
}

struct Ingredient {
    buf: pb::Ingredient,
}

fn parse_recipes(file: String) -> Vec<Recipe> {

    // TODO(btc): convert from parse error to generic error using `?` notation?
    let sel_recipe = Selector::parse(".recipe").unwrap();
    let sel_recipe_title = Selector::parse( ".recipe-title span.b1" ).expect("hmm");
    let sel_assoc_htmlstrs = Selector::parse( ".ingredient" ).expect("hmm");

    let mut recipes = Vec::new();
    let parse = Html::parse_document(&file);
    for recipe_elem in parse.select(&sel_recipe) {
        //recipe.title = recipeElem.select(&sel_recipe_title).next().unwrap().inner_html();
        let mut assocs = Vec::new();
        for assoc_elem in recipe_elem.select(&sel_assoc_htmlstrs) {
            let assoc = Assoc{
            };
            //    text: assocElem.inner_html(),
            assocs.push(assoc);
        }
        recipes.push(Recipe{
            assocs: assocs,
        });
    }
    return recipes;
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

fn book_path() -> &'static str {
    return "../book";
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_readfiles() {
        let htmls = filepaths(&book_path()).unwrap();
        let files = htmls
            .into_iter()
            .map(|p|fs::read_to_string(&p));
        assert_eq!(100, files.len());
    }

    #[test]
    fn test_filepaths() {
        let htmls = filepaths(&book_path());
        let expected_num_files = 100;
        match htmls {
            Ok(htmls) => assert_eq!(expected_num_files, htmls.len()),
            Err(e) => println!("{}", e),
        }
    }
}