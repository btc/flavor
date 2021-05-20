use std::collections::{HashMap, HashSet};
use std::hash::Hash;

use crate::json::Recipe;

pub struct Searcher<T> {
    // (ingredient phrase, recipe ID)
    tuples: Vec<(String, T)>,
}

impl<V> Searcher<V>
where
    V: Eq + Hash + Clone,
{
    pub fn from_recipes(recipes: &HashMap<V, &Recipe>) -> Self
    where
        V: Hash + Eq + Clone,
    {
        let mut searcher = Searcher::new();
        for (id, recipe) in recipes {
            for ing in &recipe.schema.ingredient_phrases {
                searcher.insert(ing.to_owned(), id.clone())
            }
        }
        return searcher;
    }

    pub fn new() -> Self {
        Searcher { tuples: Vec::new() }
    }

    pub fn insert(&mut self, k: String, v: V) {
        self.tuples.push((k.to_string().to_lowercase(), v))
    }

    pub fn search(&self, query: &str) -> HashSet<V> {
        let mut result = HashSet::new();
        for x in &self.tuples {
            if x.0.contains(&query.to_lowercase()) {
                result.insert(x.1.clone());
            }
        }
        return result;
    }
}

pub fn insert_many(
    searcher: &mut Searcher<String>,
    recipes: Vec<Vec<String>>,
) {
    for (i, lines) in recipes.iter().enumerate() {
        for phrase in lines {
            searcher.insert(phrase.to_lowercase(), i.to_string());
        }
    }
}
