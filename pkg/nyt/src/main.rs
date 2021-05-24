use std::collections::HashMap;
use std::hash::Hash;
use std::path::PathBuf;
use std::process::exit;
use std::{fs, io};

use itertools::Itertools;

use flavor_common::{from_repo_root, ReadPathsToStrings};
use index::identify_recipes;
use nyt::index::Index;
use nyt::json::{DeserializeRecipes, Recipe};
use nyt::searcher::RecipeIngredientsIndex;
use nyt::{index, json, RecipeID};
use bible::IngredientNames;

fn main() {
    match run() {
        Err(e) => {
            eprintln!("Error: {:#?}", e);
            exit(1);
        }
        _ => {}
    }
}

fn run() -> anyhow::Result<()> {
    let recipes: Vec<json::Recipe> = json::recipes()?;
    let identified = identify_recipes(&recipes);
    let nyt_searcher = RecipeIngredientsIndex::from_recipes(&identified);
    let ingredient_aliases = bible::names::ingredient_names()?;
    let ingredients_recipes = index::match_ingredients_to_recipes(
        &nyt_searcher,
        &ingredient_aliases,
    );
    flavor_common::debug_write_json(
        &ingredients_recipes,
        "nyt.json",
    )?;
    let _index = Index::new(ingredients_recipes);
    Ok(())
}

#[cfg(test)]
mod tests {
    use anyhow::anyhow;

    use flavor_common::{debug_write_json, TakeUpTo};
    use nyt::json::paths;
    use nyt::searcher;

    use crate::*;

    #[test]
    fn test_nyt_value() -> anyhow::Result<()> {
        let test_cases = vec![(
            "flour",
            vec![
                "https://cooking.nytimes.com/recipes/1019593-baked-apple-cider-doughnuts",
                "https://cooking.nytimes.com/recipes/11289-multicolored-tomato-tartlets",
            ],
        )];
        let limit = 10;
        let recipes = paths()?
            .take_up_to(limit)
            .to_vec()
            .read_to_strings()?
            .deserialize_recipes()?;
        let identified =
            identify_recipes(&recipes);
        let urls =
            Index::<i64, RecipeID>::map_urls_to_ids(&identified);

        let searcher = RecipeIngredientsIndex::from_recipes(&identified);

        for (query, values) in test_cases {
            for value in values {
                let expected = urls
                    .get(value)
                    .ok_or(anyhow!("url should be present"))?;
                assert!(searcher.search(query).contains(expected));
            }
        }
        Ok(())
    }

}