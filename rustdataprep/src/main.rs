use walkdir::{DirEntry, WalkDir};
use std::path::{Path, PathBuf};

fn main() {
    let htmls = filepaths(&book_path());
}

fn filepaths(book_path: &str) -> Result<Vec<PathBuf>, walkdir::Error> {
    let mut v = Vec::new();
    for entry in WalkDir::new(book_path)
        .into_iter() {
        match entry {
            Ok(e) => {
                if is_xhtml(&e) {
                    v.push(e.path().to_owned());
                }
            },
            Err(e) => return Err(e),
        }
    }
    return Ok(v);
}

fn is_xhtml(entry: &DirEntry) -> bool {
    entry.file_name()
        .to_str()
        .map(|s| s.ends_with("xhtml"))
        .unwrap_or(false)
}

fn book_path() -> String {
    return String::from("../book");
}

    #[cfg(test)]
    mod tests {
    use super::*;

    #[test]
    fn test2() {
    }

    #[test]
    fn test_readfilepaths() {
        let htmls = filepaths(&book_path());
        let expected_num_files = 100;
        match htmls {
            Ok(htmls) => assert_eq!(expected_num_files, htmls.len()),
            Err(e) => println!("{}", e),
        }
    }
}