use std::collections::HashMap;
use std::sync::{Arc, RwLock};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use jsonwebtoken::{decode, encode, Algorithm, DecodingKey, EncodingKey, Header, Validation};
use rand::RngCore;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use uuid::Uuid;

use mahjatro_core::{GameMode, ReplayPayload, ReplayVerification};

use crate::config::AppConfig;

pub const JWT_TTL_SECS: u64 = 15 * 60;
pub const OAUTH_STATE_TTL_SECS: u64 = 5 * 60;
pub const AUTH_EXCHANGE_TTL_SECS: u64 = 60;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct UserProfile {
    pub id: Uuid,
    pub display_name: String,
    pub provider: String,
    pub share_scores: bool,
    pub created_at: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CloudSaveRecord {
    pub revision: u64,
    pub meta_payload: String,
    pub active_run_payload: Option<String>,
    pub updated_at: u64,
}

#[derive(Clone, Debug)]
pub struct PendingOAuthState {
    pub provider: String,
    pub code_verifier: String,
    pub created_at: Instant,
}

#[derive(Clone, Debug)]
pub struct PendingAuthExchange {
    pub user_id: Uuid,
    pub created_at: Instant,
}

#[derive(Clone, Debug)]
pub struct RunTicket {
    pub id: Uuid,
    pub user_id: Uuid,
    pub mode: GameMode,
    pub seed: u64,
    pub started_at: Instant,
    pub submitted: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LeaderboardEntry {
    pub replay_id: Uuid,
    pub user_id: Uuid,
    pub display_name: String,
    pub mode: GameMode,
    pub official_score: i64,
    pub official_time_ms: u64,
    pub is_purist: bool,
    pub created_at: u64,
}

#[derive(Clone, Debug)]
pub struct StoredReplay {
    pub entry: LeaderboardEntry,
    pub payload: ReplayPayload,
    pub verification: ReplayVerification,
}

/// Thread-safe in-memory store for Phase 1 & local dev testing.
/// TODO(security): Replace with parameterized PostgreSQL (SQLx) + least-privilege DB role + mTLS for K3s production persistence.
#[derive(Default)]
pub struct Store {
    pub users: HashMap<Uuid, UserProfile>,
    /// `(provider, provider_subject)` -> `user_id`
    pub identity_index: HashMap<(String, String), Uuid>,
    pub saves: HashMap<Uuid, CloudSaveRecord>,
    pub oauth_states: HashMap<String, PendingOAuthState>,
    pub exchange_codes: HashMap<String, PendingAuthExchange>,
    pub run_tickets: HashMap<Uuid, RunTicket>,
    pub replays: HashMap<Uuid, StoredReplay>,
    /// Per-IP fixed-window rate limit buckets: `ip -> (window_start, count)`
    pub rate_limits: HashMap<String, (Instant, u32)>,
}

#[derive(Clone)]
pub struct AppState {
    pub config: Arc<AppConfig>,
    pub http: reqwest::Client,
    pub store: Arc<RwLock<Store>>,
}

impl AppState {
    pub fn new(config: AppConfig) -> Self {
        let http = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(10))
            .user_agent("mahjatro-server/0.1")
            .build()
            .expect("reqwest client should initialize");
        Self {
            config: Arc::new(config),
            http,
            store: Arc::new(RwLock::new(Store::default())),
        }
    }

    pub fn issue_jwt(&self, user: &UserProfile) -> Result<String, jsonwebtoken::errors::Error> {
        let now = unix_now_secs();
        let claims = JwtClaims {
            sub: user.id.to_string(),
            name: user.display_name.clone(),
            iat: now,
            exp: now + JWT_TTL_SECS,
        };
        encode(
            &Header::new(Algorithm::HS256),
            &claims,
            &EncodingKey::from_secret(&self.config.jwt_secret),
        )
    }

    pub fn verify_jwt(&self, token: &str) -> Result<Uuid, ()> {
        // Hardcode HS256 to strictly reject alg="none" or algorithm confusion attacks.
        let mut validation = Validation::new(Algorithm::HS256);
        validation.validate_exp = true;
        let data = decode::<JwtClaims>(
            token,
            &DecodingKey::from_secret(&self.config.jwt_secret),
            &validation,
        )
        .map_err(|_| ())?;
        Uuid::parse_str(&data.claims.sub).map_err(|_| ())
    }

    pub fn check_rate_limit(&self, key: &str, max_per_minute: u32) -> bool {
        let mut store = self.store.write().expect("store lock");
        let now = Instant::now();
        let entry = store
            .rate_limits
            .entry(key.to_string())
            .or_insert((now, 0));
        if now.duration_since(entry.0).as_secs() >= 60 {
            *entry = (now, 1);
            true
        } else if entry.1 < max_per_minute {
            entry.1 += 1;
            true
        } else {
            false
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
struct JwtClaims {
    sub: String,
    name: String,
    iat: u64,
    exp: u64,
}

pub fn unix_now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

pub fn random_urlsafe_token(num_bytes: usize) -> String {
    let mut buf = vec![0u8; num_bytes];
    rand::rngs::OsRng.fill_bytes(&mut buf);
    URL_SAFE_NO_PAD.encode(&buf)
}

pub fn pkce_s256_challenge(verifier: &str) -> String {
    let digest = Sha256::digest(verifier.as_bytes());
    URL_SAFE_NO_PAD.encode(digest)
}

/// Validates and sanitizes a public display name (alphanumeric + `-`, `_`, space, 2..=24 chars).
pub fn sanitize_display_name(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    let cleaned: String = trimmed
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | ' '))
        .take(24)
        .collect();
    let final_name = cleaned.trim().to_string();
    if final_name.len() >= 2 {
        Some(final_name)
    } else {
        None
    }
}
