use anyhow::anyhow;
use flavor_common::from_repo_root;
use itertools::Itertools;
use nyt::index::Index;
use nyt::RecipeID;
use rayon::prelude::*;
use std::collections::{HashMap, HashSet};
use std::ffi::{OsStr, OsString};
use std::fs;
use std::fs::DirEntry;
use std::path::{Path, PathBuf};
use std::process::exit;

use backoff::{retry, Error, ExponentialBackoff};
// TODO: https://stackoverflow.com/questions/51044467/how-can-i-perform-parallel-asynchronous-http-get-requests-with-reqwest

fn main() {
    match run() {
        Err(e) => {
            eprintln!("Error: {:#?}", e);
            exit(1);
        }
        _ => {}
    }
}

fn run() -> anyhow::Result<()> {
    let recipes = nyt::json::recipes()?;
    let images: HashMap<RecipeID, &str> =
        Index::<(), _>::identify_recipes(&recipes)
            .iter()
            .map(|(&id, r)| (id, r.schema.image.as_str()))
            .collect();
    let images_dir = from_repo_root("data/nyt/images");
    fs::create_dir_all(&images_dir)?;
    let downloaded = downloaded(&images_dir)?;
    let (dled, to_download): (_, HashMap<_, _>) =
        images.iter().partition(|(id, _)| downloaded.contains(id));

    println!("{} of {} downloaded", dled.len(), recipes.len());

    let to_download: Vec<(RecipeID, &str)> =
        to_download.into_iter().collect();
    for (id, image) in to_download {
        let get = || {
            reqwest::blocking::get(image).map_err(Error::Transient)
        };
        let backoff = ExponentialBackoff::default();
        let response = retry(backoff, get)?;
        let bytes = response.bytes()?;
        let ext = image::guess_format(&bytes)?
            .extensions_str()
            .first()
            .ok_or(anyhow!("couldn't identify an extension"))?;
        let path = images_dir.join(format!("{:0>6}.{}", id, ext));
        fs::write(path, bytes)?;
    }
    Ok(())
}

fn downloaded<P: AsRef<Path>>(
    dir: P,
) -> anyhow::Result<HashSet<RecipeID>> {
    let paths: Vec<PathBuf> = fs::read_dir(dir)?
        .collect::<Result<Vec<_>, _>>()?
        .into_iter()
        .map(|e| e.path())
        .filter(|p| p.file_name().unwrap_or_default() != ".DS_Store")
        .collect();
    let stems = paths
        .iter()
        .map(PathBuf::as_path)
        .map(Path::file_stem)
        .collect::<Option<Vec<_>>>()
        .ok_or(anyhow!("failed to stem"))?
        .into_iter()
        .map(|s| s.to_str())
        .collect::<Option<Vec<_>>>()
        .ok_or(anyhow!("failed to convert OsString"))?
        .into_iter()
        .map(|s| s.parse::<RecipeID>())
        .collect::<Result<HashSet<_>, _>>()?;
    Ok(stems)
}