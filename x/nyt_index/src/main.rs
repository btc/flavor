use std::fs;
use std::process::exit;
use std::collections::HashSet;
use flavor_common::from_repo_root;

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
    let dir = from_repo_root("x/nyt/data");
    let _paths = fs::read_dir(dir);

    Ok(())
}

struct FlattenedLists {
    tuples: Vec<(String, String)>,
}

impl FlattenedLists {
    fn new() -> Self {
        FlattenedLists { tuples: Vec::new() }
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
    use std::fs;
    use crate::FlattenedLists;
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

    // TODO: delete
    fn get_ingredient_names() -> Vec<IngredientAliases> {
        let filename = "../../debug/etl/titles-norm.txt";
        fs::read_to_string(filename)
            .expect("Something went wrong reading the file")
            .lines()
            .map(|s| new_struct_from_string(s))
            .collect()
    }

    // TODO: delete
    fn new_struct_from_string(x: &str) -> IngredientAliases {
        let mut h = HashSet::new();
        h.insert(String::from(x));
        IngredientAliases {
            id: String::from(x),
            aliases: h,
        }
    }

    // TODO: delete
    struct IngredientAliases {
        id: String,
        aliases: HashSet<String>,
    }

    fn match_ingredients_to_recipes(phrases: &FlattenedLists, ingredient_aliases: Vec<IngredientNames>)
                                    -> HashMap<bible::ID, HashSet<String>> {
        let mut ingredient_to_recipe = HashMap::new();
        for s in ingredient_aliases {
            for alias in s.aliases {
                let matches = phrases.search(&alias);
                ingredient_to_recipe.insert(s.id, matches);
            }
        }
        return ingredient_to_recipe;
    }

    #[test]
    fn test_map() -> anyhow::Result<()> {
        let mut phrases_to_recipes: FlattenedLists = FlattenedLists::new();
        phrases_to_recipes.insert_many(get_nyt_data());

        let ingredient_aliases = bible::ingredient_names()?;
        assert_eq!(ingredient_aliases.len(), 824);

        let ingredient_to_recipe =
            match_ingredients_to_recipes(&phrases_to_recipes, ingredient_aliases);
        assert_eq!(ingredient_to_recipe.len(), 824);

        let mut test_set = HashSet::new();
        test_set.insert("3".to_string());
        assert_eq!(phrases_to_recipes.search("Lime wedges, for garnish"), test_set);
        assert_eq!(phrases_to_recipes.search("red bell pepper"), test_set);
        // beans, green ugh
        assert_eq!(phrases_to_recipes.search("green beans"), test_set);
        assert_eq!(phrases_to_recipes.search("snow peas"), test_set);

        test_set.insert("1".to_string());
        assert_eq!(phrases_to_recipes.search("fish sauce"), test_set);
        assert_eq!(phrases_to_recipes.search("Lime"), test_set);
        assert_eq!(phrases_to_recipes.search("lime"), test_set);
        //no fish sauce in veg flavors
        //TODO add aliases so lime appears too
        // assert_eq!(ingredient_to_recipe.get("limes"), Some({});

        Ok(())
    }
}