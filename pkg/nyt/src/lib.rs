pub use db::DB;

mod db;
pub mod images;
pub mod json;
mod matcher;
pub mod cache;
mod color;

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