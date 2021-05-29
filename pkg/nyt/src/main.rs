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

            }
        }
    }
}