use flavor_common::graph::new_test_graph;

use criterion::{criterion_group, criterion_main, Criterion};

fn find_cliques(c: &mut Criterion) {
    let (g, _) = new_test_graph();
    let f = || {
        g.find_cliques();
        ()
    };
    c.bench_function("find_cliques", |b| b.iter(f));
}

criterion_group!(benches, find_cliques);
criterion_main!(benches);
