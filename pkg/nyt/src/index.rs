use std::collections::{HashMap, HashSet};
use std::hash::Hash;

use crate::json::Recipe;
use crate::searcher::RecipeIngredientsIndex;
use bible::IngredientNames;
use std::collections::hash_map::Keys;
use flavor_common::debug_write_sorted;
use crate::{RecipeID, json};

const DEBUG_ALIASES_PATH: &str = "nyt/not-in-any-recipe.txt";

type MapOfSets<A, B> = HashMap<A, HashSet<B>>;

pub struct Index<G, R> {
    pub recipe_ingredients: MapOfSets<R, G>,
    pub ingredients_recipes: MapOfSets<G, R>,
}

impl<G, R> Index<G, R>
    where
        G: Hash + Eq + Copy,
        R: From<i32> + Hash + Eq + Copy,
{
    pub fn map_urls_to_ids<'a>(
        identified: &'a HashMap<R, &Recipe>,
    ) -> HashMap<&'a str, R> {
        identified
            .iter()
            .map(|(&id, r)| (r.url.as_str(), id))
            .collect()
    }

    pub fn invert(input: &MapOfSets<G, R>) -> MapOfSets<R, G> {
        let mut output = MapOfSets::new();
        for (&g, set) in input {
            for &r in set {
                output.entry(r).or_default().insert(g);
            }
        }
        output
    }

    pub fn new(ingredient_memberships: MapOfSets<G, R>) -> Self {
        let recipes = Self::invert(&ingredient_memberships);
        Self {
            recipe_ingredients: recipes,
            ingredients_recipes: ingredient_memberships,
        }
    }

    pub fn num_recipes_containing(&self, ingredient: G) -> usize {
        self.recipes_containing_ingredient(ingredient).len()
    }

    pub fn ingredient_count(&self) -> usize {
        self.ingredients_recipes.len()
    }

    pub fn num_ingredients_in_recipe(&self, r: R) -> usize {
        self.recipe_ingredients.get(&r).map_or(0, HashSet::len)
    }

    pub fn recipes_containing_ingredient(
        &self,
        ingredient: G,
    ) -> Vec<R> {
        self.ingredients_recipes
            .get(&ingredient)
            .map_or_else(Default::default, |s| {
                s.clone().into_iter().collect()
            })
    }

    pub fn num_recipes(&self) -> usize {
        self.recipe_ingredients.len()
    }

    // TODO is this exposing too much information
    pub fn all_ingredients(&self) -> Keys<'_, G, HashSet<R>> {
        self.ingredients_recipes.keys()
    }
}

pub fn identify_recipes<'a, I>(
    recipes: I,
) -> HashMap<RecipeID, &'a Recipe>
    where
        I: IntoIterator<Item=&'a Recipe>,
{
    (0..).map(RecipeID::from).zip(recipes).collect()
}

// Return some type NYTDatabase with all the needed data
pub fn get_ingredients_recipes_map() -> anyhow::Result<MapOfSets<bible::IngredientID, RecipeID>> {
    let ingredients = bible::names::ingredient_names()?;
    let recipes = json::recipes()?;
    let identified_recipes = identify_recipes(&recipes);
    let nyt_searcher = RecipeIngredientsIndex::from_recipes(&identified_recipes);
    let ingredients_recipes = match_ingredients_to_recipes(
        &nyt_searcher,
        &ingredients,
    );
    return Ok(ingredients_recipes);
}

pub fn match_ingredients_to_recipes<T>(
    phrases: &RecipeIngredientsIndex<T>,
    ingredients: &Vec<IngredientNames>,
) -> MapOfSets<bible::IngredientID, T>
    where
        T: Eq + Hash + Clone,
{
    let mut ingredient_to_recipe = HashMap::new();
    for ingredient in ingredients {
        // let mut recipes = HashSet::new();
        for alias in &ingredient.aliases {
            // let recipes: HashSet<T> = phrases.search(&alias);
            // phrases.new_search(alias, &mut recipes);
            let matches: HashSet<T> = phrases.search(&alias);
            ingredient_to_recipe.insert(ingredient.id, matches);
        }
        // ingredient_to_recipe.insert(ingredient.id, recipes);
    }
    return ingredient_to_recipe;
}

fn write_ingredient_to_recipe_debug_files<T>(
    phrases: &RecipeIngredientsIndex<T>,
    ingredient_aliases: &Vec<IngredientNames>,
) -> anyhow::Result<()>
    where
        T: Eq + Hash + Clone,
{
    let mut not_in_any_recipe: Vec<String> = Vec::new();
    let mut ingredient_to_recipe = HashMap::new();
    for s in ingredient_aliases {
        for alias in &s.aliases {
            let matches: HashSet<T> = phrases.search(&alias);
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