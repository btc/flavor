use std::collections::HashMap;

use nyt::Database;

use crate::pb;
use crate::pb::recipe_index;
use std::iter::FromIterator;
use itertools::Itertools;
use bible::IngredientID;

pub(crate) struct RecipeIndexBuilder {
    use_idf: bool,
    db: Database,
}

impl RecipeIndexBuilder {
    pub fn new(db: Database) -> Self {
        Self { db, use_idf: true }
    }

    pub fn build(&self) -> anyhow::Result<pb::RecipeIndex> {
        let recipes = Database::identified_recipes()?;
        Ok(pb::RecipeIndex {
            ingredients: self.build_postings(),
            recipe_url: recipes
                .iter()
                .map(|(&id, recipe)| (id.into(), recipe.url.clone()))
                .collect(),
            recipe_title: recipes
                .iter()
                .map(|(&id, recipe)| (id.into(), recipe.schema.name.clone()))
                .collect(),
            recipe_image: recipes
                .iter()
                .map(|(&id, recipe)| (id.into(), recipe.schema.image.clone()))
                .collect(),
            recipe_ingredients: self.build_recipe_ingredients(),
            recipe_type: self.build_recipe_types(),
        })
    }

    fn build_recipe_types(
        &self,
    ) -> HashMap<i32, i32> {
        let val = recipe_index::RecipeType::Meat;
        let val = recipe_index::RecipeType::Other;
        let val = recipe_index::RecipeType::Alcohol;

        // TODO(btc): if recipe title contains term, filter

        Default::default()
    }

    fn build_recipe_ingredients(
        &self,
    ) -> HashMap<i32, recipe_index::Ingredients> {
        let mut out = HashMap::<i32, recipe_index::Ingredients>::default();
        for (&r, ingredients) in &self.db.recipe_ingredients {
            let mut set = recipe_index::Ingredients {
                gid: Vec::from_iter(ingredients.clone().into_iter().map(|id| id.into())),
            };
            out.insert(r.into(), set);
        }
        out
    }

    fn build_postings(
        &self,
    ) -> HashMap<i64, recipe_index::Postings> {
        let mut ingredients = HashMap::default();

        // iterate over all ingredients
        for &ingredient in self.db.ingredients() {
            /*
            for each ingredient, iterate over it's associated recipes, computing a score for each
             */

            let mut doc_scores = Vec::default();

            for recipe in self.db.recipes_containing_ingredient(ingredient) {
                let doc_score = recipe_index::postings::DocumentScore {
                    document: recipe.into(),
                    score: self.tfidf(ingredient, recipe),
                };
                doc_scores.push(doc_score);
            }
            let mut ingredient_index = recipe_index::Postings::default();
            ingredient_index.scores = doc_scores;
            ingredients.entry(ingredient.into()).or_insert(ingredient_index);
        }

        ingredients
    }

    // TF*IDF computed according to https://en.wikipedia.org/wiki/Tf–idf#Definition
    //
    // consider using crate https://docs.rs/rust-tfidf/1.1.0/tfidf/
    fn tfidf(&self, g: bible::IngredientID, _: nyt::RecipeID) -> f32 {
        // "term frequency adjusted for document length"
        let term_freq = 1f32;

        if self.use_idf {
            // num_recipes is equivalent to N (the total number of documents in the corpus)
            let num_recipes = self.db.num_recipes() as f32;

            // this is the number of documents in which the term appears
            //
            // TODO consider normalizing by adding 1:
            // "If the term is not in the corpus, this will lead to a division-by-zero.
            // It is therefore common to adjust the denominator"
            let num_recipes_containing =
                self.db.num_recipes_containing(g) as f32;

            return (1.0 + term_freq.log10())
                * (num_recipes / num_recipes_containing).log10();
        }
        return term_freq;
    }
}