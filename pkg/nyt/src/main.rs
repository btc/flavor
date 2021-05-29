use std::collections::{HashMap, HashSet};
use std::hash::Hash;
use std::process::exit;

use bible::IngredientNames;
use flavor_common::debug_write_sorted;
use nyt::{DB, RecipeID};
use nyt::matcher::Matcher;

fn main() {
    if let Err(e)  = run() {
        eprintln!("Error: {:#?}", e);
        exit(1);
    }
}

fn run() -> anyhow::Result<()> {
    let db = DB::load()?;
    flavor_common::debug_write_json(&db.ingredients_recipes, "nyt.json")?;
    Ok(())
}

fn write_ingredient_to_recipe_debug_files<T>(
    phrases: &Matcher,
    ingredient_aliases: &Vec<IngredientNames>,
) -> anyhow::Result<()>
where
    T: Eq + Hash + Clone,
{
    let mut not_in_any_recipe: Vec<String> = Vec::new();
    let mut ingredient_to_recipe = HashMap::new();
    for s in ingredient_aliases {
        for alias in &s.aliases {
            let matches: HashSet<RecipeID> = phrases.search(&alias);
            //TODO update to only put one per ingredient
            if matches.is_empty() {
                // This alias matches no recipe lines
                not_in_any_recipe.push(alias.clone());
            }
            ingredient_to_recipe.insert(s.id, matches);
        }
    }
    const DEBUG_ALIASES_PATH: &str = "nyt/not-in-any-recipe.txt";
    debug_write_sorted(&not_in_any_recipe, DEBUG_ALIASES_PATH)
}