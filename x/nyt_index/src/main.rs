use std::fs;
use std::process::exit;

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
    let paths = fs::read_dir("../../nyt/data");
    Ok(())
}