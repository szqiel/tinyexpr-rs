use criterion::{criterion_group, criterion_main, Criterion};

fn bench_eval(c: &mut Criterion) {
    c.bench_function("interp_basic", |b| {
        b.iter(|| {
            tinyexpr_rs::interp("1 + 2 * 3", None);
        })
    });
}

criterion_group!(benches, bench_eval);
criterion_main!(benches);
