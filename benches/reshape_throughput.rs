use criterion::{black_box, criterion_group, criterion_main, Criterion};
use farsype::bidi::reshape::reshape;

fn bench_reshape(c: &mut Criterion) {
    let short = "سلام دنیا";
    let long = "این یک متن طولانی فارسی است که برای اندازه‌گیری سرعت ترکیب حروف استفاده می‌شود 2026"
        .repeat(20);

    c.bench_function("reshape_short", |b| b.iter(|| reshape(black_box(short))));

    c.bench_function("reshape_long", |b| b.iter(|| reshape(black_box(&long))));
}

criterion_group!(benches, bench_reshape);
criterion_main!(benches);
