//! Minimal end-to-end example: insert a message into a Postgres-backed
//! outbox and relay it to Kafka using the worker's poll loop.
//!
//! Run with: `cargo run --example basic_postgres_kafka --features postgres,kafka`

#[cfg(all(feature = "postgres", feature = "kafka"))]
#[tokio::main]
async fn main() -> anyhow::Result<()> {
    use outboxed_rs::publisher::kafka::KafkaPublisher;
    use outboxed_rs::store::postgres::PostgresStore;
    use outboxed_rs::{OutboxConfig, OutboxMessage, OutboxWorker, RetryPolicy};
    use rdkafka::config::ClientConfig;
    use rdkafka::producer::FutureProducer;
    use sqlx::postgres::PgPoolOptions;
    use std::sync::Arc;

    let database_url =
        std::env::var("DATABASE_URL").unwrap_or_else(|_| "postgres://localhost/outbox".into());
    let pool = PgPoolOptions::new().connect(&database_url).await?;
    let store = Arc::new(PostgresStore::new(pool));

    let producer: FutureProducer = ClientConfig::new()
        .set("bootstrap.servers", "localhost:9092")
        .create()?;
    let publisher = Arc::new(KafkaPublisher::new(producer, "outbox-events"));

    let message = OutboxMessage::new(
        "order",
        "order-123",
        "order.created",
        serde_json::json!({ "order_id": "order-123", "total_cents": 4599 }),
    );
    store.insert(&message).await?;

    let worker = OutboxWorker::new(
        store,
        publisher,
        OutboxConfig::default(),
        RetryPolicy::default(),
    );
    worker.poll_once().await?;

    Ok(())
}

#[cfg(not(all(feature = "postgres", feature = "kafka")))]
fn main() {
    eprintln!("run with --features postgres,kafka");
}
