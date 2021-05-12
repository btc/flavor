
use crate::pb::{RecipeIndex, recipe_index};
use std::collections::HashMap;

#[derive(Default)]
pub(crate) struct RecipeIndexBuilder {
}

impl RecipeIndexBuilder {
    pub fn build(&self, proto: &mut RecipeIndex) {
        let mut scores = Vec::default();
        let doc_score = recipe_index::postings::DocumentScore{
            document: 0,
            score: 0.0,
        };
        scores.push(doc_score);

        let mut postings = recipe_index::Postings::default();
        postings.scores = scores;

        let mut ingredients = HashMap::default();
        let ingredient = 0;
        ingredients.entry(ingredient).or_insert(postings);

        proto.ingredients = ingredients;
    }

}