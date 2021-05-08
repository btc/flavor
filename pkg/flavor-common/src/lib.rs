use std::path::{Path, PathBuf};

pub fn repo_root() -> PathBuf {
    let crate_root = env!("CARGO_MANIFEST_DIR");
    Path::new(crate_root).join("../..").to_owned()
}

pub fn from_repo_root<P: AsRef<Path>>(s: P) -> PathBuf {
    repo_root().join(s).to_owned()
}


#[cfg(test)]
mod tests {
    use crate::{repo_root, from_repo_root};
    use std::fs;

    #[test]
    fn test_repo_root_contains_workspaced_cargo_file() {
        let p = repo_root();
        let cargo_file = p.join("Cargo.toml");
        let expected_first_line = "[workspace]";
        let s = fs::read_to_string(cargo_file).unwrap();
        let got = s.lines()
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
        let got = s.lines()
            .into_iter()
            .take(1)
            .collect::<Vec<_>>()
            .first()
            .unwrap()
            .to_owned();
        assert_eq!(expected_first_line, got);
    }
}