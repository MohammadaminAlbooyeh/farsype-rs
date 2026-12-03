//! Benchmarks the raw cost of constructing and serializing outbox messages,
//! as a proxy for insert throughput before a database is involved.
//!
//! Run with: `cargo bench`

use criterion::{black_box, criterion_group, criterion_main, Criterion};
use outboxed_rs::OutboxMessage;

fn bench_message_construction(c: &mut Criterion) {
    c.bench_function("construct_outbox_message", |b| {
        b.iter(|| {
            black_box(OutboxMessage::new(
                "order",
                "order-123",
                "order.created",
                serde_json::json!({ "total_cents": 4599 }),
            ))
        });
    });
}

fn bench_message_serialization(c: &mut Criterion) {
    let message = OutboxMessage::new(
        "order",
        "order-123",
        "order.created",
        serde_json::json!({ "total_cents": 4599 }),
    );

    c.bench_function("serialize_outbox_message", |b| {
        b.iter(|| black_box(serde_json::to_vec(&message).unwrap()));
    });
}

criterion_group!(
    benches,
    bench_message_construction,
    bench_message_serialization
);
criterion_main!(benches);
