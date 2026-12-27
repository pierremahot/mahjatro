use std::time::Instant;

use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Redirect, Response};
use axum::Json;
use serde::{Deserialize, Serialize};
use tracing::warn;
use uuid::Uuid;

use crate::state::{
    pkce_s256_challenge, random_urlsafe_token, sanitize_display_name, unix_now_secs, AppState,
    PendingAuthExchange, PendingOAuthState, UserProfile, AUTH_EXCHANGE_TTL_SECS, JWT_TTL_SECS,
    OAUTH_STATE_TTL_SECS,
};

#[derive(Serialize)]
pub struct ProvidersResponse {
    pub providers: Vec<&'static str>,
    pub local_dev: bool,
}

pub async fn list_providers(State(state): State<AppState>) -> Json<ProvidersResponse> {
    Json(ProvidersResponse {
        providers: state.config.enabled_providers(),
        local_dev: state.config.is_local_dev(),
    })
}

pub async fn oauth_login(
    State(state): State<AppState>,
    Path(provider): Path<String>,
) -> Response {
    let provider = provider.to_ascii_lowercase();
    let callback = state.config.callback_url(&provider);
    let oauth_state = random_urlsafe_token(24);
    let verifier = random_urlsafe_token(32);
    let challenge = pkce_s256_challenge(&verifier);

    let auth_url = match provider.as_str() {
        "google" => {
            let Some(cfg) = &state.config.google else {
                return (StatusCode::NOT_FOUND, "Google SSO not configured").into_response();
            };
            format!(
                "https://accounts.google.com/o/oauth2/v2/auth?client_id={}&redirect_uri={}&response_type=code&scope=openid%20email%20profile&state={}&code_challenge={}&code_challenge_method=S256",
                url_encode(&cfg.client_id),
                url_encode(&callback),
                url_encode(&oauth_state),
                url_encode(&challenge),
            )
        }
        "github" => {
            let Some(cfg) = &state.config.github else {
                return (StatusCode::NOT_FOUND, "GitHub SSO not configured").into_response();
            };
            format!(
                "https://github.com/login/oauth/authorize?client_id={}&redirect_uri={}&scope=read:user&state={}",
                url_encode(&cfg.client_id),
                url_encode(&callback),
                url_encode(&oauth_state),
            )
        }
        "discord" => {
            let Some(cfg) = &state.config.discord else {
                return (StatusCode::NOT_FOUND, "Discord SSO not configured").into_response();
            };
            format!(
                "https://discord.com/api/oauth2/authorize?client_id={}&redirect_uri={}&response_type=code&scope=identify&state={}&code_challenge={}&code_challenge_method=S256",
                url_encode(&cfg.client_id),
                url_encode(&callback),
                url_encode(&oauth_state),
                url_encode(&challenge),
            )
        }
        _ => return (StatusCode::BAD_REQUEST, "Unsupported SSO provider").into_response(),
    };

    {
        let mut store = state.store.write().expect("store lock");
        store.oauth_states.retain(|_, v| {
            v.created_at.elapsed().as_secs() < OAUTH_STATE_TTL_SECS
        });
        store.oauth_states.insert(
            oauth_state,
            PendingOAuthState {
                provider,
                code_verifier: verifier,
                created_at: Instant::now(),
            },
        );
    }

    Redirect::temporary(&auth_url).into_response()
}

#[derive(Deserialize)]
pub struct OAuthCallbackQuery {
    pub code: Option<String>,
    pub state: Option<String>,
    pub error: Option<String>,
}

