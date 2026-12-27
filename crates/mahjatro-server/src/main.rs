mod api;
mod auth;
mod config;
mod db;
mod state;

use axum::extract::{DefaultBodyLimit, Request, State};
use axum::http::header::{self, HeaderName, HeaderValue};
use axum::http::{Method, StatusCode};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::Serialize;
use tower_http::cors::CorsLayer;
use tracing::info;

use mahjatro_core::ENGINE_VERSION;

use crate::config::AppConfig;
use crate::state::AppState;

#[derive(Serialize)]
struct HealthResponse {
    status: &'static str,
    engine_version: u16,
    providers: Vec<&'static str>,
    local_dev: bool,
}

async fn health(State(state): State<AppState>) -> Json<HealthResponse> {
    Json(HealthResponse {
        status: "ok",
        engine_version: ENGINE_VERSION,
        providers: state.config.enabled_providers(),
        local_dev: state.config.is_local_dev(),
    })
}

async fn security_headers_and_rate_limit(
    State(state): State<AppState>,
    req: Request,
    next: Next,
) -> Response {
    let path = req.uri().path().to_string();
    let client_key = req
        .headers()
        .get("x-forwarded-for")
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.split(',').next())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("local");

    let limit = if path.starts_with("/auth/") { 20 } else { 90 };
    let bucket_key = if path.starts_with("/auth/") {
        format!("auth:{client_key}")
    } else {
        format!("api:{client_key}")
    };
    if !state.check_rate_limit(&bucket_key, limit) {
        return (StatusCode::TOO_MANY_REQUESTS, "Rate limit exceeded").into_response();
    }

    let mut res = next.run(req).await;
    let headers = res.headers_mut();
    headers.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    headers.insert(header::X_FRAME_OPTIONS, HeaderValue::from_static("DENY"));
    headers.insert(
        header::REFERRER_POLICY,
        HeaderValue::from_static("no-referrer"),
    );
    headers.insert(
        HeaderName::from_static("permissions-policy"),
        HeaderValue::from_static("camera=(), microphone=(), geolocation=()"),
    );
    if path.starts_with("/auth/") || path.starts_with("/api/") {
        headers.insert(
            header::CACHE_CONTROL,
            HeaderValue::from_static("no-store"),
        );
    }
    res
}

