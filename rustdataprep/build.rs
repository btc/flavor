
extern crate prost_build;

fn main() {
    prost_build::compile_protos(&["../protos/ingredient.proto"], &["../protos/"]).unwrap();
}