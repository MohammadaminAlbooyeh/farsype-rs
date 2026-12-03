use crate::config::OutboxConfig;
use crate::error::Result;
use crate::publisher::Publisher;
use crate::retry::RetryPolicy;
use crate::store::OutboxStore;
use std::sync::Arc;
use tracing::{error, info, warn};

pub struct OutboxWorker {
    store: Arc<dyn OutboxStore>,
    publisher: Arc<dyn Publisher>,
    config: OutboxConfig,
    retry_policy: RetryPolicy,
}

impl OutboxWorker {
    pub fn new(
        store: Arc<dyn OutboxStore>,
        publisher: Arc<dyn Publisher>,
        config: OutboxConfig,
        retry_policy: RetryPolicy,
    ) -> Self {
        Self {
            store,
            publisher,
            config,
            retry_policy,
        }
    }

    pub async fn run(&self) -> Result<()> {
        loop {
            if let Err(e) = self.poll_once().await {
                error!(error = %e, "outbox poll iteration failed");
            }

            tokio::time::sleep(self.config.poll_interval).await;
        }
    }

    pub async fn poll_once(&self) -> Result<()> {
        let messages = self.store.fetch_pending(self.config.batch_size).await?;

        for message in messages {
            match self.publisher.publish(&message).await {
                Ok(()) => {
                    self.store.mark_sent(message.id).await?;
                    info!(message_id = %message.id, "message published");
                }
                Err(e) => {
                    let attempts = message.attempts + 1;

                    if self.retry_policy.should_retry(attempts) {
                        warn!(message_id = %message.id, attempt = attempts, error = %e, "publish failed, will retry");
                    } else {
                        error!(message_id = %message.id, "max retries exceeded");
                    }

                    self.store.mark_failed(message.id, attempts).await?;
                }
            }
        }

        Ok(())
    }
}