pub async fn oauth_callback(
    State(state): State<AppState>,
    Path(provider): Path<String>,
    Query(query): Query<OAuthCallbackQuery>,
) -> Response {
    let provider = provider.to_ascii_lowercase();
    if query.error.is_some() {
        return Redirect::temporary(&format!(
            "{}#auth_error=access_denied",
            state.config.frontend_redirect_url
        ))
        .into_response();
    }
    let (Some(code), Some(oauth_state)) = (query.code, query.state) else {
        return (StatusCode::BAD_REQUEST, "Missing OAuth code or state").into_response();
    };

    let pending = {
        let mut store = state.store.write().expect("store lock");
        store.oauth_states.remove(&oauth_state)
    };
    let Some(pending) = pending else {
        return (StatusCode::BAD_REQUEST, "Invalid or expired OAuth state").into_response();
    };
    if pending.provider != provider
        || pending.created_at.elapsed().as_secs() >= OAUTH_STATE_TTL_SECS
    {
        return (StatusCode::BAD_REQUEST, "Expired or mismatched OAuth state").into_response();
    }

    let identity = match provider.as_str() {
        "google" => exchange_google(&state, &code, &pending.code_verifier).await,
        "github" => exchange_github(&state, &code).await,
        "discord" => exchange_discord(&state, &code, &pending.code_verifier).await,
        _ => Err("Unsupported provider".to_string()),
    };

    let (subject, suggested_name) = match identity {
        Ok(id) => id,
        Err(err) => {
            warn!(provider = %provider, "OAuth token exchange failed: {err}");
            return Redirect::temporary(&format!(
                "{}#auth_error=oauth_exchange_failed",
                state.config.frontend_redirect_url
            ))
            .into_response();
        }
    };

    let user = upsert_user(&state, &provider, &subject, &suggested_name);
    let exchange_code = random_urlsafe_token(32);
    {
        let mut store = state.store.write().expect("store lock");
        store.exchange_codes.retain(|_, v| {
            v.created_at.elapsed().as_secs() < AUTH_EXCHANGE_TTL_SECS
        });
        store.exchange_codes.insert(
            exchange_code.clone(),
            PendingAuthExchange {
                user_id: user.id,
                created_at: Instant::now(),
            },
        );
    }

    // Pass short-lived one-time code in URL fragment (#) so it is never sent in HTTP requests/logs.
    Redirect::temporary(&format!(
        "{}#auth_code={}",
        state.config.frontend_redirect_url, exchange_code
    ))
    .into_response()
}

#[derive(Deserialize)]
pub struct ExchangeRequest {
    pub auth_code: String,
}

#[derive(Serialize)]
pub struct AuthTokenResponse {
    pub access_token: String,
    pub token_type: &'static str,
    pub expires_in: u64,
    pub user: UserProfile,
}

pub async fn exchange_code(
    State(state): State<AppState>,
    Json(body): Json<ExchangeRequest>,
) -> Result<Json<AuthTokenResponse>, (StatusCode, &'static str)> {
    let pending = {
        let mut store = state.store.write().expect("store lock");
        store.exchange_codes.remove(body.auth_code.trim())
    };
    let Some(pending) = pending else {
        return Err((StatusCode::UNAUTHORIZED, "Invalid or expired auth code"));
    };
    if pending.created_at.elapsed().as_secs() >= AUTH_EXCHANGE_TTL_SECS {
        return Err((StatusCode::UNAUTHORIZED, "Expired auth code"));
    }

    let user = {
        let store = state.store.read().expect("store lock");
        store.users.get(&pending.user_id).cloned()
    }
    .ok_or((StatusCode::UNAUTHORIZED, "Unknown user"))?;

    let token = state
        .issue_jwt(&user)
        .map_err(|_| (StatusCode::INTERNAL_SERVER_ERROR, "Token issuance failed"))?;

    Ok(Json(AuthTokenResponse {
        access_token: token,
        token_type: "Bearer",
        expires_in: JWT_TTL_SECS,
        user,
    }))
}

#[derive(Deserialize)]
pub struct DevLoginRequest {
    pub display_name: Option<String>,
}

/// Localhost-only development login so developers can test the entire online flow
/// before configuring Google/GitHub/Discord OAuth credentials.
pub async fn dev_login(
    State(state): State<AppState>,
    Json(body): Json<DevLoginRequest>,
) -> Result<Json<AuthTokenResponse>, (StatusCode, &'static str)> {
    if !state.config.dev_auth_enabled || !state.config.is_local_dev() {
        return Err((StatusCode::NOT_FOUND, "Dev login is disabled"));
    }
    let name = body
        .display_name
        .as_deref()
        .and_then(sanitize_display_name)
        .unwrap_or_else(|| "DevJoueur".to_string());
    let subject = format!("dev:{}", name.to_ascii_lowercase());
    let user = upsert_user(&state, "dev", &subject, &name);
    let token = state
        .issue_jwt(&user)
        .map_err(|_| (StatusCode::INTERNAL_SERVER_ERROR, "Token issuance failed"))?;

    Ok(Json(AuthTokenResponse {
        access_token: token,
        token_type: "Bearer",
        expires_in: JWT_TTL_SECS,
        user,
    }))
}

fn upsert_user(state: &AppState, provider: &str, subject: &str, suggested_name: &str) -> UserProfile {
    let mut store = state.store.write().expect("store lock");
    let key = (provider.to_string(), subject.to_string());
    if let Some(&uid) = store.identity_index.get(&key) {
        if let Some(u) = store.users.get(&uid) {
            return u.clone();
        }
    }
    let id = Uuid::new_v4();
    let display_name = sanitize_display_name(suggested_name)
        .unwrap_or_else(|| format!("Joueur{}", &id.to_string()[..6]));
    let profile = UserProfile {
        id,
        display_name,
        provider: provider.to_string(),
        share_scores: true,
        created_at: unix_now_secs(),
    };
    store.identity_index.insert(key, id);
    store.users.insert(id, profile.clone());
    profile
}

