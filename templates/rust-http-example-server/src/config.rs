use anyhow::{ensure, Result};
use serde::Deserialize;
use std::{env, time::Duration};
use tracing::Level;

#[derive(Deserialize)]
#[serde(default)]
pub struct AppConfig {
    pub environment: String,
    pub server: ServerConfig,
    pub logging: LoggingConfig,
    pub database: DatabaseConfig,
    pub cloudflare: CloudflareConfig,
    pub openapi: OpenApiConfig,
}

#[derive(Default, Deserialize)]
#[serde(default)]
pub struct OpenApiConfig {
    enabled: bool,
}

impl OpenApiConfig {
    fn for_environment(self, selected: &str, configured: &str) -> Self {
        Self {
            enabled: self.enabled && selected == "development" && configured == "development",
        }
    }

    pub fn enabled(&self) -> bool {
        self.enabled
    }
}

#[cfg(test)]
#[test]
fn openapi_requires_opt_in_and_both_environment_values_to_be_development() {
    for (enabled, selected, configured, expected) in [
        (false, "development", "development", false),
        (true, "development", "development", true),
        (true, "production", "development", false),
        (true, "development", "production", false),
        (true, "staging", "staging", false),
    ] {
        assert_eq!(
            OpenApiConfig { enabled }
                .for_environment(selected, configured)
                .enabled(),
            expected
        );
    }
    assert!(!OpenApiConfig::default().enabled());
}

#[derive(Default, Deserialize)]
#[serde(default)]
pub struct CloudflareConfig {
    pub queues: CloudflareQueuesConfig,
    pub kv: CloudflareKvConfig,
}

#[derive(Default, Deserialize)]
#[serde(default)]
pub struct CloudflareQueuesConfig {
    pub enabled: bool,
    pub account_id: String,
    pub queue_id: String,
}

#[derive(Default, Deserialize)]
#[serde(default)]
pub struct CloudflareKvConfig {
    pub enabled: bool,
    pub account_id: String,
    pub namespace_id: String,
}

impl CloudflareConfig {
    pub fn connect(
        &self,
    ) -> Result<(
        Option<http_example_server::cloudflare::Queues>,
        Option<http_example_server::cloudflare::Kv>,
    )> {
        if !self.queues.enabled && !self.kv.enabled {
            return Ok((None, None));
        }
        let client = http_example_server::cloudflare::Client::new()?;
        let queues = if self.queues.enabled {
            validate_cloudflare_id(&self.queues.account_id, "cloudflare.queues.account_id")?;
            validate_cloudflare_id(&self.queues.queue_id, "cloudflare.queues.queue_id")?;
            let token = cloudflare_token("CLOUDFLARE_QUEUES_API_TOKEN")?;
            Some(client.queues(&self.queues.account_id, &self.queues.queue_id, &token)?)
        } else {
            None
        };
        let kv = if self.kv.enabled {
            validate_cloudflare_id(&self.kv.account_id, "cloudflare.kv.account_id")?;
            validate_cloudflare_id(&self.kv.namespace_id, "cloudflare.kv.namespace_id")?;
            let token = cloudflare_token("CLOUDFLARE_KV_API_TOKEN")?;
            Some(client.kv(&self.kv.account_id, &self.kv.namespace_id, &token)?)
        } else {
            None
        };
        Ok((queues, kv))
    }
}

fn cloudflare_token(key: &'static str) -> Result<String> {
    let token =
        env::var(key).map_err(|_| anyhow::anyhow!("{key} is required and must be valid UTF-8"))?;
    ensure!(
        !token.is_empty() && token.bytes().all(|byte| byte.is_ascii_graphic()),
        "{key} is invalid"
    );
    Ok(token)
}

fn validate_cloudflare_id(value: &str, setting: &'static str) -> Result<()> {
    ensure!(
        value.len() == 32 && value.bytes().all(|byte| byte.is_ascii_hexdigit()),
        "{setting} must be a 32-character hexadecimal ID"
    );
    Ok(())
}

#[derive(Deserialize)]
#[serde(default)]
pub struct ServerConfig {
    pub host: String,
    pub port: u16,
    pub shutdown_timeout_secs: u32,
}

#[derive(Deserialize)]
#[serde(default)]
pub struct LoggingConfig {
    pub level: String,
    pub json_format: bool,
}

#[derive(Deserialize)]
#[serde(default)]
pub struct DatabaseConfig {
    pub max_connections: u32,
    pub acquire_timeout_secs: u32,
}

impl AppConfig {
    pub fn load() -> Result<Self> {
        let environment = match env::var("APP_ENVIRONMENT") {
            Ok(value) => value,
            Err(env::VarError::NotPresent) => Self::default().environment,
            Err(env::VarError::NotUnicode(_)) => anyhow::bail!("Invalid APP_ENVIRONMENT"),
        };
        // The environment name selects an optional file, not an arbitrary path.
        ensure!(
            !environment.is_empty()
                && environment
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_'),
            "Invalid APP_ENVIRONMENT"
        );

        let settings: Self = config::Config::builder()
            .add_source(config::File::with_name("config/default").required(false))
            .add_source(config::File::with_name(&format!("config/{environment}")).required(false))
            .add_source(config::File::with_name("config/local").required(false))
            .add_source(
                config::Environment::with_prefix("APP")
                    .prefix_separator("_")
                    .separator("__"),
            )
            .build()
            .and_then(config::Config::try_deserialize)
            .map_err(|_| {
                anyhow::anyhow!(
                    "Invalid application configuration; check APP_* variables and config files"
                )
            })?;
        let settings = Self {
            openapi: settings
                .openapi
                .for_environment(&environment, &settings.environment),
            ..settings
        };
        settings.validate()?;
        Ok(settings)
    }

    fn validate(&self) -> Result<()> {
        ensure!(
            !self.server.host.trim().is_empty(),
            "server.host must not be empty"
        );
        ensure!(self.server.port > 0, "server.port must be positive");
        ensure!(
            self.server.shutdown_timeout_secs > 0,
            "server.shutdown_timeout_secs must be positive"
        );
        ensure!(
            self.database.max_connections > 0,
            "database.max_connections must be positive"
        );
        ensure!(
            self.database.acquire_timeout_secs > 0,
            "database.acquire_timeout_secs must be positive"
        );
        self.logging.level()?;
        Ok(())
    }
}

impl ServerConfig {
    pub fn shutdown_timeout(&self) -> Duration {
        Duration::from_secs(self.shutdown_timeout_secs.into())
    }
}

impl LoggingConfig {
    pub fn level(&self) -> Result<Level> {
        self.level
            .parse()
            .map_err(|_| anyhow::anyhow!("Invalid logging.level"))
    }
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            environment: "development".into(),
            server: ServerConfig::default(),
            logging: LoggingConfig::default(),
            database: DatabaseConfig::default(),
            cloudflare: CloudflareConfig::default(),
            openapi: OpenApiConfig::default(),
        }
    }
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            host: "127.0.0.1".into(),
            port: 3000,
            shutdown_timeout_secs: 10,
        }
    }
}

impl Default for LoggingConfig {
    fn default() -> Self {
        Self {
            level: "info".into(),
            json_format: false,
        }
    }
}

impl Default for DatabaseConfig {
    fn default() -> Self {
        Self {
            max_connections: 5,
            acquire_timeout_secs: 5,
        }
    }
}
