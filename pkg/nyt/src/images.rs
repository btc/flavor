use std::collections::HashSet;
use std::ffi::OsStr;
use std::fs;
use std::fs::DirEntry;
use std::path::{Path, PathBuf};

use anyhow::anyhow;

use flavor_common::from_repo_root;

use crate::RecipeID;

pub fn path() -> PathBuf {
    from_repo_root("data/nyt/images")
}

pub fn ids_of_downloaded_images() -> anyhow::Result<HashSet<RecipeID>> {
    let dir = path();
    let paths: Vec<PathBuf> = fs::read_dir(dir)?
        .collect::<Result<Vec<_>, _>>()?
        .iter()
        .map(DirEntry::path)
        .filter(is_not_ds_store)
        .collect();
    let stems = paths
        .iter()
        .map(PathBuf::as_path)
        .map(recipe_id)
        .collect::<Result<HashSet<_>, _>>()?;
    Ok(stems)
}

pub fn recipe_id<P: AsRef<Path>>(path: P) -> anyhow::Result<RecipeID> {
    let result =
        Path::file_stem(path.as_ref()).ok_or(anyhow!("failed to stem"))?;
    let s = result
        .to_str()
        .ok_or(anyhow!("failed to convert to string"))?;
    let num = s.parse::<RecipeID>()?;
    Ok(num)
}

pub fn file_stem(id: RecipeID) -> String {
    format!("{:0>6}", id)
}

pub fn file_name<S: AsRef<str>>(id: RecipeID, ext: S) -> String {
    format!("{}.{}", file_stem(id), ext.as_ref())
}

fn is_not_ds_store(p: &PathBuf) -> bool {
    p.file_name().unwrap_or_default() != ".DS_Store"
}

pub fn write<C>(id: RecipeID, bytes: C) -> anyhow::Result<()>
where
    C: AsRef<[u8]>,
{
    let ext = image::guess_format(bytes.as_ref())?
        .extensions_str()
        .first()
        .ok_or(anyhow!("couldn't identify an extension"))?;
    let path = path().join(file_name(id, ext));
    fs::write(path, &bytes)?;
    Ok(())
}