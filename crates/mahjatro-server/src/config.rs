use std::net::SocketAddr;

use rand::RngCore;
use tracing::warn;

#[derive(Clone, Debug)]
pub struct OAuthProviderConfig {
    pub client_id: String,
    pub client_secret: String,
}

#[derive(Clone, Debug)]
pub struct AppConfig {
    pub bind_addr: SocketAddr,
    pub database_path: String,
    pub public_api_url: String,
    pub frontend_redirect_url: String,
    pub allowed_origins: Vec<String>,
    pub jwt_secret: Vec<u8>,
    pub google: Option<OAuthProviderConfig>,
    pub github: Option<OAuthProviderConfig>,
    pub discord: Option<OAuthProviderConfig>,
    /// Strictly gated: only honored when `public_api_url` targets localhost / 127.0.0.1.
    pub dev_auth_enabled: bool,
}

impl AppConfig {
    pub fn is_local_dev(&self) -> bool {
        is_localhost_url(&self.public_api_url)
    }

    pub fn enabled_providers(&self) -> Vec<&'static str> {
        let mut out = Vec::new();
        if self.google.is_some() {
            out.push("google");
        }
        if self.github.is_some() {
            out.push("github");
        }
        if self.discord.is_some() {
            out.push("discord");
        }
        if self.dev_auth_enabled && self.is_local_dev() {
            out.push("dev");
        }
        out
    }

    pub fn from_env() -> Result<Self, String> {
        let _ = dotenvy::dotenv();

        // Safe default for local testing: 127.0.0.1 (never 0.0.0.0 by default).
        // In K3s Deployment, override via BIND_ADDR=0.0.0.0:8081.
        let bind_raw = std::env::var("BIND_ADDR").unwrap_or_else(|_| "127.0.0.1:8081".to_string());
        let bind_addr: SocketAddr = bind_raw
            .parse()
            .map_err(|e| format!("Invalid BIND_ADDR '{bind_raw}': {e}"))?;

        let database_path = std::env::var("DATABASE_PATH")
            .unwrap_or_else(|_| "./mahjatro_dev.db".to_string());

        let public_api_url = std::env::var("PUBLIC_API_URL")
            .unwrap_or_else(|_| format!("http://{bind_addr}"))
            .trim_end_matches('/')
            .to_string();

        let frontend_redirect_url = std::env::var("FRONTEND_REDIRECT_URL")
            .unwrap_or_else(|_| "http://127.0.0.1:8080/".to_string());

        let allowed_origins_raw = std::env::var("ALLOWED_ORIGINS")
            .unwrap_or_else(|_| "http://127.0.0.1:8080,http://localhost:8080".to_string());
        let allowed_origins: Vec<String> = allowed_origins_raw
            .split(',')
            .map(|s| s.trim().trim_end_matches('/').to_string())
            .filter(|s| !s.is_empty() && s != "*")
            .collect();
        if allowed_origins.is_empty() {
            return Err("ALLOWED_ORIGINS must contain at least one explicit origin (wildcard '*' is forbidden)".to_string());
        }

        let local = is_localhost_url(&public_api_url);

        // Fail closed in production if JWT_SECRET is missing or too short.
        // In local development, generate an ephemeral 32-byte OS-random secret with a loud warning.
        let jwt_secret = match std::env::var("JWT_SECRET") {
            Ok(val) if val.len() >= 32 => val.into_bytes(),
            Ok(_) => {
                return Err("JWT_SECRET must be at least 32 characters long".to_string());
            }
            Err(_) if local => {
                let mut key = vec![0u8; 32];
                rand::rngs::OsRng.fill_bytes(&mut key);
                warn!(
                    "JWT_SECRET not set in local dev mode: generated ephemeral OS-random secret (sessions reset on restart)"
                );
                key
            }
            Err(_) => {
                return Err(
                    "JWT_SECRET is required when PUBLIC_API_URL is not localhost".to_string(),
                );
            }
        };

        let read_oauth = |prefix: &str| -> Option<OAuthProviderConfig> {
            let id = std::env::var(format!("{prefix}_CLIENT_ID")).ok()?;
            let secret = std::env::var(format!("{prefix}_CLIENT_SECRET")).ok()?;
            let id = id.trim().to_string();
            let secret = secret.trim().to_string();
            if id.is_empty() || secret.is_empty() {
                None
            } else {
                Some(OAuthProviderConfig {
                    client_id: id,
                    client_secret: secret,
                })
            }
        };

        let dev_auth_requested = std::env::var("DEV_AUTH_ENABLED")
            .map(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "1" | "true" | "yes"))
            .unwrap_or(false);
        if dev_auth_requested && !local {
            return Err(
                "DEV_AUTH_ENABLED=true is forbidden when PUBLIC_API_URL is not localhost"
                    .to_string(),
            );
        }

        Ok(Self {
            bind_addr,
            database_path,
            public_api_url,
            frontend_redirect_url,
            allowed_origins,
            jwt_secret,
            google: read_oauth("GOOGLE"),
            github: read_oauth("GITHUB"),
            discord: read_oauth("DISCORD"),
            dev_auth_enabled: dev_auth_requested && local,
        })
    }

    pub fn callback_url(&self, provider: &str) -> String {
        format!("{}/auth/callback/{provider}", self.public_api_url)
    }
}

pub fn is_localhost_url(url: &str) -> bool {
    let lower = url.to_ascii_lowercase();
    lower.starts_with("http://localhost:")
        || lower == "http://localhost"
        || lower.starts_with("http://127.0.0.1:")
        || lower == "http://127.0.0.1"
}
