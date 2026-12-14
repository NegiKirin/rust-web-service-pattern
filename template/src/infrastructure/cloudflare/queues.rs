use super::{envelope, Endpoint, Error, CONTROL_RESPONSE_LIMIT};
use base64::{engine::general_purpose::STANDARD, Engine};
use reqwest::Method;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{HashMap, HashSet};

const MAX_BATCH: usize = 100;
const MAX_VISIBILITY_MS: u32 = 43_200_000;
const MAX_DELAY_SECS: u32 = 86_400;
// Leave headroom for provider metadata within the 128 KB message limit.
const MAX_MESSAGE_BYTES: usize = 127_000;
const PULL_RESPONSE_LIMIT: usize = 24 * 1024 * 1024;

#[derive(Clone)]
pub struct Queues(Endpoint);

#[derive(Deserialize)]
pub struct Delivery {
    pub id: String,
    pub lease_id: String,
    pub attempts: u32,
    body: String,
    #[serde(default)]
    metadata: HashMap<String, Value>,
}

impl Delivery {
    pub fn body_bytes(&self) -> Result<Vec<u8>, Error> {
        match self.metadata.get("CF-Content-Type").and_then(Value::as_str) {
            Some("json" | "bytes") => STANDARD
                .decode(&self.body)
                .map_err(|_| Error::InvalidResponse),
            Some("text") => Ok(self.body.as_bytes().to_vec()),
            _ => Err(Error::InvalidResponse),
        }
    }
}

#[derive(Deserialize)]
struct Pulled {
    messages: Vec<Delivery>,
}

#[derive(Serialize)]
struct Lease<'a> {
    lease_id: &'a str,
}

#[derive(Serialize)]
struct Retry<'a> {
    lease_id: &'a str,
    delay_seconds: u32,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SettlementResult {
    ack_count: usize,
    retry_count: usize,
    #[serde(default)]
    warnings: HashMap<String, String>,
}

pub struct Settlement {
    pub ack_count: usize,
    pub retry_count: usize,
    pub warning_count: usize,
}

impl Queues {
    pub(super) fn new(endpoint: Endpoint) -> Self {
        Self(endpoint)
    }

    pub async fn push(&self, body: &Value) -> Result<(), Error> {
        let request_body =
            serde_json::to_vec(&serde_json::json!({"content_type": "json", "body": body}))
                .map_err(|_| Error::InvalidInput("queue message is not serializable"))?;
        if request_body.len() > MAX_MESSAGE_BYTES {
            return Err(Error::InvalidInput(
                "queue message exceeds adapter size limit",
            ));
        }
        let response = self
            .0
            .request(Method::POST, &[])?
            .header("content-type", "application/json")
            .body(request_body)
            .send()
            .await
            .map_err(super::transport)?;
        envelope::<Value>(response, CONTROL_RESPONSE_LIMIT).await?;
        Ok(())
    }

    pub async fn pull(
        &self,
        batch_size: usize,
        visibility_timeout_ms: u32,
    ) -> Result<Vec<Delivery>, Error> {
        if !(1..=MAX_BATCH).contains(&batch_size)
            || !(1..=MAX_VISIBILITY_MS).contains(&visibility_timeout_ms)
        {
            return Err(Error::InvalidInput(
                "invalid queue batch size or visibility timeout",
            ));
        }
        let response = self
            .0
            .request(Method::POST, &["pull"])?
            .json(&serde_json::json!({
                "batch_size": batch_size, "visibility_timeout_ms": visibility_timeout_ms
            }))
            .send()
            .await
            .map_err(super::transport)?;
        let pulled: Pulled = envelope(response, PULL_RESPONSE_LIMIT)
            .await?
            .ok_or(Error::InvalidResponse)?;
        if pulled.messages.len() > batch_size
            || pulled
                .messages
                .iter()
                .any(|m| m.id.is_empty() || m.lease_id.is_empty())
        {
            return Err(Error::InvalidResponse);
        }
        Ok(pulled.messages)
    }

    /// Settle leases from a pull. Counts can indicate partial success even on HTTP 200.
    pub async fn settle(
        &self,
        acks: &[&str],
        retries: &[(&str, u32)],
    ) -> Result<Settlement, Error> {
        if !(1..=MAX_BATCH).contains(&acks.len().saturating_add(retries.len())) {
            return Err(Error::InvalidInput("invalid settlement batch size"));
        }
        let mut seen = HashSet::new();
        if acks
            .iter()
            .copied()
            .chain(retries.iter().map(|(id, _)| *id))
            .any(|id| id.is_empty() || id.len() > 1024 || !seen.insert(id))
            || retries.iter().any(|(_, delay)| *delay > MAX_DELAY_SECS)
        {
            return Err(Error::InvalidInput("invalid queue lease or retry delay"));
        }
        let acks_body: Vec<_> = acks.iter().map(|lease_id| Lease { lease_id }).collect();
        let retries_body: Vec<_> = retries
            .iter()
            .map(|&(lease_id, delay_seconds)| Retry {
                lease_id,
                delay_seconds,
            })
            .collect();
        let response = self
            .0
            .request(Method::POST, &["ack"])?
            .json(&serde_json::json!({
                "acks": acks_body, "retries": retries_body
            }))
            .send()
            .await
            .map_err(super::transport)?;
        let result: SettlementResult = envelope(response, CONTROL_RESPONSE_LIMIT)
            .await?
            .ok_or(Error::InvalidResponse)?;
        if result.ack_count > acks.len() || result.retry_count > retries.len() {
            return Err(Error::InvalidResponse);
        }
        Ok(Settlement {
            ack_count: result.ack_count,
            retry_count: result.retry_count,
            warning_count: result.warnings.len(),
        })
    }
}
