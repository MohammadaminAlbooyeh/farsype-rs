use crate::error::{OutboxError, Result};
use crate::message::OutboxMessage;
use crate::publisher::Publisher;
use async_trait::async_trait;
use reqwest::Client;

pub struct WebhookPublisher {
    client: Client,
    url: String,
}

impl WebhookPublisher {
    pub fn new(client: Client, url: impl Into<String>) -> Self {
        Self {
            client,
            url: url.into(),
        }
    }
}

#[async_trait]
impl Publisher for WebhookPublisher {
    async fn publish(&self, message: &OutboxMessage) -> Result<()> {
        let response = self
            .client
            .post(&self.url)
            .json(message)
            .send()
            .await
            .map_err(|e| OutboxError::Publish(e.to_string()))?;

        if !response.status().is_success() {
            return Err(OutboxError::Publish(format!(
                "webhook returned status {}",
                response.status()
            )));
        }

        Ok(())
    }
}
