//! Integration tests against a real Postgres instance via `testcontainers`.
//!
//! Run with: `cargo test --test integration_postgres --features postgres`

#![cfg(feature = "postgres")]

use outboxed_rs::store::postgres::PostgresStore;
use outboxed_rs::{OutboxMessage, OutboxStore};
use sqlx::postgres::PgPoolOptions;
use testcontainers::core::WaitFor;
use testcontainers::{runners::AsyncRunner, GenericImage};

#[tokio::test]
async fn insert_and_fetch_pending_round_trip() {
    let image = GenericImage::new("postgres", "16-alpine")
        .with_wait_for(WaitFor::message_on_stdout(
            "database system is ready to accept connections",
        ))
        .with_env_var("POSTGRES_PASSWORD", "postgres")
        .with_env_var("POSTGRES_DB", "outbox");

    let container = image
        .start()
        .await
        .expect("failed to start postgres container");
    let port = container
        .get_host_port_ipv4(5432)
        .await
        .expect("failed to get mapped port");

    let database_url = format!("postgres://postgres:postgres@127.0.0.1:{port}/outbox");
    let pool = PgPoolOptions::new()
        .connect(&database_url)
        .await
        .expect("failed to connect to postgres");

    sqlx::query(include_str!(
        "../migrations/postgres/0001_create_outbox_table.sql"
    ))
    .execute(&pool)
    .await
    .expect("failed to run migration");

    let store = PostgresStore::new(pool);

    let message = OutboxMessage::new(
        "order",
        "order-1",
        "order.created",
        serde_json::json!({ "total_cents": 1000 }),
    );
    store.insert(&message).await.expect("insert failed");

    let pending = store.fetch_pending(10).await.expect("fetch_pending failed");
    assert_eq!(pending.len(), 1);
    assert_eq!(pending[0].id, message.id);

    store.mark_sent(message.id).await.expect("mark_sent failed");

    let pending_after = store.fetch_pending(10).await.expect("fetch_pending failed");
    assert!(pending_after.is_empty());
}
