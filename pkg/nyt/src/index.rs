use std::collections::{HashMap, HashSet};
use std::hash::Hash;

use bible::IngredientNames;

use crate::json::Recipe;
use crate::searcher::Searcher;

#[derive(Default)]
pub struct Index<G, R> {
    ingredients: Vec<G>,
    recipe_ingredients: HashMap<R, HashSet<G>>,
    ingredients_recipes: HashMap<G, HashSet<R>>,
}

impl<G, R> Index<G, R>
where
    G: Default + Hash + Eq + Copy,
    R: From<i32> + Default + Hash + Eq + Copy,
{
    // computes unique identifiers
    pub fn identify_recipes<'a, I>(recipes: I) -> HashMap<R, &'a Recipe>
    where
        I: IntoIterator<Item = &'a Recipe>,
    {
        (0..).map(R::from).zip(recipes).collect()
    }

    pub fn map_urls_to_ids<'a>(identified: &'a HashMap<R, &Recipe>) -> HashMap<&'a str, R> {
        identified
            .iter()
            .map(|(&id, r)| (r.url.as_str(), id))
            .collect()
    }

    pub fn num_recipes_containing(&self, ingredient: G) -> usize {
        self.recipes_containing_ingredient(ingredient).len()
    }

    pub fn ingredient_count(&self) -> usize {
        self.all_ingredients().len()
    }

    pub fn num_ingredients_in_recipe(&self, r: R) -> usize {
        self.recipe_ingredients.get(&r).map_or(0, HashSet::len)
    }

    pub fn recipes_containing_ingredient(&self, ingredient: G) -> Vec<R> {
        self.ingredients_recipes
            .get(&ingredient)
            .map_or_else(Default::default, |s| s.clone().into_iter().collect())
    }

    pub fn num_recipes(&self) -> usize {
        self.recipe_ingredients.len()
    }

    pub fn all_ingredients(&self) -> &[G] {
        &self.ingredients
    }
}

pub fn match_ingredients_to_recipes<T>(
    phrases: &Searcher<T>,
    ingredient_aliases: &Vec<IngredientNames>,
) -> HashMap<bible::IngredientID, HashSet<T>>
    where
        T: Eq + Hash + Clone,
{
    let mut ingredient_to_recipe = HashMap::new();
    for s in ingredient_aliases {
        for alias in &s.aliases {
            let matches = phrases.search(&alias);
            ingredient_to_recipe.insert(s.id, matches);
        }
    }
    return ingredient_to_recipe;
}