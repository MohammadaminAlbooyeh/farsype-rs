//! Minimal example of relaying outbox messages to an HTTP webhook.
//!
//! Run with: `cargo run --example webhook_publisher --features postgres,webhook`

#[cfg(all(feature = "postgres", feature = "webhook"))]
#[tokio::main]
async fn main() -> anyhow::Result<()> {
    use outboxed_rs::publisher::webhook::WebhookPublisher;
    use outboxed_rs::store::postgres::PostgresStore;
    use outboxed_rs::{OutboxConfig, OutboxMessage, OutboxWorker, RetryPolicy};
    use sqlx::postgres::PgPoolOptions;
    use std::sync::Arc;

    let database_url =
        std::env::var("DATABASE_URL").unwrap_or_else(|_| "postgres://localhost/outbox".into());
    let pool = PgPoolOptions::new().connect(&database_url).await?;
    let store = Arc::new(PostgresStore::new(pool));

    let publisher = Arc::new(WebhookPublisher::new(
        reqwest::Client::new(),
        "https://example.com/webhooks/outbox",
    ));

    let message = OutboxMessage::new(
        "user",
        "user-42",
        "user.registered",
        serde_json::json!({ "user_id": "user-42" }),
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

#[cfg(not(all(feature = "postgres", feature = "webhook")))]
fn main() {
    eprintln!("run with --features postgres,webhook");
}
