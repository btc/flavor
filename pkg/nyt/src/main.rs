use std::collections::{HashMap, HashSet};
use std::hash::Hash;
use std::process::exit;

use bible::IngredientNames;
use flavor_common::debug_write_sorted;
use nyt::{RecipeID, DB};

fn main() {
    if let Err(e) = run() {
        eprintln!("Error: {:#?}", e);
        exit(1);
    }
}

fn run() -> anyhow::Result<()> {
    let db = DB::load()?;
    flavor_common::debug_write_json(&db.ingredients_recipes, "nyt.json")?;
    write_ingredient_to_recipe_debug_files(&db)?;
    Ok(())
}

fn write_ingredient_to_recipe_debug_files(db: &DB) -> anyhow::Result<()> {
    let not_in_any_recipe = db
        .ingredients_not_in_a_recipe()
        .iter()
        .map(|&id| db.ingredient_name(id))
        .collect::<Vec<&str>>();
    const DEBUG_ALIASES_PATH: &str = "nyt/not-in-any-recipe.txt";
    debug_write_sorted(&not_in_any_recipe, DEBUG_ALIASES_PATH)
}