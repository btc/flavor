use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::exit;

use anyhow::anyhow;
use backoff::{Error, ExponentialBackoff, retry};

use flavor_common::from_repo_root;
use nyt::{images, RecipeID};
use nyt::index::Index;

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
    let downloaded = images::downloaded()?;
    let images_dir = images::path();
    fs::create_dir_all(&images_dir)?;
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
        let path = images_dir.join(images::file_name(id, ext));
        fs::write(path, bytes)?;
    }
    Ok(())
}