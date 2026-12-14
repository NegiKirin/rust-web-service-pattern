use super::{Client, Error};
use axum::{body::Bytes, extract::Request, http::StatusCode, Router};
use serde_json::{json, Value};
use std::time::Duration;

async fn stub(app: Router) -> (reqwest::Url, tokio::task::JoinHandle<()>) {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}/client/v4/", listener.local_addr().unwrap())
        .parse()
        .unwrap();
    let task = tokio::spawn(async { axum::serve(listener, app).await.unwrap() });
    (url, task)
}

#[tokio::test]
async fn queue_push_pull_and_settle_use_documented_contract() {
    let app = Router::new().fallback(|request: Request| async move {
        assert_eq!(request.method(), "POST");
        assert_eq!(request.headers()["authorization"], "Bearer test-token");
        let (parts, body) = request.into_parts();
        let body = axum::body::to_bytes(body, 4096).await.unwrap();
        let body: Value = serde_json::from_slice(&body).unwrap();
        let result = match parts.uri.path() {
            "/client/v4/accounts/account/queues/queue/messages" => {
                assert_eq!(body, json!({"content_type":"json","body":{"event_id":"event"}}));
                json!({})
            }
            "/client/v4/accounts/account/queues/queue/messages/pull" => {
                assert_eq!(body, json!({"batch_size":2,"visibility_timeout_ms":30000}));
                json!({"messages":[{"id":"message","lease_id":"lease","body":"e30=","attempts":1,"metadata":{"CF-Content-Type":"json"}}]})
            }
            "/client/v4/accounts/account/queues/queue/messages/ack" => {
                assert_eq!(body, json!({"acks":[{"lease_id":"lease"}],"retries":[{"lease_id":"other","delay_seconds":10}]}));
                json!({"ackCount":1,"retryCount":0,"warnings":{"other":"expired"}})
            }
            path => panic!("unexpected path {path}"),
        };
        axum::Json(json!({"success":true,"result":result}))
    });
    let (url, task) = stub(app).await;
    let client = Client::for_test(url, Duration::from_secs(2)).unwrap();
    let queues = client.queues("account", "queue", "test-token").unwrap();
    queues.push(&json!({"event_id":"event"})).await.unwrap();
    let messages = queues.pull(2, 30_000).await.unwrap();
    assert_eq!(messages[0].body_bytes().unwrap(), b"{}");
    let outcome = queues
        .settle(&[&messages[0].lease_id], &[("other", 10)])
        .await
        .unwrap();
    assert_eq!(
        (
            outcome.ack_count,
            outcome.retry_count,
            outcome.warning_count
        ),
        (1, 0, 1)
    );
    task.abort();
}

#[tokio::test]
async fn kv_preserves_bytes_encodes_keys_and_sends_ttl() {
    let app = Router::new().fallback(|request: Request| async move {
        assert_eq!(
            request.uri().path(),
            "/client/v4/accounts/account/storage/kv/namespaces/ns/values/a%2Fb%3F%23%252F"
        );
        match request.method().as_str() {
            "GET" => (StatusCode::OK, Bytes::from_static(b"\0value")).into_response(),
            "PUT" => {
                assert_eq!(request.uri().query(), Some("expiration_ttl=60"));
                assert_eq!(
                    request.headers()["content-type"],
                    "application/octet-stream"
                );
                assert_eq!(
                    axum::body::to_bytes(request.into_body(), 1024)
                        .await
                        .unwrap(),
                    b"\0value".as_slice()
                );
                axum::Json(json!({"success":true})).into_response()
            }
            "DELETE" => axum::Json(json!({"success":true})).into_response(),
            _ => unreachable!(),
        }
    });
    let (url, task) = stub(app).await;
    let client = Client::for_test(url, Duration::from_secs(2)).unwrap();
    let kv = client.kv("account", "ns", "test-token").unwrap();
    let key = "a/b?#%2F";
    assert_eq!(kv.get(key).await.unwrap(), b"\0value");
    kv.put(key, b"\0value", Some(60)).await.unwrap();
    kv.delete(key).await.unwrap();
    assert!(matches!(
        kv.put(key, b"", Some(59)).await,
        Err(Error::InvalidInput(_))
    ));
    task.abort();
}

#[tokio::test]
async fn kv_distinguishes_miss_rate_limit_timeout_and_provider_failure() {
    let app = Router::new().fallback(|request: Request| async move {
        match request.uri().path().rsplit('/').next().unwrap() {
            "miss" => StatusCode::NOT_FOUND.into_response(),
            "limited" => (StatusCode::TOO_MANY_REQUESTS, [("retry-after", "15")]).into_response(),
            "slow" => {
                tokio::time::sleep(Duration::from_secs(1)).await;
                StatusCode::OK.into_response()
            }
            _ => (StatusCode::BAD_GATEWAY, "private-upstream-details").into_response(),
        }
    });
    let (url, task) = stub(app).await;
    let client = Client::for_test(url, Duration::from_millis(250)).unwrap();
    let kv = client.kv("account", "ns", "test-token").unwrap();
    assert!(matches!(kv.get("miss").await, Err(Error::Status { status: 404 })));
    assert!(matches!(
        kv.get("limited").await,
        Err(Error::RateLimited {
            retry_after_secs: Some(15)
        })
    ));
    assert!(matches!(kv.get("slow").await, Err(Error::Timeout)));
    let error = kv.get("failure").await.unwrap_err();
    assert!(matches!(error, Error::Status { status: 502 }));
    assert!(!error.to_string().contains("private-upstream-details"));
    task.abort();
}

use axum::response::IntoResponse;

#[test]
fn public_factory_builds_without_opening_a_connection() {
    let client = Client::new().unwrap();
    assert!(matches!(
        client.queues("account", "queue", "a\nb"),
        Err(Error::InvalidInput(_))
    ));
}
