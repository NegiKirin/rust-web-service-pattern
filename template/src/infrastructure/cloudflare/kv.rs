use super::{bounded, envelope, status, transport, Endpoint, Error, CONTROL_RESPONSE_LIMIT};
use reqwest::Method;
use serde_json::Value;

const MAX_VALUE_BYTES: usize = 25 * 1024 * 1024;
const MAX_KEY_BYTES: usize = 512;
const MIN_TTL_SECS: u32 = 60;

#[derive(Clone)]
pub struct Kv(Endpoint);

impl Kv {
    pub(super) fn new(endpoint: Endpoint) -> Self {
        Self(endpoint)
    }

    /// A 404 is returned as a status error: it may indicate a missing key or a missing resource.
    pub async fn get(&self, key: &str) -> Result<Vec<u8>, Error> {
        let response = self
            .request(Method::GET, key)?
            .send()
            .await
            .map_err(transport)?;
        status(&response)?;
        bounded(response, MAX_VALUE_BYTES).await
    }

    pub async fn put(&self, key: &str, value: &[u8], ttl_secs: Option<u32>) -> Result<(), Error> {
        if value.len() > MAX_VALUE_BYTES || ttl_secs.is_some_and(|ttl| ttl < MIN_TTL_SECS) {
            return Err(Error::InvalidInput(
                "invalid KV value size or expiration TTL",
            ));
        }
        let request = self.request(Method::PUT, key)?;
        let request = match ttl_secs {
            Some(ttl) => request.query(&[("expiration_ttl", ttl)]),
            None => request,
        };
        let response = request
            .header("content-type", "application/octet-stream")
            .body(value.to_vec())
            .send()
            .await
            .map_err(transport)?;
        envelope::<Value>(response, CONTROL_RESPONSE_LIMIT).await?;
        Ok(())
    }

    pub async fn delete(&self, key: &str) -> Result<(), Error> {
        let response = self
            .request(Method::DELETE, key)?
            .send()
            .await
            .map_err(transport)?;
        envelope::<Value>(response, CONTROL_RESPONSE_LIMIT).await?;
        Ok(())
    }

    fn request(&self, method: Method, key: &str) -> Result<reqwest::RequestBuilder, Error> {
        if key.len() > MAX_KEY_BYTES {
            return Err(Error::InvalidInput("KV key exceeds size limit"));
        }
        self.0.request(method, &[key])
    }
}
