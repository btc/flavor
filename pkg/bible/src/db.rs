use crate::ingredient_html::IngredientHtml;
use crate::{file_paths_sorted, parse_html, BOOK_PATH};
use anyhow::Result;
use flavor_common::{from_repo_root, ReadPathsToStrings};
use scraper::Html;
use std::cell::{Ref, RefCell};
use std::rc::Rc;
use std::sync::Arc;

pub struct DB {
    files: Rc<Vec<String>>,
    htmls: Vec<IngredientHtml>,
}

impl DB {
    fn load() -> Result<Self> {
        let paths = file_paths_sorted(from_repo_root(BOOK_PATH))?;
        let files: Rc<Vec<String>> = paths.read_to_strings()?.into();
        let (_, htmls) = IngredientHtml::parse_lines(&files);

        Ok(Self { files, htmls })
    }
}