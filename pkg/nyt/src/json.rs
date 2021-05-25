use std::path::PathBuf;
use std::{fs, io};

use anyhow::anyhow;
use anyhow::Result;
use itertools::Itertools;
use serde::Deserialize;

use crate::RecipeID;
use flavor_common::{from_repo_root, ReadPathsToStrings};
use std::collections::HashMap;

#[derive(Deserialize)]
pub struct Recipe {
    pub url: String,

    #[serde(rename(deserialize = "data"))]
    pub schema: RecipeSchemaMarkup,
}

/*
see https://schema.org/Recipe
also https://developers.google.com/search/docs/data-types/recipe#structured-data-type-definitions
 */
#[derive(Deserialize)]
pub struct RecipeSchemaMarkup {
    pub image: String,

    pub name: String,

    #[serde(rename(deserialize = "recipeIngredient"))]
    pub ingredient_phrases: Vec<String>,

    #[serde(rename(deserialize = "aggregateRating"))]
    pub rating: Option<Rating>,
    /*
    TODO(btc): additionally, can parse these fields:

     for cuisine categories:
        "recipeCuisine": "american",

     for misc tags:
        "recipeCategory": "dinner, lunch, quick, weeknight, beans, soups and stews, vegetables, main course",

     for ingredient matching:
        "keywords": "cherry tomatoes, chicken stock, lemon, parsley, vegetable broth, white beans, fall, winter, vegetarian",
    */
}

#[derive(Deserialize)]
pub struct Rating {
    #[serde(rename(deserialize = "ratingValue"))]
    pub value: i32,
    #[serde(rename(deserialize = "ratingCount"))]
    pub count: i32,
}

pub trait DeserializeRecipes {
    fn deserialize_recipes(&self) -> serde_json::Result<Vec<Recipe>>;
}

impl<T: AsRef<str>> DeserializeRecipes for Vec<T> {
    fn deserialize_recipes(&self) -> serde_json::Result<Vec<Recipe>> {
        self.iter()
            .map(|s| serde_json::from_str(s.as_ref()))
            .collect()
    }
}

pub fn recipes() -> anyhow::Result<Vec<Recipe>> {
    paths()?
        .read_to_strings()?
        .deserialize_recipes()
        .map_err(|_| anyhow!("failed to deserialize"))
}

pub fn paths() -> anyhow::Result<Vec<PathBuf>> {
    let dir = from_repo_root("data/nyt/rsm");
    let paths: Vec<PathBuf> = fs::read_dir(dir)?
        .map(|res| res.map(|e| e.path()))
        .collect::<Result<Vec<_>, io::Error>>()?
        .into_iter()
        .filter(|p| p.extension().unwrap_or_default() == "json")
        .sorted()
        .collect();

    assert_eq!(21068, paths.len());
    return Ok(paths);
}

pub fn identified_recipes() -> Result<HashMap<RecipeID, Recipe>> {
    let recipes = recipes()?;
    let identified = (0..).map(RecipeID::from).zip(recipes).collect();
    Ok(identified)
}

pub fn identify_recipes<I>(
    recipes: I,
) -> HashMap<RecipeID, Recipe>
    where
        I: IntoIterator<Item = Recipe>,
{
    (0..).map(RecipeID::from).zip(recipes).collect()
}