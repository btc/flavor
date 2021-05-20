use std::collections::HashMap;

use nyt::index::Index;

use crate::pb::{recipe_index, RecipeIndex};
use std::hash::Hash;

pub(crate) struct RecipeIndexBuilder<G, R> {
    use_idf: bool,
    index: Index<G, R>,
}

impl<G, R> RecipeIndexBuilder<G, R>
where
    G: Hash + Eq + Copy + Into<i64>,
    R: From<i32> + Hash + Eq + Copy + Into<i64>,
{
    pub fn new(index: Index<G, R>) -> Self {
        Self {
            index,
            use_idf: true,
        }
    }

    pub fn build(&self) -> RecipeIndex {
        let proto = RecipeIndex::default();
        let mut ingredients = HashMap::<i64, _>::default();

        // iterate over all ingredients
        for &ingredient in self.index.all_ingredients() {
            /*
            for each ingredient, iterate over it's associated recipes, computing a score for each
             */

            let mut doc_scores = Vec::default();

            for recipe in
                self.index.recipes_containing_ingredient(ingredient)
            {
                let doc_score =
                    recipe_index::postings::DocumentScore {
                        document: recipe,
                        score: self.tfidf(ingredient, recipe),
                    };
                doc_scores.push(doc_score);
            }
            let mut ingredient_index =
                recipe_index::Postings::default();
            ingredient_index.scores = doc_scores;
            ingredients.entry(ingredient).or_insert(ingredient_index);
        }

        proto.ingredients = ingredients;

        proto
    }

    // TF*IDF computed according to https://en.wikipedia.org/wiki/Tf–idf#Definition
    //
    // consider using crate https://docs.rs/rust-tfidf/1.1.0/tfidf/
    fn tfidf(&self, g: G, r: R) -> f32 {
        // "term frequency adjusted for document length"
        let term_freq =
            1f32 / self.index.num_ingredients_in_recipe(r) as f32;

        if self.use_idf {
            // num_recipes is equivalent to N (the total number of documents in the corpus)
            let num_recipes = self.index.num_recipes() as f32;

            // this is the number of documents in which the term appears
            //
            // TODO consider normalizing by adding 1:
            // "If the term is not in the corpus, this will lead to a division-by-zero.
            // It is therefore common to adjust the denominator"
            let num_recipes_containing =
                self.index.num_recipes_containing(g) as f32;

            return (1.0 + term_freq.log10())
                * (num_recipes / num_recipes_containing).log10();
        }
        return term_freq;
    }
}