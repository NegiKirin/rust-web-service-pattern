use crate::handlers::user;
use anyhow::{Context, Result};
use axum::{
    extract::{Path as AssetPath, State},
    http::{header, StatusCode},
    response::{IntoResponse, Redirect, Response},
    routing::get,
    Json, Router,
};
use std::{io::Write, net::SocketAddr, path::Path, sync::Arc};
use utoipa::OpenApi;
use utoipa_swagger_ui::Config;

const SPEC_PATH: &str = "/openapi.json";

#[derive(OpenApi)]
#[openapi(
    info(title = "Example HTTP API"),
    paths(
        user::list_users,
        user::create_user,
        user::get_user,
        user::update_user,
        user::delete_user,
        user::get_user_profile
    )
)]
struct ApiDoc;

pub(crate) fn export(path: &Path) -> Result<()> {
    let directory = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let mut file = tempfile::NamedTempFile::new_in(directory)
        .context("Could not create temporary OpenAPI output")?;
    serde_json::to_writer_pretty(&mut file, &ApiDoc::openapi())
        .context("Could not write OpenAPI output")?;
    file.write_all(b"\n")
        .context("Could not finish OpenAPI output")?;
    file.as_file()
        .sync_all()
        .context("Could not sync OpenAPI output")?;
    file.persist_noclobber(path)
        .map_err(|error| error.error)
        .context("Could not publish OpenAPI output; choose a new writable path")?;
    Ok(())
}

pub(crate) fn mount(app: Router, enabled: bool, address: SocketAddr) -> Router {
    if !enabled || !address.ip().is_loopback() {
        return app;
    }
    let config = Config::new([SPEC_PATH])
        .query_config_enabled(false)
        .try_it_out_enabled(false)
        .supported_submit_methods([] as [&str; 0])
        .validator_url("none")
        .persist_authorization(false);
    let docs =
        Router::new()
            .route("/docs", get(|| async { Redirect::temporary("/docs/") }))
            .route("/docs/", get(|State(config)| async { asset("", config) }))
            .route(
                "/docs/*asset",
                get(
                    |AssetPath(path): AssetPath<String>, State(config)| async move {
                        asset(&path, config)
                    },
                ),
            )
            .with_state(Arc::new(config))
            .route(SPEC_PATH, get(|| async { Json(ApiDoc::openapi()) }));
    app.merge(docs)
}

fn asset(path: &str, config: Arc<Config<'static>>) -> Response {
    match utoipa_swagger_ui::serve(path, config) {
        Ok(Some(file)) => {
            let response = ([(header::CONTENT_TYPE, file.content_type)], file.bytes);
            if file.gzpipped {
                ([(header::CONTENT_ENCODING, "gzip")], response).into_response()
            } else {
                response.into_response()
            }
        }
        Ok(None) => StatusCode::NOT_FOUND.into_response(),
        Err(error) => {
            tracing::error!(%error, "Could not serve Swagger UI asset");
            StatusCode::INTERNAL_SERVER_ERROR.into_response()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{
        body::Body,
        http::{Request, StatusCode},
    };
    use http_body_util::BodyExt;
    use tower::ServiceExt;

    #[tokio::test]
    async fn serves_the_same_spec_over_an_actual_loopback_listener() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let app = mount(Router::new(), true, address);
        let (stop, stopped) = tokio::sync::oneshot::channel();
        let server = tokio::spawn(async move {
            axum::serve(listener, app)
                .with_graceful_shutdown(async {
                    let _ = stopped.await;
                })
                .await
                .unwrap();
        });
        let client = reqwest::Client::builder()
            .no_proxy()
            .timeout(std::time::Duration::from_secs(5))
            .build()
            .unwrap();
        let spec = client
            .get(format!("http://{address}{SPEC_PATH}"))
            .send()
            .await
            .unwrap()
            .error_for_status()
            .unwrap()
            .json::<serde_json::Value>()
            .await
            .unwrap();
        assert_eq!(spec, serde_json::to_value(ApiDoc::openapi()).unwrap());
        stop.send(()).unwrap();
        server.await.unwrap();
    }

    #[tokio::test]
    async fn only_opted_in_loopback_routers_serve_docs() {
        for (enabled, address, expected) in [
            (false, "127.0.0.1:3000", StatusCode::NOT_FOUND),
            (true, "0.0.0.0:3000", StatusCode::NOT_FOUND),
            (true, "[::]:3000", StatusCode::NOT_FOUND),
            (true, "127.0.0.1:3000", StatusCode::OK),
            (true, "[::1]:3000", StatusCode::OK),
        ] {
            let app = mount(Router::new(), enabled, address.parse().unwrap());
            for path in [
                SPEC_PATH,
                "/docs/",
                "/docs/swagger-initializer.js",
                "/docs/swagger-ui.css",
            ] {
                let response = app
                    .clone()
                    .oneshot(Request::get(path).body(Body::empty()).unwrap())
                    .await
                    .unwrap();
                assert_eq!(response.status(), expected, "{address} {path}");
                if expected == StatusCode::OK && path.ends_with("initializer.js") {
                    let bytes = response.into_body().collect().await.unwrap().to_bytes();
                    let script = std::str::from_utf8(&bytes).unwrap();
                    for setting in [
                        "\"supportedSubmitMethods\": []",
                        "\"validatorUrl\": \"none\"",
                        "\"persistAuthorization\": false",
                        "\"queryConfigEnabled\": false",
                    ] {
                        assert!(script.contains(setting), "Missing {setting}: {script}");
                    }
                }
            }
        }
    }
}
