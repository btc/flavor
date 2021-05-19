pub mod index;
pub mod json;
pub mod searcher;

extern crate derive_more;
use derive_more::From;
use derive_more::Into;
use serde::Serialize;

#[derive(
    Serialize,
    Default,
    Copy,
    Clone,
    Eq,
    Hash,
    PartialOrd,
    PartialEq,
    From,
    Into,
)]
#[from(forward)]
pub struct RecipeID(pub i64);