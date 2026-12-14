use std::process::{Command, Output};

#[test]
fn exports_openapi_without_loading_runtime_configuration() {
    let directory = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
    std::fs::create_dir(&directory).unwrap();
    std::fs::write(directory.join(".env"), "invalid dotenv line").unwrap();
    let run = || {
        Command::new(env!("CARGO_BIN_EXE_http-example-server"))
            .env_clear()
            .env("APP_SERVER__PORT", "invalid")
            .current_dir(&directory)
            .args(["--export-openapi", "openapi.json"])
            .output()
            .unwrap()
    };
    let first = run();
    let bytes = std::fs::read(directory.join("openapi.json"));
    let second = run();
    let after = std::fs::read(directory.join("openapi.json"));
    std::fs::remove_dir_all(&directory).unwrap();
    assert!(
        first.status.success(),
        "{}",
        String::from_utf8_lossy(&first.stderr)
    );
    assert!(!second.status.success());
    let bytes = bytes.unwrap();
    assert_eq!(bytes, after.unwrap());
    let spec: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert!(spec["paths"]["/api/v1/users"]["post"].is_object());
}

fn start_with(settings: &[(&str, &str)]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_http-example-server"))
        .env_clear()
        .current_dir(std::env::temp_dir())
        .envs(settings.iter().copied())
        .output()
        .expect("start test server")
}

#[test]
fn rejects_invalid_port_before_opening_database() {
    let output = start_with(&[("APP_SERVER__PORT", "not-a-port")]);
    assert!(!output.status.success());
    let error = String::from_utf8_lossy(&output.stderr);
    assert!(
        error.contains("Invalid application configuration"),
        "{error}"
    );
}

#[test]
fn rejects_zero_pool_size_before_opening_database() {
    let output = start_with(&[("APP_DATABASE__MAX_CONNECTIONS", "0")]);
    assert!(!output.status.success());
    let error = String::from_utf8_lossy(&output.stderr);
    assert!(error.contains("database.max_connections"), "{error}");
}

#[test]
fn requires_database_url() {
    let output = start_with(&[]);
    assert!(!output.status.success());
    let error = String::from_utf8_lossy(&output.stderr);
    assert!(error.contains("DATABASE_URL is required"), "{error}");
}

#[test]
fn enabled_queues_requires_its_own_token_before_database() {
    let output = start_with(&[
        ("APP_CLOUDFLARE__QUEUES__ENABLED", "true"),
        (
            "APP_CLOUDFLARE__QUEUES__ACCOUNT_ID",
            "0123456789abcdef0123456789abcdef",
        ),
        (
            "APP_CLOUDFLARE__QUEUES__QUEUE_ID",
            "0123456789abcdef0123456789abcdef",
        ),
    ]);
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("CLOUDFLARE_QUEUES_API_TOKEN"));
}

#[test]
fn enabled_kv_does_not_require_queues_or_connect_on_startup() {
    let output = start_with(&[
        ("APP_CLOUDFLARE__KV__ENABLED", "true"),
        (
            "APP_CLOUDFLARE__KV__ACCOUNT_ID",
            "0123456789abcdef0123456789abcdef",
        ),
        (
            "APP_CLOUDFLARE__KV__NAMESPACE_ID",
            "0123456789abcdef0123456789abcdef",
        ),
        ("CLOUDFLARE_KV_API_TOKEN", "synthetic-test-token"),
    ]);
    assert!(!output.status.success());
    let error = String::from_utf8_lossy(&output.stderr);
    assert!(error.contains("DATABASE_URL is required"), "{error}");
    assert!(!error.contains("synthetic-test-token"), "{error}");
}

#[test]
fn rejects_malformed_database_url_without_echoing_it() {
    let marker = "synthetic-test-secret";
    let output = start_with(&[("DATABASE_URL", marker)]);
    assert!(!output.status.success());
    let error = String::from_utf8_lossy(&output.stderr);
    assert!(error.contains("DATABASE_URL is invalid"), "{error}");
    assert!(!error.contains(marker), "{error}");
}
