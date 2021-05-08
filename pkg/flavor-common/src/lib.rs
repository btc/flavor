use std::path::{Path, PathBuf};

pub fn repo_root() -> PathBuf {
    let crate_root = env!("CARGO_MANIFEST_DIR");
    Path::new(crate_root).join("../..").to_owned()
}

#[cfg(test)]
mod tests {
    use crate::repo_root;
    use std::fs;

    #[test]
    fn test_repo_root_contains_workspaced_cargo_file() {
        let p = repo_root();
        let toml = p.join("Cargo.toml");
        let s = fs::read_to_string(toml).unwrap();
        let got = s.lines()
            .into_iter()
            .take(1)
            .collect::<Vec<_>>()
            .first()
            .unwrap()
            .to_owned();
        let expected = "[workspace]";
        assert_eq!(expected, got);
    }
}