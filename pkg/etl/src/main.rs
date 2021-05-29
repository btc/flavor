use std::process::exit;

fn main() {
    if let Err(e)  = etl::run() {
        eprintln!("Error: {:#?}", e);
        exit(1);
    }
}