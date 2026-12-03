use crate::error::{OutboxError, Result};
use crate::message::OutboxMessage;
use crate::publisher::Publisher;
use async_trait::async_trait;
use lapin::{options::BasicPublishOptions, BasicProperties, Channel};

pub struct RabbitMqPublisher {
    channel: Channel,
    exchange: String,
    routing_key: String,
}

impl RabbitMqPublisher {
    pub fn new(
        channel: Channel,
        exchange: impl Into<String>,
        routing_key: impl Into<String>,
    ) -> Self {
        Self {
            channel,
            exchange: exchange.into(),
            routing_key: routing_key.into(),
        }
    }
}

#[async_trait]
impl Publisher for RabbitMqPublisher {
    async fn publish(&self, message: &OutboxMessage) -> Result<()> {
        let payload = serde_json::to_vec(message)?;

        self.channel
            .basic_publish(
                &self.exchange,
                &self.routing_key,
                BasicPublishOptions::default(),
                &payload,
                BasicProperties::default(),
            )
            .await
            .map_err(|e| OutboxError::Publish(e.to_string()))?
            .await
            .map_err(|e| OutboxError::Publish(e.to_string()))?;

        Ok(())
    }
}
