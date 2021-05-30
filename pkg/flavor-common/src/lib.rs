use std::cmp::min;
use std::path::{Path, PathBuf};
use std::{fs, io};

use anyhow::anyhow;
use anyhow::Result;
use itertools::Itertools;
use pathdiff::diff_paths;
use std::fmt::Display;

pub mod graph;

pub fn repo_root() -> PathBuf {
    let crate_root = env!("CARGO_MANIFEST_DIR");
    Path::new(crate_root).join("../..").to_owned()
}

pub fn from_repo_root<P: AsRef<Path>>(s: P) -> PathBuf {
    repo_root().join(s).to_owned()
}

pub fn relative_to_repo_root<T: AsRef<Path>>(t: T) -> Option<PathBuf> {
    diff_paths(t, repo_root())
}

pub fn read_paths_to_strings<P: AsRef<Path>>(
    paths: &[P],
) -> std::result::Result<Vec<String>, io::Error> {
    return paths.into_iter().map(fs::read_to_string).collect();
}

pub trait ReadPathsToStrings {
    fn read_to_strings(&self) -> Result<Vec<String>, io::Error>;
}

impl<T: AsRef<Path>> ReadPathsToStrings for Vec<T> {
    fn read_to_strings(&self) -> Result<Vec<String>, io::Error> {
        read_paths_to_strings(self)
    }
}

pub trait TakeUpTo<'a, T> {
    fn take_up_to(&'a self, n: usize) -> &'a [T];
}

impl<'a, T> TakeUpTo<'a, T> for Vec<T> {
    fn take_up_to(&'a self, n: usize) -> &'a [T] {
        &self[..min(n, self.len())]
    }
}
// transforms...
// "<p>cheese and <strong>eggs</strong></p>"
// to
// "cheese and eggs"
pub fn strip_tags(s: &str) -> String {
    let mut within_tag = false;
    let mut out = String::new();
    for ch in s.chars() {
        // enter tag state anytime '<' is encountered
        if ch == '<' {
            within_tag = true;
        }

        // write chars if not in tag state
        if !within_tag {
            out.push(ch);
        }

        // exit if '>' is encountered
        if ch == '>' {
            within_tag = false;
        }
    }
    return out;
}

pub fn swap<T, U>((a, b): (T, U)) -> (U, T) {
    (b, a)
}

pub fn filter_oks<T>(vec: &Vec<Result<T>>) -> Vec<&T> {
    vec.iter().filter_map(|x| x.as_ref().ok()).collect()
}

// zips vec with copies of c
pub fn zipcopy<C: Copy, T>((c, vec): (C, Vec<&T>)) -> Vec<(C, &T)> {
    vec.into_iter().map(|t| (c, t)).collect()
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::Path;

    use anyhow::anyhow;

    use crate::{from_repo_root, relative_to_repo_root, repo_root};

    #[test]
    fn test_relative_to_repo_root() -> anyhow::Result<()> {
        let repo_root = from_repo_root("foo");
        let v = relative_to_repo_root(repo_root).ok_or(anyhow!("hmm..."))?;
        assert_eq!(Path::new("foo"), v);
        Ok(())
    }

    #[test]
    fn test_repo_root_contains_workspaced_cargo_file() {
        let p = repo_root();
        let cargo_file = p.join("Cargo.toml");
        let expected_first_line = "[workspace]";
        let s = fs::read_to_string(cargo_file).unwrap();
        let got = s
            .lines()
            .into_iter()
            .take(1)
            .collect::<Vec<_>>()
            .first()
            .unwrap()
            .to_owned();
        assert_eq!(expected_first_line, got);
    }

    #[test]
    fn test_can_get_file_from_repo_root() {
        let cargo_file = from_repo_root("Cargo.toml");
        let expected_first_line = "[workspace]";
        let s = fs::read_to_string(cargo_file).unwrap();
        let got = s
            .lines()
            .into_iter()
            .take(1)
            .collect::<Vec<_>>()
            .first()
            .unwrap()
            .to_owned();
        assert_eq!(expected_first_line, got);
    }
}

pub fn strs_to_strings(v: Vec<&str>) -> Vec<String> {
    v.into_iter().map(String::from).collect()
}

pub fn debug_write_json<T, P>(data: T, path: P) -> anyhow::Result<()>
where
    T: serde::Serialize,
    P: AsRef<Path>,
{
    let s = serde_json::to_string(&data)?;
    let p = repo_root().join("debug").join(path);
    fs::write(p, s)?;
    Ok(())
}

pub fn debug_write<S, P>(xs: &[S], path: P) -> anyhow::Result<()>
    where
        P: AsRef<Path>,
        S: AsRef<str> + Display,
{
    let path = repo_root().join("debug").join(path);
    let out = xs.iter().join("\n");
    fs::create_dir_all(path.parent().ok_or(anyhow!("Path had no parent"))?)?;
    fs::write(path, out)?;
    Ok(())
}

pub fn debug_write_sorted<S, P>(xs: &[S], path: P) -> anyhow::Result<()>
where
    P: AsRef<Path>,
    S: AsRef<str>,
{
    let path = repo_root().join("debug").join(path);
    let sorted: Vec<String> = xs
        .iter()
        .map(|s| s.as_ref())
        .sorted()
        .map(String::from)
        .collect();
    let out = sorted.join("\n");
    fs::create_dir_all(path.parent().ok_or(anyhow!("Path had no parent"))?)?;
    fs::write(path, out)?;
    Ok(())
}

pub fn debug_write_lines_sorted_legacy<P: AsRef<Path>>(
    path: P,
    xs: &[String],
) -> anyhow::Result<()> {
    let path = from_repo_root(path);
    let sorted: Vec<String> = xs.to_vec().into_iter().sorted().collect();
    let out = sorted.join("\n");
    fs::write(path, out)?;
    Ok(())
}