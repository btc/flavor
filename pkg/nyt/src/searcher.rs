use std::collections::{HashMap, HashSet};
use std::hash::Hash;

use crate::json::Recipe;

pub struct Searcher<T> {
    // (ingredient phrase, recipe ID)
    tuples: Vec<(String, (T, usize))>,
}

impl<ID> Searcher<ID>
    where
        ID: Eq + Hash + Clone,
{
    pub fn from_recipes(recipes: &HashMap<ID, &Recipe>) -> Self
        where
            ID: Hash + Eq + Clone,
    {
        let mut searcher = Searcher::new();
        for (id, recipe) in recipes {
            for (i, ing) in &mut recipe.schema.ingredient_phrases.iter().enumerate() {
                searcher.insert(ing.to_owned(), (id.clone(), i))
            }
        }
        return searcher;
    }

    pub fn new() -> Self {
        Searcher { tuples: Vec::new() }
    }

    pub fn insert(&mut self, k: String, v: (ID, usize)) {
        self.tuples.push((k.to_string().to_lowercase(), v))
    }

    pub fn search_debug(&self, query: &str) -> HashSet<(ID, usize)> {
        let mut result = HashSet::new();
        for x in &self.tuples {
            if x.0.contains(&query.to_lowercase()) {
                result.insert(x.1.clone());
            }
        }
        return result;
    }

    pub fn search(&self, query: &str) -> HashSet<ID> {
        return self
            .search_debug(query)
            .iter()
            .map(|(id, _)| id.clone())
            .collect();
    }
}

pub fn insert_many(
    searcher: &mut Searcher<String>,
    recipes: Vec<Vec<String>>,
) {
    for (i, lines) in recipes.iter().enumerate() {
        for phrase in lines {
            searcher.insert(phrase.to_lowercase(), (i.to_string(), i));
        }
    }
}
