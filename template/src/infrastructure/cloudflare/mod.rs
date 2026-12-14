//! Cloudflare REST capabilities for the native server. No background work is started here.

mod kv;
mod queues;
#[cfg(test)]
mod tests;

pub use kv::Kv;
pub use queues::{Delivery, Queues, Settlement};

use reqwest::{
    header::{HeaderValue, AUTHORIZATION},
    Response, Url,
};
use serde::Deserialize;
use std::time::Duration;

const API: &str = "https://api.cloudflare.com/client/v4/";
const CONTROL_RESPONSE_LIMIT: usize = 64 * 1024;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("Invalid Cloudflare input: {0}")]
    InvalidInput(&'static str),
    #[error("Could not initialize the Cloudflare HTTP client")]
    Initialize,
    #[error("Cloudflare request timed out; outcome may be unknown")]
    Timeout,
    #[error("Cloudflare transport failed; outcome may be unknown")]
    Transport,
    #[error("Cloudflare returned HTTP {status}")]
    Status { status: u16 },
    #[error("Cloudflare rate limited the request")]
    RateLimited { retry_after_secs: Option<u64> },
    #[error("Cloudflare rejected the request")]
    Rejected,
    #[error("Invalid Cloudflare response; outcome may be unknown")]
    InvalidResponse,
}

#[derive(Clone)]
pub struct Client {
    http: reqwest::Client,
    base: Url,
}

impl Client {
    pub fn new() -> Result<Self, Error> {
        Self::build(
            API.parse().map_err(|_| Error::Initialize)?,
            Duration::from_secs(5),
        )
    }

    fn build(base: Url, timeout: Duration) -> Result<Self, Error> {
        let http = reqwest::Client::builder()
            .connect_timeout(timeout.min(Duration::from_secs(2)))
            .timeout(timeout)
            .redirect(reqwest::redirect::Policy::none())
            .retry(reqwest::retry::never())
            .no_proxy()
            .build()
            .map_err(|_| Error::Initialize)?;
        Ok(Self { http, base })
    }

    #[cfg(test)]
    pub(crate) fn for_test(base: Url, timeout: Duration) -> Result<Self, Error> {
        Self::build(base, timeout)
    }

    pub fn queues(&self, account: &str, queue: &str, token: &str) -> Result<Queues, Error> {
        Ok(Queues::new(self.endpoint(
            &["accounts", account, "queues", queue, "messages"],
            token,
        )?))
    }

    pub fn kv(&self, account: &str, namespace: &str, token: &str) -> Result<Kv, Error> {
        Ok(Kv::new(self.endpoint(
            &[
                "accounts",
                account,
                "storage",
                "kv",
                "namespaces",
                namespace,
                "values",
            ],
            token,
        )?))
    }

    fn endpoint(&self, segments: &[&str], token: &str) -> Result<Endpoint, Error> {
        if token.is_empty() || !token.bytes().all(|b| b.is_ascii_graphic()) {
            return Err(Error::InvalidInput("invalid API token"));
        }
        let mut authorization = HeaderValue::from_str(&format!("Bearer {token}"))
            .map_err(|_| Error::InvalidInput("invalid API token"))?;
        authorization.set_sensitive(true);
        Ok(Endpoint {
            http: self.http.clone(),
            url: extend(&self.base, segments)?,
            authorization,
        })
    }
}

#[derive(Clone)]
struct Endpoint {
    http: reqwest::Client,
    url: Url,
    authorization: HeaderValue,
}

impl Endpoint {
    fn request(
        &self,
        method: reqwest::Method,
        extra: &[&str],
    ) -> Result<reqwest::RequestBuilder, Error> {
        Ok(self
            .http
            .request(method, extend(&self.url, extra)?)
            .header(AUTHORIZATION, self.authorization.clone()))
    }
}

fn extend(base: &Url, segments: &[&str]) -> Result<Url, Error> {
    if segments.iter().any(|s| matches!(*s, "" | "." | "..")) {
        return Err(Error::InvalidInput("invalid URL path segment"));
    }
    let mut url = base.clone();
    url.path_segments_mut()
        .map_err(|_| Error::Initialize)?
        .pop_if_empty()
        .extend(segments);
    Ok(url)
}

fn transport(error: reqwest::Error) -> Error {
    if error.is_timeout() {
        Error::Timeout
    } else {
        Error::Transport
    }
}

fn status(response: &Response) -> Result<(), Error> {
    match response.status().as_u16() {
        200..=299 => Ok(()),
        429 => Err(Error::RateLimited {
            retry_after_secs: response
                .headers()
                .get("retry-after")
                .and_then(|value| value.to_str().ok())
                .and_then(|value| value.parse().ok()),
        }),
        status => Err(Error::Status { status }),
    }
}

async fn bounded(mut response: Response, limit: usize) -> Result<Vec<u8>, Error> {
    if response
        .content_length()
        .is_some_and(|len| len > limit as u64)
    {
        return Err(Error::InvalidResponse);
    }
    let mut body = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(transport)? {
        if chunk.len() > limit - body.len() {
            return Err(Error::InvalidResponse);
        }
        body.extend_from_slice(&chunk);
    }
    Ok(body)
}

#[derive(Deserialize)]
struct Envelope<T> {
    success: bool,
    result: Option<T>,
}

async fn envelope<T: serde::de::DeserializeOwned>(
    response: Response,
    limit: usize,
) -> Result<Option<T>, Error> {
    status(&response)?;
    let body = bounded(response, limit).await?;
    let value: Envelope<T> = serde_json::from_slice(&body).map_err(|_| Error::InvalidResponse)?;
    if value.success {
        Ok(value.result)
    } else {
        Err(Error::Rejected)
    }
}
