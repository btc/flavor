use std::collections::{HashMap, HashSet};

use crate::db::MapOfSets;
use crate::json::Recipe;
use crate::RecipeID;
use bible::IngredientNames;

pub struct Matcher {
    /// ingredient phrases and the recipes that contain them
    phrase_to_ids: HashMap<String, HashSet<RecipeID>>,
}

impl Matcher {
    pub fn from_recipes(recipes: &HashMap<RecipeID, Recipe>) -> Self {
        let mut recipe_ingredient_index = Matcher::new();
        for (&id, recipe) in recipes {
            for (_, ing) in recipe.schema.ingredient_phrases.iter().enumerate()
            {
                recipe_ingredient_index.insert(id, ing.to_owned());
            }
        }
        return recipe_ingredient_index;
    }

    pub fn new() -> Self {
        Matcher {
            phrase_to_ids: Default::default(),
        }
    }

    pub fn insert(&mut self, id: RecipeID, phrase: String) {
        self.phrase_to_ids
            .entry(phrase.to_lowercase())
            .or_default()
            .insert(id);
    }

    pub fn search_debug(&self, query: &str) -> HashSet<RecipeID> {
        let mut result = HashSet::new();
        for (phrase, recipes) in &self.phrase_to_ids {
            if phrase.contains(&query.to_lowercase()) {
                result.extend(recipes);
            }
        }
        return result;
    }

    pub fn search(&self, query: &str) -> HashSet<RecipeID> {
        return self.search_debug(query).into_iter().collect();
    }

    // TODO(btc): maybe this method belongs on DB type
    pub fn match_ingredients_to_recipes(
        &self,
        ingredients: &Vec<IngredientNames>,
    ) -> MapOfSets<bible::IngredientID, RecipeID> {
        let mut ingredient_to_recipe: MapOfSets<bible::IngredientID, RecipeID> =
            HashMap::new();
        for ingredient in ingredients {
            for alias in &ingredient.aliases {
                let matches: HashSet<RecipeID> = self.search(&alias);
                ingredient_to_recipe
                    .entry(ingredient.id)
                    .or_default()
                    .extend(matches);
            }
        }
        return ingredient_to_recipe;
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use anyhow::anyhow;

    use super::Matcher;
    use crate::json::{identify_recipes, paths};
    use crate::json::{DeserializeRecipes, Recipe};
    use crate::RecipeID;
    use flavor_common::ReadPathsToStrings;
    use flavor_common::TakeUpTo;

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