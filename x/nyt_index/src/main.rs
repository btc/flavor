use std::{fs, io};
use std::process::exit;
use std::collections::{HashSet, HashMap};
use flavor_common::{from_repo_root, TakeUpTo, ReadPathsToStrings};
use std::io::BufReader;
use std::fs::File;
use serde_json::{Value, Error};
use anyhow::anyhow;
use std::path::{PathBuf};
use std::iter::Filter;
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

    // |limit| allows for quick tests on a subset of the data. invitation to remove or refactor!
    let limit = 10;
    let paths = get_nyt_paths()?;
    let files_as_strings = paths
        .read_to_strings()?
        .take_up_to(limit)
        .to_owned();
    // |serde_values| here at the top-level allows for
    let serde_values = files_as_strings.iter()
        .map(|s| serde_json::from_str(s))
        .collect::<Result<Vec<Value>, _>>()?;
    let nyt_searcher = get_nyt_searcher(serde_values)?;
    let ingredient_aliases = bible::ingredient_names()?;
    let map = match_ingredients_to_recipes(&nyt_searcher, &ingredient_aliases);
    export_to_file(&map, "debug/nyt.json")?;
    Ok(())
}

fn export_to_file(map: &HashMap<i64, HashSet<String>>, path: &str) -> anyhow::Result<()> {
    let s = serde_json::to_string(map)?;
    let p = flavor_common::from_repo_root(path);
    fs::write(p, s)?;
    Ok(())
}

fn get_nyt_searcher(values: Vec<Value>) -> anyhow::Result<Searcher> {
    let mut nyt_tuples = Searcher::new();
    for recipe in values {
        let url = recipe["url"].as_str().ok_or(anyhow!("Failed to get url"))?;
        let ingredients: Vec<String> = recipe["data"]["recipeIngredient"]
            .as_array()
            .ok_or(anyhow!("Failed to get recipeIngredient"))?
            .iter()
            .map(|x| x.to_string())
            .collect();
        for ing in ingredients {
            nyt_tuples.insert(ing, url.to_string());
        }
    }
    return Ok(nyt_tuples);
}

fn get_nyt_paths() -> anyhow::Result<Vec<PathBuf>> {
    let dir = from_repo_root("x/nyt/data");
    let paths: Vec<PathBuf> = fs::read_dir(dir)?
        .map(|res| res.map(|e| e.path()))
        .collect::<Result<Vec<_>, io::Error>>()?
        .into_iter()
        .filter(|p| p.extension().unwrap_or_default() == "json")
        .collect();

    assert_eq!(21068, paths.len());
    return Ok(paths);
}

fn match_ingredients_to_recipes(phrases: &Searcher, ingredient_aliases: &Vec<IngredientNames>)
                                -> HashMap<bible::ID, HashSet<String>> {
    let mut ingredient_to_recipe = HashMap::new();
    for s in ingredient_aliases {
        for alias in &s.aliases {
            let matches = phrases.search(&alias);
            ingredient_to_recipe.insert(s.id, matches);
        }
    }
    return ingredient_to_recipe;
}

struct Searcher {
    tuples: Vec<(String, String)>,
}

impl Searcher {
    fn new() -> Self {
        Searcher { tuples: Vec::new() }
    }

    fn insert(&mut self, k: String, v: String) {
        self.tuples.push((k.to_string().to_lowercase(), v))
    }

    fn search(&self, query: &str) -> HashSet<String> {
        let mut result = HashSet::new();
        for x in &self.tuples {
            if x.0.contains(&query.to_lowercase()) {
                result.insert(x.1.to_owned());
            }
        }
        return result;
    }

}

#[cfg(test)]
mod tests {
    use crate::{Searcher, get_nyt_searcher, match_ingredients_to_recipes, run, export_to_file};
    use std::collections::{HashSet, HashMap};
    use bible::IngredientNames;

    #[test]
    fn test_run() -> anyhow::Result<()> {
        run()
    }



    #[test]
    fn test_nyt_value() -> anyhow::Result<()> {
        let recipe = get_nyt_searcher();
        match get_nyt_searcher() {
            Ok(recipe) => {
                assert!(recipe.search("flour")
                    .contains("https://cooking.nytimes.com/recipes/1020510-7up-cake"));
                assert!(recipe.search("flour")
                    .contains("https://cooking.nytimes.com/recipes/4393-soft-shell-crabs-on-papaya-mango-salsa"));
            }
            Err(e) => {
                println!("{}", e);
                return Err(e);
            }
        }
        Ok(())
    }

