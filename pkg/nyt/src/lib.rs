use std::collections::HashMap;
use std::hash::Hash;
use std::path::PathBuf;
use std::{fs, io};

use itertools::Itertools;

use flavor_common::from_repo_root;

use crate::json::Recipe;
use crate::searcher::RecipeIngredientsIndex;

pub mod index;
pub mod json;
pub mod searcher;
pub mod images;

// TODO(btc): figure out issue with i64 newtype
//
// see repo GitHub issue #40 https://github.com/btc/flavordb/issues/40
//
// extern crate derive_more;
// use derive_more::From;
// use derive_more::Into;
// use serde::Serialize;
//
// #[derive(
//     Serialize,
//     Default,
//     Copy,
//     Clone,
//     Eq,
//     Hash,
//     PartialOrd,
//     PartialEq,
//     From,
//     Into,
// )]
// #[from(forward)]
// pub struct RecipeID(pub i64);
pub type RecipeID = i32;