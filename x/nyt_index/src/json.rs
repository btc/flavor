use serde::Deserialize;

#[derive(Deserialize)]
pub struct Recipe {
    pub url: String,

    #[serde(rename(deserialize = "data"))]
    pub schema: RecipeSchemaMarkup,
}

/*
see https://schema.org/Recipe
also https://developers.google.com/search/docs/data-types/recipe#structured-data-type-definitions
 */
#[derive(Deserialize)]
pub struct RecipeSchemaMarkup {

    pub image: String,

    #[serde(rename(deserialize = "recipeIngredient"))]
    pub ingredient_phrases: Vec<String>,

    #[serde(rename(deserialize = "aggregateRating"))]
    pub rating: Option<Rating>,

    /*
    TODO(btc): additionally, can parse these fields:

     for cuisine categories:
        "recipeCuisine": "american",

     for misc tags:
        "recipeCategory": "dinner, lunch, quick, weeknight, beans, soups and stews, vegetables, main course",

     for ingredient matching:
        "keywords": "cherry tomatoes, chicken stock, lemon, parsley, vegetable broth, white beans, fall, winter, vegetarian",
    */
}

#[derive(Deserialize)]
pub struct Rating {
    #[serde(rename(deserialize = "ratingValue"))]
    pub value: i32,
    #[serde(rename(deserialize = "ratingCount"))]
    pub count: i32,
}

pub trait DeserializeRecipes {
    fn deserialize_recipes(&self) -> serde_json::Result<Vec<Recipe>>;
}

impl<T: AsRef<str>> DeserializeRecipes for Vec<T> {
    fn deserialize_recipes(&self) -> serde_json::Result<Vec<Recipe>> {
        self.iter()
            .map(|s| serde_json::from_str(s.as_ref()))
            .collect()
    }
}