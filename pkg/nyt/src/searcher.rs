use std::collections::{HashMap, HashSet};
use std::hash::Hash;

use crate::json::Recipe;

struct RecipeIngredient<T> {
    recipe_id: T,
    original_wording: String,
}

pub struct RecipeIngredientsIndex<T> {
    recipe_ingredients: Vec<RecipeIngredient<T>>,
}

impl<ID> RecipeIngredientsIndex<ID>
    where
        ID: Eq + Hash + Clone,
{
    pub fn from_recipes(recipes: &HashMap<ID, &Recipe>) -> Self
        where
            ID: Hash + Eq + Clone,
    {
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

    pub fn insert(&mut self, id: ID, original_wording: String) {
        self.recipe_ingredients.push(RecipeIngredient {
            recipe_id: id,
            original_wording,
        });
    }

    pub fn search_debug(&self, query: &str) -> HashSet<(ID)> {
        let mut result = HashSet::new();
        for recipeIngredient in &self.recipe_ingredients {
            if recipeIngredient.original_wording.contains(&query.to_lowercase()) {
                result.insert(recipeIngredient.recipe_id.clone());
            }
        }
        return result;
    }

    pub fn search(&self, query: &str) -> HashSet<ID> {
        return self
            .search_debug(query)
            .iter()
            .map(|(id)| id.clone())
            .collect();
    }
}

pub fn insert_many(
    searcher: &mut RecipeIngredientsIndex<String>,
    recipes: Vec<Vec<String>>,
) {
    for (i, lines) in recipes.iter().enumerate() {
        for phrase in lines {
            searcher.insert(phrase.to_lowercase(), i.to_string());
        }
    }
}
