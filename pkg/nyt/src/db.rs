use std::collections::{HashMap, HashSet};
use std::hash::Hash;

use crate::json::Recipe;
use crate::matcher::Matcher;
use crate::{json, RecipeID};
use bible::IngredientNames;

pub type MapOfSets<A, B> = HashMap<A, HashSet<B>>;

pub struct DB {
    pub recipe_ingredients: MapOfSets<RecipeID, bible::IngredientID>,
    pub ingredients_recipes: MapOfSets<bible::IngredientID, RecipeID>,
}

impl DB {
    pub fn load() -> anyhow::Result<Self> {
        let ingredients = bible::names::ingredient_names()?;
        let identified_recipes = json::identified_recipes()?;
        let nyt_searcher = Matcher::from_recipes(&identified_recipes);
        let ingredients_recipes =
            nyt_searcher.match_ingredients_to_recipes(&ingredients);
        let recipe_ingredients = invert(&ingredients_recipes);
        Ok(Self {
            recipe_ingredients,
            ingredients_recipes,
        })
    }

    pub fn num_recipes_containing(
        &self,
        ingredient: bible::IngredientID,
    ) -> usize {
        self.recipes_containing_ingredient(ingredient).len()
    }

    pub fn ingredient_count(&self) -> usize {
        self.ingredients_recipes.len()
    }

    pub fn num_ingredients_in_recipe(&self, r: RecipeID) -> usize {
        self.recipe_ingredients.get(&r).map_or(0, HashSet::len)
    }

    pub fn recipes_containing_ingredient(
        &self,
        ingredient: bible::IngredientID,
    ) -> Vec<RecipeID> {
        self.ingredients_recipes
            .get(&ingredient)
            .map_or_else(Default::default, |s| s.clone().into_iter().collect())
    }

    pub fn num_recipes(&self) -> usize {
        self.recipe_ingredients.len()
    }

    pub fn ingredients_in_a_recipe(
        &self,
    ) -> impl Iterator<Item = &bible::IngredientID> {
        self.ingredients_recipes.keys()
    }

    pub fn identified_recipes() -> anyhow::Result<HashMap<RecipeID, Recipe>> {
        json::identified_recipes()
    }

    pub fn ingredients_not_in_a_recipe(
        &self,
    ) -> anyhow::Result<HashSet<bible::IngredientID>> {
        Ok(bible::names::ingredient_names()?
            .iter()
            .map(|n| n.id)
            .filter(|id| !self.ingredients_recipes.contains_key(id))
            .collect())
    }
}

fn invert<A, B>(input: &MapOfSets<A, B>) -> MapOfSets<B, A>
where
    A: Hash + Eq + Copy,
    B: Hash + Eq + Copy,
{
    let mut output = MapOfSets::new();
    for (&a, set) in input {
        for &b in set {
            output.entry(b).or_default().insert(a);
        }
    }
    output
}