async fn exchange_google(
    state: &AppState,
    code: &str,
    verifier: &str,
) -> Result<(String, String), String> {
    let cfg = state
        .config
        .google
        .as_ref()
        .ok_or_else(|| "Google not configured".to_string())?;
    let callback = state.config.callback_url("google");

    #[derive(Deserialize)]
    struct TokenResp {
        access_token: String,
    }
    #[derive(Deserialize)]
    struct UserInfo {
        sub: String,
        name: Option<String>,
    }

    let tok: TokenResp = state
        .http
        .post("https://oauth2.googleapis.com/token")
        .form(&[
            ("client_id", cfg.client_id.as_str()),
            ("client_secret", cfg.client_secret.as_str()),
            ("code", code),
            ("code_verifier", verifier),
            ("grant_type", "authorization_code"),
            ("redirect_uri", callback.as_str()),
        ])
        .send()
        .await
        .map_err(|e| e.to_string())?
        .error_for_status()
        .map_err(|e| e.to_string())?
        .json()
        .await
        .map_err(|e| e.to_string())?;

    let info: UserInfo = state
        .http
        .get("https://openidconnect.googleapis.com/v1/userinfo")
        .bearer_auth(&tok.access_token)
        .send()
        .await
        .map_err(|e| e.to_string())?
        .error_for_status()
        .map_err(|e| e.to_string())?
        .json()
        .await
        .map_err(|e| e.to_string())?;

    Ok((info.sub, info.name.unwrap_or_else(|| "JoueurGoogle".to_string())))
}

async fn exchange_github(state: &AppState, code: &str) -> Result<(String, String), String> {
    let cfg = state
        .config
        .github
        .as_ref()
        .ok_or_else(|| "GitHub not configured".to_string())?;
    let callback = state.config.callback_url("github");

    #[derive(Deserialize)]
    struct TokenResp {
        access_token: String,
    }
    #[derive(Deserialize)]
    struct GhUser {
        id: u64,
        login: String,
    }

    let tok: TokenResp = state
        .http
        .post("https://github.com/login/oauth/access_token")
        .header("Accept", "application/json")
        .form(&[
            ("client_id", cfg.client_id.as_str()),
            ("client_secret", cfg.client_secret.as_str()),
            ("code", code),
            ("redirect_uri", callback.as_str()),
        ])
        .send()
        .await
        .map_err(|e| e.to_string())?
        .error_for_status()
        .map_err(|e| e.to_string())?
        .json()
        .await
        .map_err(|e| e.to_string())?;

    let info: GhUser = state
        .http
        .get("https://api.github.com/user")
        .bearer_auth(&tok.access_token)
        .send()
        .await
        .map_err(|e| e.to_string())?
        .error_for_status()
        .map_err(|e| e.to_string())?
        .json()
        .await
        .map_err(|e| e.to_string())?;

    Ok((info.id.to_string(), info.login))
}

async fn exchange_discord(
    state: &AppState,
    code: &str,
    verifier: &str,
) -> Result<(String, String), String> {
    let cfg = state
        .config
        .discord
        .as_ref()
        .ok_or_else(|| "Discord not configured".to_string())?;
    let callback = state.config.callback_url("discord");

    #[derive(Deserialize)]
    struct TokenResp {
        access_token: String,
    }
    #[derive(Deserialize)]
    struct DiscordUser {
        id: String,
        username: String,
        global_name: Option<String>,
    }

    let tok: TokenResp = state
        .http
        .post("https://discord.com/api/oauth2/token")
        .form(&[
            ("client_id", cfg.client_id.as_str()),
            ("client_secret", cfg.client_secret.as_str()),
            ("code", code),
            ("code_verifier", verifier),
            ("grant_type", "authorization_code"),
            ("redirect_uri", callback.as_str()),
        ])
        .send()
        .await
        .map_err(|e| e.to_string())?
        .error_for_status()
        .map_err(|e| e.to_string())?
        .json()
        .await
        .map_err(|e| e.to_string())?;

    let info: DiscordUser = state
        .http
        .get("https://discord.com/api/users/@me")
        .bearer_auth(&tok.access_token)
        .send()
        .await
        .map_err(|e| e.to_string())?
        .error_for_status()
        .map_err(|e| e.to_string())?
        .json()
        .await
        .map_err(|e| e.to_string())?;

    Ok((info.id, info.global_name.unwrap_or(info.username)))
}

fn url_encode(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for b in input.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char);
            }
            _ => {
                out.push('%');
                out.push_str(&format!("{b:02X}"));
            }
        }
    }
    out
}
