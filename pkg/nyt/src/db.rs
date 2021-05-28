use std::collections::{HashMap, HashSet};
use std::hash::Hash;

use crate::matcher::Matcher;
use crate::{json, RecipeID};
use bible::IngredientNames;
use flavor_common::debug_write_sorted;
use std::collections::hash_map::Keys;
use crate::json::Recipe;

const DEBUG_ALIASES_PATH: &str = "nyt/not-in-any-recipe.txt";

pub type MapOfSets<A, B> = HashMap<A, HashSet<B>>;

pub struct DB {
    pub recipe_ingredients: MapOfSets<RecipeID, bible::IngredientID>,
    pub ingredients_recipes: MapOfSets<bible::IngredientID, RecipeID>,
}

impl DB {
    pub fn load() -> anyhow::Result<Self> {
        Ok(Self::new(get_ingredients_recipes_map()?))
    }

    pub fn new(
        ingredient_memberships: MapOfSets<bible::IngredientID, RecipeID>,
    ) -> Self {
        let recipes = invert(&ingredient_memberships);
        Self {
            recipe_ingredients: recipes,
            ingredients_recipes: ingredient_memberships,
        }
    }

    pub fn new2(
    ) -> anyhow::Result<Self> {
        let ingredients = bible::names::ingredient_names()?;
        let identified_recipes = json::identified_recipes()?;
        let nyt_searcher = Matcher::from_recipes(&identified_recipes);
        let ingredients_recipes =
            nyt_searcher.match_ingredients_to_recipes(&ingredients);
        let recipes = invert(&ingredients_recipes);
        Ok(Self {
            recipe_ingredients: recipes,
            ingredients_recipes: ingredients_recipes,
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

    // TODO is this exposing too much information
    pub fn ingredients(
        &self,
    ) -> Keys<'_, bible::IngredientID, HashSet<RecipeID>> {
        self.ingredients_recipes.keys()
    }

    pub fn identified_recipes() -> anyhow::Result<HashMap<RecipeID, Recipe>> {
        json::identified_recipes()
    }
}

// Return some type NYTDatabase with all the needed data
pub fn get_ingredients_recipes_map(
) -> anyhow::Result<MapOfSets<bible::IngredientID, RecipeID>> {
    let ingredients = bible::names::ingredient_names()?;
    let identified_recipes = json::identified_recipes()?;
    let nyt_searcher = Matcher::from_recipes(&identified_recipes);
    let ingredients_recipes =
        nyt_searcher.match_ingredients_to_recipes(&ingredients);
    return Ok(ingredients_recipes);
}

fn write_ingredient_to_recipe_debug_files<T>(
    phrases: &Matcher,
    ingredient_aliases: &Vec<IngredientNames>,
) -> anyhow::Result<()>
where
    T: Eq + Hash + Clone,
{
    let mut not_in_any_recipe: Vec<String> = Vec::new();
    let mut ingredient_to_recipe = HashMap::new();
    for s in ingredient_aliases {
        for alias in &s.aliases {
            let matches: HashSet<RecipeID> = phrases.search(&alias);
            //TODO update to only put one per ingredient
            if matches.is_empty() {
                // This alias matches no recipe lines
                not_in_any_recipe.push(alias.clone());
            }
            ingredient_to_recipe.insert(s.id, matches);
        }
    }
    debug_write_sorted(&not_in_any_recipe, DEBUG_ALIASES_PATH)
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