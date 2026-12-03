//! Tests the worker's retry/backoff behavior against in-memory fakes, without
//! requiring a real database or broker.

use async_trait::async_trait;
use outboxed_rs::{
    MessageStatus, OutboxConfig, OutboxError, OutboxMessage, OutboxStore, OutboxWorker, Publisher,
    RetryPolicy,
};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::sync::Arc;
use uuid::Uuid;

#[derive(Default)]
struct InMemoryStore {
    messages: Mutex<Vec<OutboxMessage>>,
}

#[async_trait]
impl OutboxStore for InMemoryStore {
    async fn insert(&self, message: &OutboxMessage) -> outboxed_rs::Result<()> {
        self.messages.lock().unwrap().push(message.clone());
        Ok(())
    }

    async fn fetch_pending(&self, batch_size: u32) -> outboxed_rs::Result<Vec<OutboxMessage>> {
        Ok(self
            .messages
            .lock()
            .unwrap()
            .iter()
            .filter(|m| matches!(m.status, MessageStatus::Pending))
            .take(batch_size as usize)
            .cloned()
            .collect())
    }

    async fn mark_sent(&self, id: Uuid) -> outboxed_rs::Result<()> {
        let mut messages = self.messages.lock().unwrap();
        if let Some(m) = messages.iter_mut().find(|m| m.id == id) {
            m.status = MessageStatus::Sent;
        }
        Ok(())
    }

    async fn mark_failed(&self, id: Uuid, attempts: u32) -> outboxed_rs::Result<()> {
        let mut messages = self.messages.lock().unwrap();
        if let Some(m) = messages.iter_mut().find(|m| m.id == id) {
            m.status = MessageStatus::Failed;
            m.attempts = attempts;
        }
        Ok(())
    }
}

struct AlwaysFailsPublisher {
    calls: AtomicUsize,
}

#[async_trait]
impl Publisher for AlwaysFailsPublisher {
    async fn publish(&self, _message: &OutboxMessage) -> outboxed_rs::Result<()> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        Err(OutboxError::Publish("simulated failure".into()))
    }
}

#[tokio::test]
async fn failed_publish_marks_message_failed_with_incremented_attempts() {
    let store = Arc::new(InMemoryStore::default());
    let publisher = Arc::new(AlwaysFailsPublisher {
        calls: AtomicUsize::new(0),
    });

    let message = OutboxMessage::new("order", "order-1", "order.created", serde_json::json!({}));
    store.insert(&message).await.unwrap();

    let worker = OutboxWorker::new(
        store.clone(),
        publisher.clone(),
        OutboxConfig::default(),
        RetryPolicy::default(),
    );

    worker.poll_once().await.unwrap();

    let messages = store.messages.lock().unwrap();
    assert_eq!(messages[0].status, MessageStatus::Failed);
    assert_eq!(messages[0].attempts, 1);
    assert_eq!(publisher.calls.load(Ordering::SeqCst), 1);
}
