#![allow(dead_code)]
#![allow(warnings, unused)]

use std::process::exit;

fn main() {
    match etl::run() {
        Err(e) => {
            eprintln!("Error: {:#?}", e);
            exit(1);
        }
        _ => {}
    }
}
