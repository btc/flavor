use std::process::exit;

use flavor_common::{debug_write_json, debug_write_sorted};
use nyt::Database;

fn main() {
    if let Err(e) = run() {
        eprintln!("Error: {:#?}", e);
        exit(1);
    }
}

fn run() -> anyhow::Result<()> {
    let db = Database::load()?;
    debug_write_json(&db.ingredients_recipes, "nyt.json")?;
    debug_write_sorted(
        &db.ingredients_not_in_a_recipe(),
        "nyt/not-in-any-recipe.txt",
    )?;
    Ok(())
}