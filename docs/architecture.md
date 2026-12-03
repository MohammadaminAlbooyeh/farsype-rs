# Architecture

`outboxed-rs` implements the [transactional outbox pattern](https://microservices.io/patterns/data/transactional-outbox.html):
a service that needs to atomically update its own database state and publish
an event writes both the state change and the event in the same database
transaction, into an `outbox_messages` table. A separate worker process then
polls that table and relays pending messages to a message broker, marking
each as sent once delivered.

This avoids the dual-write problem: without an outbox, a service that writes
to its database and then separately publishes to a broker can crash between
the two steps, leaving the database and the broker inconsistent.

```
 ┌─────────────┐        same DB transaction        ┌───────────────────┐
 │  Your app    │ ─────────────────────────────────▶ │  business tables   │
 │  (service)   │                                    └───────────────────┘
 │              │ ─────────────────────────────────▶ ┌───────────────────┐
 └─────────────┘                                    │  outbox_messages   │
                                                     └─────────┬─────────┘
                                                               │ poll (SELECT ... FOR UPDATE SKIP LOCKED)
                                                               ▼
                                                     ┌───────────────────┐
                                                     │   OutboxWorker     │
                                                     └─────────┬─────────┘
                                                               │ publish
                                                               ▼
                                                     ┌───────────────────┐
                                                     │  Kafka / RabbitMQ  │
                                                     │  / Webhook         │
                                                     └───────────────────┘
```

## Components

- **`OutboxMessage`** (`src/message.rs`): the row shape — id, aggregate type/id,
  event type, JSON payload, timestamps, status and attempt count.
- **`OutboxStore`** (`src/store/mod.rs`): a trait abstracting the database
  backend (`insert`, `fetch_pending`, `mark_sent`, `mark_failed`), with
  `postgres` and `mysql` implementations behind Cargo features.
- **`Publisher`** (`src/publisher/mod.rs`): a trait abstracting the message
  broker, with `kafka`, `rabbitmq` and `webhook` implementations behind
  Cargo features.
- **`OutboxWorker`** (`src/worker.rs`): polls `OutboxStore::fetch_pending`,
  publishes each message via a `Publisher`, and marks it sent or failed.
- **`RetryPolicy`** (`src/retry.rs`): exponential backoff with a configurable
  cap and max attempt count, kept separate so it is independently testable.

## Why Cargo features for backends

Pulling in `rdkafka` or `sqlx`'s full Postgres driver by default would slow
down compilation for users who only need one backend. Each store and
publisher implementation is gated behind its own feature flag, so `cargo add
outboxed-rs --features postgres,kafka` only compiles what's used.

## Concurrency

`fetch_pending` uses `SELECT ... FOR UPDATE SKIP LOCKED`, so multiple worker
instances can poll the same table concurrently without double-publishing a
message or blocking on row locks held by another worker.
