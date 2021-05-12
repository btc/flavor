use crate::pb::{RecipeIndex, recipe_index};
use std::collections::HashMap;

/*

the indexing process results in a

for all ingredients,

    for ingredient g,
        what are all of the documents in which it appears?

 */
#[derive(Default)]
pub(crate) struct RecipeIndexBuilder {
    use_idf: bool,
}

impl RecipeIndexBuilder {

    pub fn build(&self, proto: &mut RecipeIndex) {

        let mut ingredients = HashMap::default();

        // iterate over all ingredients
        for ingredient in self.all_ingredients() {

            /*
            for each ingredient, iterate over it's associated recipes, computing a score for each
             */

            let mut doc_scores = Vec::default();

            for recipe in self.recipes_containing_ingredient(ingredient) {
                let doc_score = recipe_index::postings::DocumentScore{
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
    fn tfidf(&self, g: i64, r: i64) -> f32 {
        // TODO: later add log factor which accounts for relative frequency of ingredient in overall dataset

        // "term frequency adjusted for document length"
        let term_freq = 1f32 / self.num_ingredients_in_recipe(r) as f32;

        if self.use_idf {
            let num_recipes = self.recipe_count() as f32;
            let num_recipes_containing = self.recipe_frequency(g) as f32;
            return (1.0 + term_freq.log10()) * (num_recipes / num_recipes_containing).log10();
        }
        return term_freq;
    }

    // TODO implement as O(1) lookup
    fn num_ingredients_in_recipe(&self, r: i64) -> usize {
        1 // TODO
    }

    // TODO implement as O(1) lookup
    fn recipes_containing_ingredient(&self, ingredient: i64) -> Vec<i64> {
        Vec::default()
    }

    fn recipe_frequency(&self, ingredient: i64) -> usize {
        self.recipes_containing_ingredient(ingredient).len()
    }

    // TODO implement as O(1) lookup
    fn recipe_count(&self) -> usize {
        unimplemented!()
    }

    // TODO implement as O(1) lookup
    fn all_ingredients(&self) -> Vec<i64> {
        Vec::default()
    }

    // TODO implement as O(1) lookup
    fn ingredient_count(&self) -> usize {
        824
    }
}