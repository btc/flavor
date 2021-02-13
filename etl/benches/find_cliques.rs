use etl::graph::new_test_graph;

use criterion::{black_box, criterion_group, criterion_main, Criterion};

fn fibonacci(n: u64) -> u64 {
    match n {
        0 => 1,
        1 => 1,
        n => fibonacci(n - 1) + fibonacci(n - 2),
    }
}

fn criterion_benchmark(c: &mut Criterion) {
    let (g, _) = new_test_graph();
    let f = || {
        g.find_cliques();
        ()
    };
    c.bench_function("find_cliques", |b| b.iter(f));
}

criterion_group!(benches, criterion_benchmark);
criterion_main!(benches);