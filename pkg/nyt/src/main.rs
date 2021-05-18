use std::{fs, io};
use std::collections::{HashMap, HashSet};
use std::hash::Hash;
use std::path::PathBuf;
use std::process::exit;

use itertools::Itertools;

use bible::IngredientNames;
use flavor_common::{from_repo_root, ReadPathsToStrings};
use nyt::index::Index;
use nyt::{json, RecipeID};
use nyt::json::{DeserializeRecipes, Recipe};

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
    let recipes: Vec<json::Recipe> = get_nyt_paths()?
        .read_to_strings()?
        .deserialize_recipes()?;
    let identified = Index::<bible::ID, RecipeID>::identify_recipes(&recipes)?;
    let nyt_searcher = get_nyt_searcher(&identified);
    let ingredient_aliases = bible::ingredient_names()?;
    let map = match_ingredients_to_recipes(&nyt_searcher, &ingredient_aliases);
    export_to_file(map, "debug/nyt.json")?;
    Ok(())
}

fn export_to_file<T>(map: HashMap<i64, HashSet<T>>, path: &str) -> anyhow::Result<()>
    where T: serde::Serialize + Hash + Eq {
    let s = serde_json::to_string(&map)?;
    let p = flavor_common::from_repo_root(path);
    fs::write(p, s)?;
    Ok(())
}

fn get_nyt_searcher<T>(recipes: &HashMap<T, &Recipe>)-> Searcher<T>
    where T: Hash + Eq + Clone {
    let mut searcher = Searcher::new();
    for (id, recipe) in recipes {
        for ing in &recipe.schema.ingredient_phrases {
            searcher.insert(ing.to_owned(), id.clone())
        }
    }
    return searcher;
}

fn get_nyt_paths() -> anyhow::Result<Vec<PathBuf>> {
    let dir = from_repo_root("x/nyt/data");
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

fn match_ingredients_to_recipes<T>(phrases: &Searcher<T>,
                                   ingredient_aliases: &Vec<IngredientNames>)
                                   -> HashMap<bible::ID, HashSet<T>>
    where T: Eq + Hash + Clone {
    let mut ingredient_to_recipe = HashMap::new();
    for s in ingredient_aliases {
        for alias in &s.aliases {
            let matches = phrases.search(&alias);
            ingredient_to_recipe.insert(s.id, matches);
        }
    }
    return ingredient_to_recipe;
}

struct Searcher<T> {
    // (ingredient phrase, recipe ID)
    tuples: Vec<(String, T)>,
}

impl<V> Searcher<V> where
    V: Eq + Hash + Clone {
    fn new() -> Self {
        Searcher { tuples: Vec::new() }
    }

    fn insert(&mut self, k: String, v: V) {
        self.tuples.push((k.to_string().to_lowercase(), v))
    }

    fn search(&self, query: &str) -> HashSet<V> {
        let mut result = HashSet::new();
        for x in &self.tuples {
            if x.0.contains(&query.to_lowercase()) {
                result.insert(x.1.clone());
            }
        }
        return result;
    }
}

#[cfg(test)]
mod tests {
    use flavor_common::TakeUpTo;
    use anyhow::anyhow;

    use crate::*;

    #[test]
    fn test_nyt_value() -> anyhow::Result<()> {
        let test_cases = vec![
            ("flour", vec![
                "https://cooking.nytimes.com/recipes/1019593-baked-apple-cider-doughnuts",
                "https://cooking.nytimes.com/recipes/11289-multicolored-tomato-tartlets",
            ]),
        ];
        let limit = 10;
        let recipes = get_nyt_paths()?
            .take_up_to(limit).to_vec()
            .read_to_strings()?
            .deserialize_recipes()?;
        let identified = Index::<i64, RecipeID>::identify_recipes(&recipes)?;
        let urls = Index::<i64, RecipeID>::map_urls_to_ids(&identified)?;

        let searcher = get_nyt_searcher(&identified);

        for (query, values) in test_cases {
            for value in values {
                let expected = urls.get(value)
                    .ok_or(anyhow!("url should be present"))?;
                assert!(searcher.search(query).contains(expected));
            }
        }
        Ok(())
    }

    #[test]
    fn test_map() -> anyhow::Result<()> {
        let mut phrases_to_recipes: Searcher<String> = Searcher::new();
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

        export_to_file(ingredient_to_recipe, "debug/test.json")?;
        Ok(())
    }

    fn insert_many(searcher: &mut Searcher<String>, recipes: Vec<Vec<String>>) {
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