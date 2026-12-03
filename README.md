# outboxed-rs

Transactional outbox pattern implementation for Rust backends.

`outboxed-rs` lets a service atomically persist a domain change and the event
describing it in the same database transaction, then reliably relays that
event to a message broker via a background worker — avoiding the dual-write
problem of writing to a database and a broker as two separate steps.

See [`docs/architecture.md`](docs/architecture.md) for the full design.

## Features

- `OutboxStore` trait, with `postgres` and `mysql` implementations (via [sqlx](https://github.com/launchbadge/sqlx))
- `Publisher` trait, with `kafka` ([rdkafka](https://github.com/fede1024/rust-rdkafka)),
  `rabbitmq` ([lapin](https://github.com/amqp-rs/lapin)) and `webhook` ([reqwest](https://github.com/seanmonstar/reqwest)) implementations
- Background `OutboxWorker` poll loop with configurable batch size and interval
- Exponential backoff retry policy

Each backend is behind its own Cargo feature flag, so you only compile and
link what you use.

## Usage

Add the crate with the backends you need:

```toml
[dependencies]
outboxed-rs = { version = "0.1", features = ["postgres", "kafka"] }
```

Run the migration in [`migrations/postgres/0001_create_outbox_table.sql`](migrations/postgres/0001_create_outbox_table.sql)
(or the MySQL equivalent) against your database, then:

```rust
let message = OutboxMessage::new(
    "order",
    "order-123",
    "order.created",
    serde_json::json!({ "total_cents": 4599 }),
);
store.insert(&message).await?;

let worker = OutboxWorker::new(store, publisher, OutboxConfig::default(), RetryPolicy::default());
worker.run().await?;
```

See [`examples/`](examples) for complete, runnable end-to-end examples.

## Development

```sh
cargo test --all-features
cargo clippy --all-targets --all-features
cargo fmt
```

Integration tests spin up real databases with [testcontainers](https://github.com/testcontainers/testcontainers-rs)
and require a local Docker daemon.

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or
[MIT license](LICENSE-MIT) at your option.
