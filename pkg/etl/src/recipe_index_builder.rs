use std::collections::HashMap;
use nyt::index::Index;
use crate::pb::{recipe_index, RecipeIndex};
use tfidf::idf::{
    InverseFrequencySmoothIdf};
use tfidf::tf::DoubleHalfNormalizationTf;
use tfidf::{Tf, Idf, ProcessedDocument};
use std::borrow::Borrow;

/*

the indexing process results in a

for all ingredients,

    for ingredient g,
        what are all of the documents in which it appears?

 */
#[derive(Default)]
pub(crate) struct RecipeIndexBuilder {
    use_idf: bool,
    index: Index,
}

impl RecipeIndexBuilder {
    fn build_with_open_src(&self, proto: &mut RecipeIndex) {
        for g in self.index.all_ingredients() {
            // compute idf
            let mut docs = Vec::new();

            docs.push(vec![("this", 1), ("is", 1), ("a", 2), ("sample", 1)]);
            let idf = InverseFrequencySmoothIdf::idf("this", docs.iter()).as_f32();

            for r in self.index.recipes_containing_ingredient(g) {
                let tf = self.tf(g, r);
                let tfidf = tf * idf;
            }

        }
    }

    // "term frequency adjusted for document length"
    fn tf(&self, term: i64, doc: i64) -> f32 {
        1f32 / self.index.num_ingredients_in_recipe(doc) as f32
    }

    pub fn build(&self, proto: &mut RecipeIndex) {
        let mut ingredients = HashMap::default();

        // iterate over all ingredients
        for ingredient in self.index.all_ingredients() {
            /*
            for each ingredient, iterate over it's associated recipes, computing a score for each
             */

            let mut doc_scores = Vec::default();

            for recipe in self.index.recipes_containing_ingredient(ingredient) {
                let doc_score = recipe_index::postings::DocumentScore {
                    document: recipe,
                    score: self.tfidf(ingredient, recipe),
                };
                doc_scores.push(doc_score);
            }
            let mut ingredient_index = recipe_index::Postings::default();
            ingredient_index.scores = doc_scores;
            ingredients.entry(ingredient).or_insert(ingredient_index);
        }

        proto.ingredients = ingredients;
    }

    // TF*IDF computed according to https://en.wikipedia.org/wiki/Tf–idf#Definition
    //
    // consider using crate https://docs.rs/rust-tfidf/1.1.0/tfidf/
    fn tfidf(&self, g: i64, r: i64) -> f32 {

        // "term frequency adjusted for document length"
        let term_freq = 1f32 / self.index.num_ingredients_in_recipe(r) as f32;

        if self.use_idf {

            // num_recipes is equivalent to N (the total number of documents in the corpus)
            let num_recipes = self.index.num_recipes() as f32;

            // this is the number of documents in which the term appears
            //
            // TODO consider normalizing by adding 1:
            // "If the term is not in the corpus, this will lead to a division-by-zero.
            // It is therefore common to adjust the denominator"
            let num_recipes_containing = self.index.num_recipes_containing(g) as f32;

            return (1.0 + term_freq.log10()) * (num_recipes / num_recipes_containing).log10();
        }
        return term_freq;
    }
}