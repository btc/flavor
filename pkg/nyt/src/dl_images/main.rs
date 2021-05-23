use std::collections::HashMap;
use std::fs;
use std::process::exit;

use backoff::{retry, Error, ExponentialBackoff};

use nyt::index::Index;
use nyt::{images, RecipeID};
use reqwest::blocking::Response;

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
        let response = get_with_retries(image)?;
        images::write(id, &response.bytes()?)?;
    }
    Ok(())
}

fn get_with_retries<S: AsRef<str>>(
    url: S,
) -> anyhow::Result<Response> {
    let get = || {
        reqwest::blocking::get(url.as_ref()).map_err(Error::Transient)
    };
    let backoff = ExponentialBackoff::default();
    let response = retry(backoff, get)?;
    Ok(response)
}