#[cfg(feature = "postgres")]
pub mod postgres;

#[cfg(feature = "mysql")]
pub mod mysql;

use crate::error::Result;
use crate::message::OutboxMessage;
use async_trait::async_trait;
use uuid::Uuid;

#[async_trait]
pub trait OutboxStore: Send + Sync {
    async fn insert(&self, message: &OutboxMessage) -> Result<()>;

    async fn fetch_pending(&self, batch_size: u32) -> Result<Vec<OutboxMessage>>;

    async fn mark_sent(&self, id: Uuid) -> Result<()>;

    async fn mark_failed(&self, id: Uuid, attempts: u32) -> Result<()>;
}
