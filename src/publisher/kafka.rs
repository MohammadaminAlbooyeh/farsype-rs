use crate::error::{OutboxError, Result};
use crate::message::OutboxMessage;
use crate::publisher::Publisher;
use async_trait::async_trait;
use rdkafka::producer::{FutureProducer, FutureRecord};
use rdkafka::util::Timeout;
use std::time::Duration;

pub struct KafkaPublisher {
    producer: FutureProducer,
    topic: String,
}

impl KafkaPublisher {
    pub fn new(producer: FutureProducer, topic: impl Into<String>) -> Self {
        Self {
            producer,
            topic: topic.into(),
        }
    }
}

#[async_trait]
impl Publisher for KafkaPublisher {
    async fn publish(&self, message: &OutboxMessage) -> Result<()> {
        let payload = serde_json::to_vec(message)?;
        let key = message.id.to_string();

        self.producer
            .send(
                FutureRecord::to(&self.topic).payload(&payload).key(&key),
                Timeout::After(Duration::from_secs(5)),
            )
            .await
            .map_err(|(e, _)| OutboxError::Publish(e.to_string()))?;

        Ok(())
    }
}
