extern crate prost_build;

fn main() {
    let f = flavor_common::from_repo_root("protos/ingredient.proto");
    let protos = flavor_common::from_repo_root("protos/");
    prost_build::compile_protos(&[f], &[protos]).unwrap();
}
