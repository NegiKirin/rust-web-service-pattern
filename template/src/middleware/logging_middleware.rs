use axum::{extract::Request, http::HeaderValue, response::Response};
use std::{
    future::Future,
    pin::Pin,
    task::{Context, Poll},
};
use tower::{Layer, Service};
use tracing::Instrument;
use uuid::Uuid;

#[derive(Clone)]
pub struct LoggingMiddlewareLayer;

impl LoggingMiddlewareLayer {
    pub fn new() -> Self {
        Self
    }
}

impl<S> Layer<S> for LoggingMiddlewareLayer {
    type Service = LoggingMiddlewareService<S>;

    fn layer(&self, inner: S) -> Self::Service {
        LoggingMiddlewareService { inner }
    }
}

#[derive(Clone)]
pub struct LoggingMiddlewareService<S> {
    inner: S,
}

impl<S> Service<Request> for LoggingMiddlewareService<S>
where
    S: Service<Request, Response = Response> + Clone + Send + 'static,
    S::Future: Send + 'static,
{
    type Response = S::Response;
    type Error = S::Error;
    type Future = Pin<Box<dyn Future<Output = Result<Self::Response, Self::Error>> + Send>>;

    fn poll_ready(&mut self, cx: &mut Context<'_>) -> Poll<Result<(), Self::Error>> {
        self.inner.poll_ready(cx)
    }

    fn call(&mut self, mut req: Request) -> Self::Future {
        let correlation_id = match req.headers().get("x-correlation-id") {
            Some(value) if value.to_str().is_ok() => value.clone(),
            _ => {
                let value = HeaderValue::from_str(&Uuid::new_v4().to_string())
                    .unwrap_or_else(|_| HeaderValue::from_static("unavailable"));
                req.headers_mut().insert("x-correlation-id", value.clone());
                value
            }
        };

        let request_id = Uuid::new_v4().to_string();
        // Create a tracing span that will be active for the entire request
        let span = tracing::info_span!(
            "http_request",
            correlation_id = %correlation_id.to_str().unwrap_or("unavailable"),
            request_id= %request_id,
            method = %req.method(),
            version = ?req.version(),
        );

        let mut inner = self.inner.clone();
        let response = async move {
            
            tracing::info!("Request started");
            
            let start_time = std::time::Instant::now();
            let result = inner.call(req).await;
            let duration = start_time.elapsed();
            
            match &result {
                Ok(response) => {
                    tracing::info!(
                        status = %response.status(),
                        duration_ms = %duration.as_millis(),
                        "Request completed"
                    );
                }
                Err(_) => {
                    tracing::error!(
                        duration_ms = %duration.as_millis(),
                        "Request failed"
                    );
                }
            }
            
            // Add request ID to response headers
            if let Ok(mut response) = result {
                response
                    .headers_mut()
                    .insert("x-correlation-id", correlation_id);
                Ok(response)
            } else {
                result
            }
        };
        Box::pin(response.instrument(span))
    }
}