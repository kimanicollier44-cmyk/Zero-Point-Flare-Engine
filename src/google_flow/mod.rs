use anyhow::Result;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use tracing::{error, info};

#[derive(Debug, Serialize, Deserialize)]
pub struct FlareTelemetryPayload {
    pub block_number: u64,
    pub axis: String,
    pub axis_id: u8,
    pub entropy_score: f64,
    pub state_root: String,
    pub tx_hash: Option<String>,
}

pub struct GoogleFlowClient {
    http: Client,
    webhook_url: String,
}

impl GoogleFlowClient {
    pub fn new(webhook_url: String) -> Self {
        Self {
            http: Client::new(),
            webhook_url,
        }
    }

    pub async fn dispatch(&self, payload: FlareTelemetryPayload) -> Result<()> {
        if self.webhook_url.contains("YOUR_FLOW_ID") || self.webhook_url.is_empty() {
            info!(
                "Google-Flow dry-run payload: {}",
                serde_json::to_string(&payload)?
            );
            return Ok(());
        }

        let res = self
            .http
            .post(&self.webhook_url)
            .json(&payload)
            .send()
            .await?;

        if !res.status().is_success() {
            error!("Google-Flow webhook failed with status: {}", res.status());
        } else {
            info!("Google-Flow event dispatched for axis {}", payload.axis);
        }

        Ok(())
    }
}
