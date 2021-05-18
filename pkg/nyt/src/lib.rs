pub mod index;
pub mod json;
extern crate derive_more;
use derive_more::{
    From,
};
use serde::Serialize;

#[derive(Serialize, Default, Copy, Clone, Eq, Hash, PartialOrd, PartialEq, From)]
#[from(forward)]
pub struct RecipeID(pub i64);