use std::collections::{HashMap, HashSet};
use std::hash::Hash;
use std::iter::FromIterator;

use anyhow::Result;

use crate::json::Recipe;

#[derive(Default)]
pub struct Index<G, R> {
    ingredients: Vec<G>,
    recipe_ingredients: HashMap<R, HashSet<G>>,
    ingredients_recipes: HashMap<G, HashSet<R>>,
}

impl<G, R> Index<G, R> where
    G: Default + Hash + Eq + Copy,
    R: From<i32> + Default + Hash + Eq + Copy {

    // computes unique identifiers
    pub fn identify_recipes(rs: &[Recipe]) -> Result<HashMap<R, &Recipe>> {
        let ids = (0..).into_iter()
            .map(|n| R::from(n));
        let identified = ids
            .zip(rs.iter());
        let map = HashMap::<R, &Recipe>::from_iter(identified);
        Ok(map)
    }

    pub fn map_urls_to_ids<'a>(identified: &HashMap<R, &'a Recipe>) -> Result<HashMap<&'a str, R>> {
        let iter = identified
            .iter()
            .map(|(&id, r)| (r.url.as_str(), id));
        let map = HashMap::from_iter(iter);
        Ok(map)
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
        self.ingredients_recipes.get(&ingredient)
            .map_or_else(Default::default,
                         |s| s.clone().into_iter().collect())
    }

    pub fn num_recipes(&self) -> usize {
        self.recipe_ingredients.len()
    }

    pub fn all_ingredients(&self) -> &[G] {
        &self.ingredients
    }
}