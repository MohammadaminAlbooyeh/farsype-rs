use crate::error::{OutboxError, Result};
use crate::message::{MessageStatus, OutboxMessage};
use crate::store::OutboxStore;
use async_trait::async_trait;
use sqlx::PgPool;
use uuid::Uuid;

pub struct PostgresStore {
    pool: PgPool,
}

impl PostgresStore {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl OutboxStore for PostgresStore {
    async fn insert(&self, message: &OutboxMessage) -> Result<()> {
        sqlx::query(
            r#"
            INSERT INTO outbox_messages
                (id, aggregate_type, aggregate_id, event_type, payload, created_at, status, attempts)
            VALUES ($1, $2, $3, $4, $5, $6, 'pending', 0)
            "#,
        )
        .bind(message.id)
        .bind(&message.aggregate_type)
        .bind(&message.aggregate_id)
        .bind(&message.event_type)
        .bind(&message.payload)
        .bind(message.created_at)
        .execute(&self.pool)
        .await
        .map_err(|e| OutboxError::Storage(e.to_string()))?;

        Ok(())
    }

    async fn fetch_pending(&self, batch_size: u32) -> Result<Vec<OutboxMessage>> {
        let rows = sqlx::query_as::<_, PgOutboxRow>(
            r#"
            SELECT id, aggregate_type, aggregate_id, event_type, payload, created_at, status, attempts
            FROM outbox_messages
            WHERE status = 'pending'
            ORDER BY created_at
            FOR UPDATE SKIP LOCKED
            LIMIT $1
            "#,
        )
        .bind(batch_size as i64)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| OutboxError::Storage(e.to_string()))?;

        Ok(rows.into_iter().map(Into::into).collect())
    }

    async fn mark_sent(&self, id: Uuid) -> Result<()> {
        sqlx::query("UPDATE outbox_messages SET status = 'sent' WHERE id = $1")
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(|e| OutboxError::Storage(e.to_string()))?;

        Ok(())
    }

    async fn mark_failed(&self, id: Uuid, attempts: u32) -> Result<()> {
        sqlx::query(
            "UPDATE outbox_messages SET status = 'failed', attempts = $2 WHERE id = $1",
        )
        .bind(id)
        .bind(attempts as i32)
        .execute(&self.pool)
        .await
        .map_err(|e| OutboxError::Storage(e.to_string()))?;

        Ok(())
    }
}

#[derive(sqlx::FromRow)]
struct PgOutboxRow {
    id: Uuid,
    aggregate_type: String,
    aggregate_id: String,
    event_type: String,
    payload: serde_json::Value,
    created_at: chrono::DateTime<chrono::Utc>,
    status: String,
    attempts: i32,
}

impl From<PgOutboxRow> for OutboxMessage {
    fn from(row: PgOutboxRow) -> Self {
        let status = match row.status.as_str() {
            "sent" => MessageStatus::Sent,
            "failed" => MessageStatus::Failed,
            _ => MessageStatus::Pending,
        };

        OutboxMessage {
            id: row.id,
            aggregate_type: row.aggregate_type,
            aggregate_id: row.aggregate_id,
            event_type: row.event_type,
            payload: row.payload,
            created_at: row.created_at,
            status,
            attempts: row.attempts as u32,
        }
    }
}
