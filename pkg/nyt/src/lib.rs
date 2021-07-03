pub use database::Database;
use serde::{Deserialize, Serialize};
use std::fmt;
use std::fmt::Display;
use std::num::ParseIntError;
use std::str::FromStr;

pub mod cache;
mod color;
mod database;
pub mod images;
pub mod json;
mod matcher;

#[derive(
    Serialize,
    Deserialize,
    Clone,
    Ord,
    PartialOrd,
    Copy,
    Debug,
    Eq,
    PartialEq,
    Hash,
)]
pub struct RecipeID(i32);

impl From<RecipeID> for i32 {
    fn from(r: RecipeID) -> Self {
        r.0
    }
}

impl Display for RecipeID {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl FromStr for RecipeID {
    type Err = ParseIntError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(RecipeID(s.parse::<i32>()?))
    }
}