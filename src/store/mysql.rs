use crate::error::{OutboxError, Result};
use crate::message::{MessageStatus, OutboxMessage};
use crate::store::OutboxStore;
use async_trait::async_trait;
use sqlx::MySqlPool;
use uuid::Uuid;

pub struct MySqlStore {
    pool: MySqlPool,
}

impl MySqlStore {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl OutboxStore for MySqlStore {
    async fn insert(&self, message: &OutboxMessage) -> Result<()> {
        sqlx::query(
            r#"
            INSERT INTO outbox_messages
                (id, aggregate_type, aggregate_id, event_type, payload, created_at, status, attempts)
            VALUES (?, ?, ?, ?, ?, ?, 'pending', 0)
            "#,
        )
        .bind(message.id.to_string())
        .bind(&message.aggregate_type)
        .bind(&message.aggregate_id)
        .bind(&message.event_type)
        .bind(message.payload.to_string())
        .bind(message.created_at)
        .execute(&self.pool)
        .await
        .map_err(|e| OutboxError::Storage(e.to_string()))?;

        Ok(())
    }

    async fn fetch_pending(&self, batch_size: u32) -> Result<Vec<OutboxMessage>> {
        let rows = sqlx::query_as::<_, MySqlOutboxRow>(
            r#"
            SELECT id, aggregate_type, aggregate_id, event_type, payload, created_at, status, attempts
            FROM outbox_messages
            WHERE status = 'pending'
            ORDER BY created_at
            LIMIT ?
            FOR UPDATE SKIP LOCKED
            "#,
        )
        .bind(batch_size as i64)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| OutboxError::Storage(e.to_string()))?;

        rows.into_iter().map(TryInto::try_into).collect()
    }

    async fn mark_sent(&self, id: Uuid) -> Result<()> {
        sqlx::query("UPDATE outbox_messages SET status = 'sent' WHERE id = ?")
            .bind(id.to_string())
            .execute(&self.pool)
            .await
            .map_err(|e| OutboxError::Storage(e.to_string()))?;

        Ok(())
    }

    async fn mark_failed(&self, id: Uuid, attempts: u32) -> Result<()> {
        sqlx::query("UPDATE outbox_messages SET status = 'failed', attempts = ? WHERE id = ?")
            .bind(attempts as i32)
            .bind(id.to_string())
            .execute(&self.pool)
            .await
            .map_err(|e| OutboxError::Storage(e.to_string()))?;

        Ok(())
    }
}

#[derive(sqlx::FromRow)]
struct MySqlOutboxRow {
    id: String,
    aggregate_type: String,
    aggregate_id: String,
    event_type: String,
    payload: String,
    created_at: chrono::DateTime<chrono::Utc>,
    status: String,
    attempts: i32,
}

impl TryFrom<MySqlOutboxRow> for OutboxMessage {
    type Error = OutboxError;

    fn try_from(row: MySqlOutboxRow) -> Result<Self> {
        let status = match row.status.as_str() {
            "sent" => MessageStatus::Sent,
            "failed" => MessageStatus::Failed,
            _ => MessageStatus::Pending,
        };

        Ok(OutboxMessage {
            id: Uuid::parse_str(&row.id).map_err(|e| OutboxError::Storage(e.to_string()))?,
            aggregate_type: row.aggregate_type,
            aggregate_id: row.aggregate_id,
            event_type: row.event_type,
            payload: serde_json::from_str(&row.payload)?,
            created_at: row.created_at,
            status,
            attempts: row.attempts as u32,
        })
    }
}