pub fn build_router(state: AppState) -> Router {
    let origins: Vec<HeaderValue> = state
        .config
        .allowed_origins
        .iter()
        .filter_map(|o| HeaderValue::from_str(o).ok())
        .collect();

    let cors = CorsLayer::new()
        .allow_origin(origins)
        .allow_methods([Method::GET, Method::POST, Method::OPTIONS])
        .allow_headers([header::AUTHORIZATION, header::CONTENT_TYPE]);

    Router::new()
        .route("/health", get(health))
        .route("/auth/providers", get(auth::list_providers))
        .route("/auth/login/{provider}", get(auth::oauth_login))
        .route("/auth/callback/{provider}", get(auth::oauth_callback))
        .route("/auth/exchange", post(auth::exchange_code))
        .route("/auth/dev-login", post(auth::dev_login))
        .route("/api/me", get(api::get_me))
        .route("/api/me/settings", post(api::update_me_settings))
        .route("/api/cloud-save", get(api::get_cloud_save).post(api::put_cloud_save))
        .route("/api/runs/start", post(api::start_run))
        .route("/api/runs/submit", post(api::submit_run))
        .route("/api/leaderboard", get(api::get_leaderboard))
        .route("/api/replays/{replay_id}", get(api::get_replay))
        .layer(middleware::from_fn_with_state(
            state.clone(),
            security_headers_and_rate_limit,
        ))
        .layer(DefaultBodyLimit::max(64 * 1024))
        .layer(cors)
        .with_state(state)
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "mahjatro_server=info".into()),
        )
        .init();

    let config = match AppConfig::from_env() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("Configuration error: {e}");
            std::process::exit(1);
        }
    };

    let bind_addr = config.bind_addr;
    let providers = config.enabled_providers();
    let public_url = config.public_api_url.clone();
    let db_path = config.database_path.clone();
    let state = match AppState::new(config) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("Startup error: {e}");
            std::process::exit(1);
        }
    };
    let app = build_router(state);

    let listener = tokio::net::TcpListener::bind(bind_addr)
        .await
        .expect("failed to bind TCP listener");

    info!(
        %bind_addr,
        %public_url,
        %db_path,
        ?providers,
        "mahjatro-server listening"
    );

    axum::serve(listener, app)
        .await
        .expect("server exited with error");
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::Request as HttpRequest;
    use tower::ServiceExt;

    fn test_state() -> AppState {
        AppState::new(AppConfig {
            bind_addr: "127.0.0.1:8081".parse().unwrap(),
            database_path: ":memory:".to_string(),
            public_api_url: "http://127.0.0.1:8081".to_string(),
            frontend_redirect_url: "http://127.0.0.1:8080/".to_string(),
            allowed_origins: vec!["http://127.0.0.1:8080".to_string()],
            jwt_secret: b"0123456789abcdef0123456789abcdef".to_vec(),
            google: None,
            github: None,
            discord: None,
            dev_auth_enabled: true,
        })
        .expect("in-memory sqlite test state")
    }

    #[tokio::test]
    async fn health_and_dev_login_and_verified_run_flow() {
        let app = build_router(test_state());

        let res = app
            .clone()
            .oneshot(HttpRequest::builder().uri("/health").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        assert_eq!(
            res.headers().get(header::X_CONTENT_TYPE_OPTIONS).unwrap(),
            "nosniff"
        );
        assert_eq!(res.headers().get(header::X_FRAME_OPTIONS).unwrap(), "DENY");

        // 1. Local dev login
        let login_res = app
            .clone()
            .oneshot(
                HttpRequest::builder()
                    .method("POST")
                    .uri("/auth/dev-login")
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(r#"{"display_name":"TestLocal"}"#))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(login_res.status(), StatusCode::OK);
        let bytes = axum::body::to_bytes(login_res.into_body(), 16 * 1024)
            .await
            .unwrap();
        let auth_json: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        let token = auth_json["access_token"].as_str().unwrap().to_string();

        // 2. Start run ticket
        let start_res = app
            .clone()
            .oneshot(
                HttpRequest::builder()
                    .method("POST")
                    .uri("/api/runs/start")
                    .header(header::AUTHORIZATION, format!("Bearer {token}"))
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(r#"{"mode":{"type":"classic_preset","preset_id":0}}"#))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(start_res.status(), StatusCode::OK);
        let start_bytes = axum::body::to_bytes(start_res.into_body(), 16 * 1024)
            .await
            .unwrap();
        let start_json: serde_json::Value = serde_json::from_slice(&start_bytes).unwrap();
        let run_id = start_json["run_id"].as_str().unwrap();
        let seed = start_json["seed"].as_u64().unwrap();

        // 3. Submit valid replay
        let submit_body = serde_json::json!({
            "run_id": run_id,
            "replay": {
                "format_version": 1,
                "engine_version": ENGINE_VERSION,
                "seed": seed,
                "mode": { "type": "classic_preset", "preset_id": 0 },
                "actions": [
                    { "kind": "match_pair", "dt_ms": 400, "tile_a": 0, "tile_b": 1 },
                    { "kind": "match_pair", "dt_ms": 450, "tile_a": 2, "tile_b": 3 }
                ]
            }
        });
        let submit_res = app
            .clone()
            .oneshot(
                HttpRequest::builder()
                    .method("POST")
                    .uri("/api/runs/submit")
                    .header(header::AUTHORIZATION, format!("Bearer {token}"))
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(submit_body.to_string()))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(submit_res.status(), StatusCode::OK);

        // 4. Leaderboard should now contain 1 entry
        let lb_res = app
            .oneshot(
                HttpRequest::builder()
                    .uri("/api/leaderboard")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(lb_res.status(), StatusCode::OK);
        let lb_bytes = axum::body::to_bytes(lb_res.into_body(), 16 * 1024)
            .await
            .unwrap();
        let lb_json: serde_json::Value = serde_json::from_slice(&lb_bytes).unwrap();
        assert_eq!(lb_json.as_array().unwrap().len(), 1);
        assert_eq!(lb_json[0]["display_name"], "TestLocal");
    }

    #[tokio::test]
    async fn unauthenticated_requests_are_rejected() {
        let app = build_router(test_state());
        let res = app
            .oneshot(HttpRequest::builder().uri("/api/me").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::UNAUTHORIZED);
    }
}
