use crate::pb::{RecipeIndex, recipe_index};
use std::collections::HashMap;

/*

the indexing process results in a

tfidf score is 1 / num_in_recipe
num_ingredients_in_recipe(RID) usize

TODO: later add log factor which acccounts for relative frequency of ingredient in overall dataset

 */
#[derive(Default)]
pub(crate) struct RecipeIndexBuilder {
}

impl RecipeIndexBuilder {

    pub fn build(&self, proto: &mut RecipeIndex) {
        let ingredient = 0;
        let recipe = 0;
        let mut scores = Vec::default();
        let doc_score = recipe_index::postings::DocumentScore{
            document: 0,
            score: self.tfidf(ingredient, recipe),
        };
        scores.push(doc_score);

        let mut postings = recipe_index::Postings::default();
        postings.scores = scores;

        let mut ingredients = HashMap::default();
        ingredients.entry(ingredient).or_insert(postings);

        proto.ingredients = ingredients;
    }

    fn tfidf(&self, g: i64, r: i64) -> f32 {
        let n: f32 = self.num_ingredients_in_recipe(r) as f32;
        return 1f32 / n;
    }

    fn num_ingredients_in_recipe(&self, r: i64) -> usize {
        1 // TODO
    }

}