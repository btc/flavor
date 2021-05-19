use std::collections::HashSet;
use std::hash::Hash;

pub struct Searcher<T> {
    // (ingredient phrase, recipe ID)
    tuples: Vec<(String, T)>,
}

impl<V> Searcher<V>
where
    V: Eq + Hash + Clone,
{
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