    #[test]
    fn test_map() -> anyhow::Result<()> {
        let mut phrases_to_recipes: Searcher = Searcher::new();
        insert_many(&mut phrases_to_recipes, get_nyt_data());

        let ingredient_aliases = bible::ingredient_names()?;
        assert_eq!(ingredient_aliases.len(), 824);

        let ingredient_to_recipe =
            match_ingredients_to_recipes(&phrases_to_recipes, &ingredient_aliases);
        assert_eq!(ingredient_to_recipe.len(), 824);

        assert!(phrases_to_recipes.search("Lime wedges, for garnish").contains("3"));
        assert_eq!(1, phrases_to_recipes.search("Lime wedges, for garnish").len());
        assert!(phrases_to_recipes.search("red bell pepper").contains("3"));
        assert_eq!(1, phrases_to_recipes.search("red bell pepper").len());
        // beans, green ugh
        assert!(phrases_to_recipes.search("green beans").contains("3"));
        assert_eq!(1, phrases_to_recipes.search("green beans").len());
        assert!(phrases_to_recipes.search("snow peas").contains("3"));
        assert_eq!(1, phrases_to_recipes.search("snow peas").len());

        assert!(phrases_to_recipes.search("fish sauce").contains("3"));
        assert!(phrases_to_recipes.search("fish sauce").contains("1"));
        assert_eq!(phrases_to_recipes.search("lime"), phrases_to_recipes.search("Lime"));
        //no fish sauce in veg flavors
        //TODO add aliases so lime appears too
        // assert_eq!(ingredient_to_recipe.get("limes"), Some({});

        export_to_file(&ingredient_to_recipe, "debug/test.json");
        Ok(())
    }

    fn insert_many(searcher: &mut Searcher, recipes: Vec<Vec<String>>) {
        for (i, lines) in recipes.iter().enumerate() {
            for phrase in lines {
                searcher.insert(phrase.to_lowercase(), i.to_string());
            }
        }
    }

    fn strs_to_strings(v: Vec<&str>) -> Vec<String> {
        v.into_iter().map(String::from).collect()
    }

    fn get_nyt_data() -> Vec<Vec<String>> {
        let recipe_1: Vec<&str> = vec!["1/4 cup lightly packed cilantro leaves and stems (white roots, too, if available)",
                                       "2 cloves garlic, roughly chopped",
                                       "1 shallot, sliced",
                                       "1 fresh hot red chile,seeded and roughly chopped",
                                       "2 tablespoons prepared Thai red curry paste"];

        let recipe_2: Vec<&str> = vec!["1 tablespoon coconut oil",
                                       "1 tablespoon grated fresh ginger",
                                       "1 lemongrass stalk, tough outer leaves trimmed off, inner leaves finely chopped",
                                       "Finely grated zest and juice of 1 lime",
                                       "2 teaspoons Asian fish sauce",
                                       "1 teaspoon curry powder"];

        let recipe_3: Vec<&str> = vec!["3/4 teaspoon cumin seeds",
                                       "1/2 teaspoon ground coriander",
                                       "3 tablespoons coconut oil",
                                       "5 ounces sliced shiitake mushrooms (about 3 cups)",
                                       "6 scallions, thinly sliced",
                                       "3 cloves garlic, thinly sliced",
                                       "1 fresh hot red chile, seeded and thinly sliced",
                                       "Kosher salt",
        ];

        let recipe_4: Vec<&str> = vec!["4 ounces thin dried noodles, such as ramen, egg noodles, rice noodles, etc.",
                                       "1 (14-ounce) can full-fat coconut milk",
                                       "1 1/2 tablespoons Asian fish sauce, more to taste",
                                       "Juice of 1/2 lime, plus more to taste",
                                       "1 cup sliced red bell pepper",
                                       "1 cup sliced snow peas or green beans",
                                       "5 ounces baby bok choy, spinach or tatsoi torn into bite-size pieces",
                                       "Lime wedges, for garnish",
                                       "Optional garnishes (use all or any combination of the following): 1/2 cup thinly sliced radishes; torn basil, mint, or cilantro leaves; sesame seeds; halved hard-cooked eggs"
        ];

        vec![
            strs_to_strings(recipe_1),
            strs_to_strings(recipe_2),
            strs_to_strings(recipe_3),
            strs_to_strings(recipe_4),
        ]
    }

}