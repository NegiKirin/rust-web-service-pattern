mod config;
mod domain;
mod handlers;
mod infrastructure;
mod middleware;
mod openapi;
mod repositories;
mod routes;
mod services;
mod utils;

use anyhow::{Context, Result};
use config::AppConfig;
use infrastructure::db::{self, Readiness};
use repositories::user::UserRepository;
use services::user::UserService;
use std::{future::IntoFuture, sync::Arc, time::Duration};
use tokio::{
    net::TcpListener,
    sync::oneshot,
    time::{timeout_at, Instant},
};
use tracing::info;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

pub type AppState = Arc<UserService>;

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    match args.as_slice() {
        [] => run_server(),
        [flag, path] if flag == "--export-openapi" => openapi::export(std::path::Path::new(path)),
        _ => anyhow::bail!("Usage: http-example-server [--export-openapi PATH]"),
    }
}

#[tokio::main]
async fn run_server() -> Result<()> {
    if let Err(error) = dotenvy::dotenv() {
        if !error.not_found() {
            anyhow::bail!("Could not load .env; check its format and permissions");
        }
    }
    let config = AppConfig::load()?;
    // Keep enabled capabilities at the composition root until a service needs one.
    let _cloudflare = config.cloudflare.connect()?;
    let db_options = db::connect_options()?;
    init_tracing(&config)?;
    let pool = db::connect(db_options, &config.database).await?;
    let repository = Arc::new(UserRepository::new(pool.clone()));
    let service = Arc::new(UserService::new(repository));
    let readiness = Readiness::new(pool.clone());
    let app = routes::create_routes(service, readiness.probe());

    let shutdown = shutdown_signal().context("Could not register shutdown signals")?;
    let listener = TcpListener::bind((config.server.host.as_str(), config.server.port))
        .await
        .context("Could not bind HTTP listener")?;
    let address = listener
        .local_addr()
        .context("Could not inspect HTTP listener")?;
    let app = openapi::mount(app, config.openapi.enabled(), address);
    info!(%address, environment = %config.environment, "Server listening");
    serve(
        listener,
        app,
        readiness,
        pool,
        shutdown,
        config.server.shutdown_timeout(),
    )
    .await
}

async fn serve(
    listener: TcpListener,
    app: axum::Router,
    readiness: Readiness,
    pool: sqlx::PgPool,
    shutdown: impl std::future::Future<Output = std::io::Result<()>>,
    budget: Duration,
) -> Result<()> {
    let (stop, stopped) = oneshot::channel();
    let server = axum::serve(listener, app)
        .with_graceful_shutdown(async {
            let _ = stopped.await;
        })
        .into_future();
    tokio::pin!(server);
    let signal = tokio::select! {
        result = &mut server => {
            timeout_at(Instant::now() + budget, pool.close()).await
                .context("Database pool shutdown deadline exceeded")?;
            return result.context("HTTP server stopped unexpectedly");
        }
        signal = shutdown => signal,
    };

    let deadline = Instant::now() + budget;
    readiness.start_draining();
    info!("Draining HTTP requests");
    let _ = stop.send(());
    timeout_at(deadline, async {
        let result = server.await;
        pool.close().await;
        result
    })
    .await
    .context("Shutdown deadline exceeded")??;
    signal.context("Could not receive shutdown signal")
}

#[cfg(unix)]
fn shutdown_signal() -> std::io::Result<impl std::future::Future<Output = std::io::Result<()>>> {
    use tokio::signal::unix::{signal, SignalKind};
    let mut terminate = signal(SignalKind::terminate())?;
    let mut interrupt = signal(SignalKind::interrupt())?;
    Ok(async move {
        tokio::select! {
            _ = terminate.recv() => {},
            _ = interrupt.recv() => {},
        }
        Ok(())
    })
}

#[cfg(not(unix))]
fn shutdown_signal() -> std::io::Result<impl std::future::Future<Output = std::io::Result<()>>> {
    Ok(tokio::signal::ctrl_c())
}

fn init_tracing(config: &AppConfig) -> Result<()> {
    let level = config.logging.level()?;

    let env_filter = tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| {
        format!("{}={}", env!("CARGO_PKG_NAME").replace('-', "_"), level).into()
    });

    if config.logging.json_format {
        // JSON formatted logs with spans as fields (dict/object format)
        tracing_subscriber::registry()
            .with(env_filter)
            .with(
                tracing_subscriber::fmt::layer()
                    .json()
                    .with_current_span(true) // Include current span fields in log
                    .with_span_list(false) // Don't include spans as a list
                    .flatten_event(true), // Flatten span fields into the main log object
            )
            .init();
    } else {
        // Human-readable logs for development
        tracing_subscriber::registry()
            .with(env_filter)
            .with(
                tracing_subscriber::fmt::layer()
                    .with_target(true)
                    .with_thread_ids(false)
                    .with_file(false)
                    .with_line_number(false),
            )
            .init();
    }

    tracing::info!(
        format = if config.logging.json_format { "json" } else { "text" },
        level = %config.logging.level,
        "Logging initialized"
    );

    Ok(())
}
