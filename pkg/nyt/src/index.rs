use crate::json::Recipe;

#[derive(Default)]
pub struct Index {
}

impl Index {

    // add_recipes ingests the recipes in order to compute unique identifiers
    pub fn add_recipes(rs: &[Recipe]) {
        let count = rs.len();
        let ids: Vec<usize> = (0..count).into_iter().collect();
    }

    pub fn num_recipes_containing(&self, ingredient: i64) -> usize {
        self.recipes_containing_ingredient(ingredient).len()
    }

    pub fn ingredient_count(&self) -> usize {
        self.all_ingredients().len()
    }

    // TODO implement as O(1) lookup
    pub fn num_ingredients_in_recipe(&self, r: i64) -> usize {
        unimplemented!()
    }

    // TODO implement as O(1) lookup
    pub fn recipes_containing_ingredient(&self, ingredient: i64) -> Vec<i64> {
        unimplemented!()
    }

    // TODO implement as O(1) lookup
    pub fn num_recipes(&self) -> usize {
        unimplemented!()
    }

    // TODO implement as O(1) lookup
    pub fn all_ingredients(&self) -> Vec<i64> {
        unimplemented!()
    }
}