use std::collections::{HashMap, HashSet};
use std::hash::Hash;

use crate::json::Recipe;
use bible::IngredientNames;
use crate::RecipeID;
use crate::index::MapOfSets;

struct RecipeIngredient {
    recipe_id: RecipeID,
    phrase: String,
}

pub struct RecipeIngredientsIndex {
    recipe_ingredients: Vec<RecipeIngredient>,
}

impl RecipeIngredientsIndex {
    pub fn from_recipes(recipes: &HashMap<RecipeID, &Recipe>) -> Self {
        let mut recipe_ingredient_index = RecipeIngredientsIndex::new();
        for (id, recipe) in recipes {
            for (i, ing) in &mut recipe.schema.ingredient_phrases.iter().enumerate() {
                recipe_ingredient_index.insert(id.clone(), ing.to_owned());
            }
        }
        return recipe_ingredient_index;
    }

    pub fn new() -> Self {
        RecipeIngredientsIndex { recipe_ingredients: Vec::new() }
    }

    pub fn insert(&mut self, id: RecipeID, phrase: String) {
        self.recipe_ingredients.push(RecipeIngredient {
            recipe_id: id,
            phrase: phrase.to_lowercase(),
        });
    }

    pub fn search_debug(&self, query: &str) -> HashSet<RecipeID> {
        let mut result = HashSet::new();
        for recipeIngredient in &self.recipe_ingredients {
            if recipeIngredient.phrase.contains(&query.to_lowercase()) {
                result.insert(recipeIngredient.recipe_id.clone());
            }
        }
        return result;
    }

    pub fn search(&self, query: &str) -> HashSet<RecipeID> {
        return self
            .search_debug(query)
            .iter()
            .map(|(id)| id.clone())
            .collect();
    }

    pub fn match_ingredients_to_recipes(&self,
                                        ingredients: &Vec<IngredientNames>,
    ) -> MapOfSets<bible::IngredientID, RecipeID>
    {
        let mut ingredient_to_recipe: MapOfSets<bible::IngredientID, RecipeID> = HashMap::new();
        for ingredient in ingredients {
            for alias in &ingredient.aliases {
                let matches: HashSet<RecipeID> = self.search(&alias);
                ingredient_to_recipe.entry(ingredient.id).or_default().extend(matches);
            }
        }
        return ingredient_to_recipe;
    }
}
