use criterion::{black_box, criterion_group, criterion_main, Criterion};

use ipot_demo::run_ipot;


fn bench_ipot(c: &mut Criterion) {
    let mut group = c.benchmark_group("ipot");
    group.sample_size(10);
    group.bench_function("ipot_2000", |b| {
        b.iter(|| black_box(run_ipot(2000)))
    });
    group.finish();
}

criterion_group!(benches, bench_ipot);
criterion_main!(benches);
