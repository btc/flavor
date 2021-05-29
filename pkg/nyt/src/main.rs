use std::process::exit;

use nyt::DB;
use nyt::json;
use nyt::matcher::Matcher;

fn main() {
    if let Err(e)  = run() {
        eprintln!("Error: {:#?}", e);
        exit(1);
    }
}

fn run() -> anyhow::Result<()> {
    let recipes = json::identified_recipes()?;
    let nyt_searcher = Matcher::from_recipes(&recipes);
    let ingredient_aliases = bible::names::ingredient_names()?;
    let ingredients_recipes =
        nyt_searcher.match_ingredients_to_recipes(&ingredient_aliases);
    flavor_common::debug_write_json(&ingredients_recipes, "nyt.json")?;
    let _index = DB::new(ingredients_recipes);
    let db = DB::load()?;
    Ok(())
}

            }
        }
    }
}