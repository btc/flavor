use std::process::exit;

use nyt::DB;
use nyt::json;
use nyt::matcher::Matcher;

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

#[cfg(test)]
mod tests {
    use anyhow::anyhow;

    use flavor_common::ReadPathsToStrings;
    use flavor_common::TakeUpTo;
    use nyt::json::{identify_recipes, paths};
    use nyt::json::{DeserializeRecipes, Recipe};
    use nyt::matcher::Matcher;
    use nyt::RecipeID;

    use std::collections::HashMap;

    fn map_urls_to_ids(
        identified: &HashMap<RecipeID, Recipe>,
    ) -> HashMap<&str, RecipeID> {
        identified
            .iter()
            .map(|(&id, r)| (r.url.as_str(), id))
            .collect()
    }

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
        let identified = identify_recipes(recipes);
        let urls = map_urls_to_ids(&identified);

        let searcher = Matcher::from_recipes(&identified);

        for (query, values) in test_cases {
            for value in values {
                let expected =
                    urls.get(value).ok_or(anyhow!("url should be present"))?;
                assert!(searcher.search(query).contains(expected));
            }
        }
        Ok(())
    }
}