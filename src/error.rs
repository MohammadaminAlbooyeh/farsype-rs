use thiserror::Error;

#[derive(Debug, Error)]
pub enum OutboxError {
    #[error("storage error: {0}")]
    Storage(String),

    #[error("publish error: {0}")]
    Publish(String),

    #[error("serialization error: {0}")]
    Serialization(#[from] serde_json::Error),

    #[error("message not found: {0}")]
    NotFound(uuid::Uuid),

    #[error("max retries exceeded for message {0}")]
    MaxRetriesExceeded(uuid::Uuid),
}

pub type Result<T> = std::result::Result<T, OutboxError>;
