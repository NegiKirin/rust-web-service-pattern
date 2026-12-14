use crate::config::DatabaseConfig;
use anyhow::{anyhow, ensure, Result};
use sqlx::{
    postgres::{PgConnectOptions, PgPoolOptions},
    PgPool,
};
use std::{
    env,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
    time::Duration,
};

#[derive(Clone)]
pub(crate) struct Readiness {
    pool: PgPool,
    draining: Arc<AtomicBool>,
}

impl Readiness {
    pub(crate) fn new(pool: PgPool) -> Self {
        Self {
            pool,
            draining: Arc::default(),
        }
    }

    pub(crate) fn start_draining(&self) {
        self.draining.store(true, Ordering::Relaxed);
    }

    pub(crate) fn probe(&self) -> ReadinessProbe {
        ReadinessProbe(self.clone())
    }
}

#[derive(Clone)]
pub(crate) struct ReadinessProbe(Readiness);

impl ReadinessProbe {
    pub(crate) async fn is_ready(&self) -> bool {
        !self.0.draining.load(Ordering::Relaxed)
            && is_available(&self.0.pool).await
            && !self.0.draining.load(Ordering::Relaxed)
    }
}

pub(crate) fn connect_options() -> Result<PgConnectOptions> {
    let url = env::var("DATABASE_URL").map_err(|error| match error {
        env::VarError::NotPresent => anyhow!("DATABASE_URL is required"),
        env::VarError::NotUnicode(_) => anyhow!("DATABASE_URL is invalid"),
    })?;
    ensure!(
        url.starts_with("postgres://") || url.starts_with("postgresql://"),
        "DATABASE_URL is invalid; expected a PostgreSQL URL"
    );
    url.parse().map_err(|_| anyhow!("DATABASE_URL is invalid"))
}

pub(crate) async fn connect(options: PgConnectOptions, config: &DatabaseConfig) -> Result<PgPool> {
    PgPoolOptions::new()
        .max_connections(config.max_connections)
        .acquire_timeout(Duration::from_secs(config.acquire_timeout_secs.into()))
        .connect_with(options)
        .await
        .map_err(|_| {
            anyhow!("Could not connect to PostgreSQL; check DATABASE_URL and connectivity")
        })
}

async fn is_available(pool: &PgPool) -> bool {
    const READINESS_TIMEOUT: Duration = Duration::from_secs(1);
    matches!(
        tokio::time::timeout(READINESS_TIMEOUT, sqlx::query("SELECT 1").execute(pool)).await,
        Ok(Ok(_))
    )
}
