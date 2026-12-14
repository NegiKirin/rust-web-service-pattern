mod health;
mod user;

use crate::middleware::logging_middleware::LoggingMiddlewareLayer;
use crate::services::user::UserService;
use axum::Router;
use std::sync::Arc;

pub(crate) fn create_routes(
    user_service: Arc<UserService>,
    readiness: crate::infrastructure::ReadinessProbe,
) -> Router {
    let health_routes = health::routes();
    let ready_route = Router::new()
        .route("/ready", axum::routing::get(crate::handlers::health::ready))
        .with_state(readiness);
    let user_routes = user::routes().with_state(user_service);
    let api_routes = Router::new()
        .nest("/health", health_routes)
        .nest("/users", user_routes)
        .merge(ready_route);

    Router::new()
        .route("/", axum::routing::get(crate::handlers::health::root))
        .nest("/api/v1", api_routes)
        .layer(LoggingMiddlewareLayer::new())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::repositories::user::UserRepository;
    use axum::{
        body::Body,
        http::{header, Request, StatusCode},
    };
    use http_body_util::BodyExt;
    use tower::ServiceExt;

    fn router_with_pool(pool: sqlx::PgPool) -> Router {
        let readiness = crate::infrastructure::db::Readiness::new(pool.clone());
        let service = Arc::new(UserService::new(Arc::new(UserRepository::new(pool))));
        create_routes(service, readiness.probe())
    }

    async fn db_router() -> Router {
        let url = std::env::var("TEST_DATABASE_URL")
            .expect("set TEST_DATABASE_URL to an isolated, migrated test database");
        let pool = sqlx::PgPool::connect(&url)
            .await
            .expect("connect to test database");
        router_with_pool(pool)
    }

    #[tokio::test]
    #[ignore = "requires an isolated, migrated PostgreSQL database"]
    async fn create_returns_the_location_of_the_resource() {
        let router = db_router().await;
        let email = format!("{}@example.invalid", uuid::Uuid::new_v4());
        let request = Request::builder()
            .method("POST")
            .uri("/api/v1/users")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(
                serde_json::json!({"name":"Example","email":email,"age":25}).to_string(),
            ))
            .unwrap();
        let response = router.oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::CREATED);
        let location = response.headers()[header::LOCATION].clone();
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        let body: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        let id = body["data"]["id"].as_str().unwrap();
        assert_eq!(location.to_str().unwrap(), format!("/api/v1/users/{id}"));
        assert!(body["timestamp"].is_string());

        // A fresh pool and router must read the same resource after rewiring.
        let path = location.to_str().unwrap();
        let restarted = db_router().await;
        let response = restarted
            .clone()
            .oneshot(Request::builder().uri(path).body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        let fetched: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(fetched["data"], body["data"]);

        let request = Request::builder()
            .method("DELETE")
            .uri(path)
            .body(Body::empty())
            .unwrap();
        let response = restarted.oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::NO_CONTENT);
        assert!(response
            .into_body()
            .collect()
            .await
            .unwrap()
            .to_bytes()
            .is_empty());
    }

    #[tokio::test]
    #[ignore = "requires an isolated, migrated PostgreSQL database"]
    async fn duplicate_email_returns_conflict_without_echoing_email() {
        let router = db_router().await;
        let email = format!("{}@example.invalid", uuid::Uuid::new_v4());
        let request = || {
            Request::builder()
                .method("POST")
                .uri("/api/v1/users")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    serde_json::json!({"name":"Example","email":email,"age":25}).to_string(),
                ))
                .unwrap()
        };
        let (a, b) = tokio::join!(
            router.clone().oneshot(request()),
            router.clone().oneshot(request()),
        );
        let (a, b) = (a.unwrap(), b.unwrap());
        let (created, response) = if a.status() == StatusCode::CREATED {
            (a, b)
        } else {
            (b, a)
        };
        assert_eq!(created.status(), StatusCode::CREATED);
        assert_eq!(response.status(), StatusCode::CONFLICT);
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        let body: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(body["error"]["code"], "USER_ALREADY_EXISTS");
        assert_eq!(body["error"]["message"], "User already exists");
        let path = created.headers()[header::LOCATION].to_str().unwrap();
        let request = Request::builder()
            .method("DELETE")
            .uri(path)
            .body(Body::empty())
            .unwrap();
        assert_eq!(
            router.oneshot(request).await.unwrap().status(),
            StatusCode::NO_CONTENT
        );
    }

    #[tokio::test]
    async fn closed_database_fails_readiness_but_not_liveness() {
        let pool = sqlx::postgres::PgPoolOptions::new()
            .connect_lazy("postgres://unused@127.0.0.1/unused")
            .unwrap();
        pool.close().await;
        let router = router_with_pool(pool);
        for (uri, status) in [
            ("/api/v1/ready", StatusCode::SERVICE_UNAVAILABLE),
            ("/api/v1/health", StatusCode::OK),
        ] {
            let request = Request::builder().uri(uri).body(Body::empty()).unwrap();
            assert_eq!(
                router.clone().oneshot(request).await.unwrap().status(),
                status
            );
        }
    }

    #[tokio::test]
    async fn does_not_allow_cross_origin_access_by_default() {
        let pool = sqlx::postgres::PgPoolOptions::new()
            .connect_lazy("postgres://unused@127.0.0.1/unused")
            .unwrap();
        let router = router_with_pool(pool);
        let request = Request::builder()
            .uri("/api/v1/health")
            .header(header::ORIGIN, "https://example.invalid")
            .body(Body::empty())
            .unwrap();
        let response = router.oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        assert!(!response
            .headers()
            .contains_key(header::ACCESS_CONTROL_ALLOW_ORIGIN));
    }
}
