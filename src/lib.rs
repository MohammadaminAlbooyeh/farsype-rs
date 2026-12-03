//! `outboxed-rs` implements the transactional outbox pattern for Rust backends.
//!
//! It provides an [`OutboxStore`] trait for persisting outbox messages inside
//! the same database transaction as your business data, and a [`Publisher`]
//! trait for relaying those messages to a message broker. An [`OutboxWorker`]
//! polls the store and drives messages from the store to the publisher with
//! retry/backoff.

pub mod config;
pub mod error;
pub mod message;
pub mod publisher;
pub mod retry;
pub mod store;
pub mod worker;

pub use config::OutboxConfig;
pub use error::{OutboxError, Result};
pub use message::{MessageStatus, OutboxMessage};
pub use publisher::Publisher;
pub use retry::RetryPolicy;
pub use store::OutboxStore;
pub use worker::OutboxWorker;
