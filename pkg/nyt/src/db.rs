use anyhow::Result;
use itertools::Itertools;
use std::collections::{HashMap, HashSet};
use std::hash::Hash;

use crate::cache::maybe_get_or_insert_with;
use crate::json::Recipe;
use crate::matcher::Matcher;
use crate::{json, RecipeID};
use bible::{IngredientID, IngredientNames};
use rayon::prelude::*;
use std::cmp::{max, min};

pub type MapOfSets<A, B> = HashMap<A, HashSet<B>>;

pub struct DB {
    pub recipe_ingredients: MapOfSets<RecipeID, bible::IngredientID>,
    pub ingredients_recipes: MapOfSets<bible::IngredientID, RecipeID>,
    names: HashMap<bible::IngredientID, IngredientNames>,
}

impl DB {
    pub fn load() -> Result<Self> {
        let names = bible::names::ingredient_names()?;
        // TODO(btc): provide intuitive way to invalidate the cache
        let ingredients_recipes = maybe_get_or_insert_with(
            "match",
            Self::match_ingredients_to_recipes,
        )?;
        let recipe_ingredients = invert(&ingredients_recipes);
        Ok(Self {
            names: names.into_iter().map(|n| (n.id, n)).collect(),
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

    pub fn ingredients(&self) -> impl Iterator<Item = &bible::IngredientID> {
        self.ingredients_recipes.keys()
    }

    pub fn identified_recipes() -> Result<HashMap<RecipeID, Recipe>> {
        json::identified_recipes()
    }

    pub fn ingredient_name<'a>(&'a self, id: bible::IngredientID) -> &'a str {
        self.names
            .get(&id)
            .unwrap()
            .aliases
            .iter()
            .take(1)
            .collect_vec()
            .first()
            .unwrap()
    }

    pub fn ingredients_not_in_a_recipe(&self) -> Vec<&str> {
        self.ingredients_recipes
            .iter()
            .filter(|(_, recipes)| recipes.is_empty())
            .map(|(&ingredient, _)| ingredient)
            .map(|id| self.ingredient_name(id))
            .collect()
    }

    fn match_ingredients_to_recipes(
    ) -> Result<MapOfSets<bible::IngredientID, RecipeID>> {
        let matcher = Matcher::from_recipes(&json::identified_recipes()?);
        let names = bible::names::ingredient_names()?;
        return Ok(names
            .par_iter()
            .map(|name| {
                let mut set = HashSet::new();
                for alias in &name.aliases {
                    let matches = matcher.search(&alias);
                    set.extend(matches);
                }
                (name.id, set)
            })
            .collect());
    }

    pub fn pairings_sorted_by_frequency(&self) -> Vec<(&str, &str, usize)> {
        self.pairing_frequencies()
            .into_iter()
            .sorted_by_key(|(_, value)| *value)
            .rev()
            .map(|((a, b), v)| {
                (self.ingredient_name(a), self.ingredient_name(b), v)
            })
            .collect()
    }

    pub fn pairing_frequencies(
        &self,
    ) -> HashMap<(bible::IngredientID, bible::IngredientID), usize> {
        let mut out = HashMap::new();
        for set in self.recipe_ingredients.values() {
            for &i in set {
                for &j in set {
                    if i < j {
                        // otherwise either identical or in "descending" order
                        let pair = (min(i, j), max(i, j));
                        *out.entry(pair).or_default() += 1;
                    }
                }
            }
        }
        out.into_iter().collect()
    }

    pub fn pairings(&self) -> Vec<(bible::IngredientID, bible::IngredientID)> {
        self.pairing_frequencies().keys().cloned().collect()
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

mod tests {
    use crate::DB;

    #[test]
    fn test_pairings() -> anyhow::Result<()> {
        let db = DB::load()?;
        let pairings = db.pairings();
        assert_eq!(18696, pairings.len());
        Ok(())
    }
}