use std::{fs, io};
use std::process::exit;
use std::collections::{HashSet, HashMap};
use flavor_common::from_repo_root;
use std::io::BufReader;
use std::fs::File;
use serde_json::{Value, Error};
use anyhow::anyhow;
use std::path::PathBuf;
use std::iter::Filter;
use bible::IngredientNames;

fn main() {
    bible::noop();
    match run() {
        Err(e) => {
            eprintln!("Error: {:#?}", e);
            exit(1);
        }
        _ => {}
    }
}

fn run() -> anyhow::Result<()> {
    let nyt_searcher = get_nyt_searcher()?;
    let ingredient_aliases = bible::ingredient_names()?;
    let set = match_ingredients_to_recipes(&nyt_searcher, &ingredient_aliases);
    assert_eq!(set.len(), ingredient_aliases.len());
    assert!(set.get(&0).is_some());
    let s = serde_json::to_string(&set)?;
    let p = flavor_common::from_repo_root("debug/nyt.json");
    fs::write(p, s)?;
    Ok(())
}

fn get_nyt_searcher() -> anyhow::Result<Searcher> {
    let paths = get_nyt_paths()?;
    let mut nyt_tuples = Searcher::new();
    for path in paths {
        let buf_reader = BufReader::new(File::open(path)?);
        let recipe: Value = serde_json::from_reader(buf_reader)?;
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

    fn insert_many(&mut self, recipes: Vec<Vec<String>>) {
        for (i, lines) in recipes.iter().enumerate() {
            for phrase in lines {
                self.insert(phrase.to_lowercase(), i.to_string());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::{Searcher, get_nyt_searcher, match_ingredients_to_recipes, run};
    use std::collections::{HashSet, HashMap};
    use bible::IngredientNames;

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

    #[test]
    fn test_run() -> anyhow::Result<()> {
        run()
    }


    //
    // #[test]
    // fn test_nyt_value() -> anyhow::Result<()> {
    //     let recipe = get_nyt_searcher();
    //     match get_nyt_searcher() {
    //         Ok(recipe) => {
    //             assert!(recipe.search("flour")
    //                 .contains("https://cooking.nytimes.com/recipes/1020510-7up-cake"));
    //             assert!(recipe.search("flour")
    //                 .contains("https://cooking.nytimes.com/recipes/4393-soft-shell-crabs-on-papaya-mango-salsa"));
    //         }
    //         Err(e) => {
    //             println!("{}", e);
    //             return Err(e);
    //         }
    //     }
    //     Ok(())
    // }
    //
    // #[test]
    // fn test_map() -> anyhow::Result<()> {
    //     let mut phrases_to_recipes: Searcher = Searcher::new();
    //     phrases_to_recipes.insert_many(get_nyt_data());
    //
    //     let ingredient_aliases = bible::ingredient_names()?;
    //     assert_eq!(ingredient_aliases.len(), 824);
    //
    //     let ingredient_to_recipe =
    //         match_ingredients_to_recipes(&phrases_to_recipes, ingredient_aliases);
    //     assert_eq!(ingredient_to_recipe.len(), 824);
    //
    //     let mut test_set = HashSet::new();
    //     test_set.insert("3".to_string());
    //     assert_eq!(phrases_to_recipes.search("Lime wedges, for garnish"), test_set);
    //     assert_eq!(phrases_to_recipes.search("red bell pepper"), test_set);
    //     // beans, green ugh
    //     assert!(phrases_to_recipes.search("green beans").contains("3"));
    //     assert_eq!(phrases_to_recipes.search("snow peas"), test_set);
    //
    //     test_set.insert("1".to_string());
    //     assert_eq!(phrases_to_recipes.search("fish sauce"), test_set);
    //     assert_eq!(phrases_to_recipes.search("Lime"), test_set);
    //     assert_eq!(phrases_to_recipes.search("lime"), test_set);
    //     //no fish sauce in veg flavors
    //     //TODO add aliases so lime appears too
    //     // assert_eq!(ingredient_to_recipe.get("limes"), Some({});
    //
    //     Ok(())
    // }
}