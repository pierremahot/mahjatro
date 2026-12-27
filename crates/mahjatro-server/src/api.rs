use std::time::Instant;

use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::Json;
use rand::RngCore;
use serde::{Deserialize, Serialize};
use tracing::warn;
use uuid::Uuid;

use mahjatro_core::replay::verify_replay_envelope;
use mahjatro_core::{GameMode, ReplayPayload, ReplayVerification, ENGINE_VERSION};

use crate::state::{
    sanitize_display_name, unix_now_secs, AppState, CloudSaveRecord, LeaderboardEntry, RunTicket,
    UserProfile,
};

fn extract_user_id(state: &AppState, headers: &HeaderMap) -> Result<Uuid, (StatusCode, &'static str)> {
    let auth = headers
        .get(axum::http::header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .ok_or((StatusCode::UNAUTHORIZED, "Missing Authorization header"))?;
    let token = auth
        .strip_prefix("Bearer ")
        .ok_or((StatusCode::UNAUTHORIZED, "Invalid Authorization scheme"))?;
    state
        .verify_jwt(token.trim())
        .map_err(|_| (StatusCode::UNAUTHORIZED, "Invalid or expired token"))
}

pub async fn get_me(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<UserProfile>, (StatusCode, &'static str)> {
    let uid = extract_user_id(&state, &headers)?;
    let user = state
        .db
        .get_user(uid)
        .map_err(|err| {
            warn!("SQLite get_user failed: {err}");
            (StatusCode::INTERNAL_SERVER_ERROR, "Storage error")
        })?
        .ok_or((StatusCode::UNAUTHORIZED, "Unknown user"))?;
    Ok(Json(user))
}

#[derive(Deserialize)]
pub struct UpdateSettingsRequest {
    pub display_name: Option<String>,
    pub share_scores: Option<bool>,
}

pub async fn update_me_settings(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<UpdateSettingsRequest>,
) -> Result<Json<UserProfile>, (StatusCode, &'static str)> {
    let uid = extract_user_id(&state, &headers)?;
    let clean_name = match body.display_name {
        Some(raw_name) => Some(
            sanitize_display_name(&raw_name)
                .ok_or((StatusCode::BAD_REQUEST, "Invalid display name (2-24 safe chars)"))?,
        ),
        None => None,
    };
    let user = state
        .db
        .update_user_settings(uid, clean_name.as_deref(), body.share_scores)
        .map_err(|err| {
            warn!("SQLite update_user_settings failed: {err}");
            (StatusCode::INTERNAL_SERVER_ERROR, "Storage error")
        })?
        .ok_or((StatusCode::UNAUTHORIZED, "Unknown user"))?;
    Ok(Json(user))
}

pub async fn get_cloud_save(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Option<CloudSaveRecord>>, (StatusCode, &'static str)> {
    let uid = extract_user_id(&state, &headers)?;
    let rec = state.db.get_cloud_save(uid).map_err(|err| {
        warn!("SQLite get_cloud_save failed: {err}");
        (StatusCode::INTERNAL_SERVER_ERROR, "Storage error")
    })?;
    Ok(Json(rec))
}

#[derive(Deserialize)]
pub struct PutCloudSaveRequest {
    pub meta_payload: String,
    pub active_run_payload: Option<String>,
}

pub async fn put_cloud_save(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<PutCloudSaveRequest>,
) -> Result<Json<CloudSaveRecord>, (StatusCode, &'static str)> {
    let uid = extract_user_id(&state, &headers)?;
    if body.meta_payload.len() > 24 * 1024 {
        return Err((StatusCode::PAYLOAD_TOO_LARGE, "meta_payload too large"));
    }
    if body
        .active_run_payload
        .as_ref()
        .is_some_and(|s| s.len() > 32 * 1024)
    {
        return Err((StatusCode::PAYLOAD_TOO_LARGE, "active_run_payload too large"));
    }
    let rec = state
        .db
        .put_cloud_save(uid, &body.meta_payload, body.active_run_payload.as_deref())
        .map_err(|err| {
            warn!("SQLite put_cloud_save failed: {err}");
            (StatusCode::INTERNAL_SERVER_ERROR, "Storage error")
        })?;
    Ok(Json(rec))
}

#[derive(Deserialize)]
pub struct StartRunRequest {
    pub mode: GameMode,
}

#[derive(Serialize)]
pub struct StartRunResponse {
    pub run_id: Uuid,
    pub seed: u64,
    pub engine_version: u16,
}

pub async fn start_run(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<StartRunRequest>,
) -> Result<Json<StartRunResponse>, (StatusCode, &'static str)> {
    let uid = extract_user_id(&state, &headers)?;
    let run_id = Uuid::new_v4();
    let seed = rand::rngs::OsRng.next_u64();

    let mut store = state.store.write().expect("store lock");
    store.run_tickets.insert(
        run_id,
        RunTicket {
            id: run_id,
            user_id: uid,
            mode: body.mode,
            seed,
            started_at: Instant::now(),
            submitted: false,
        },
    );

    Ok(Json(StartRunResponse {
        run_id,
        seed,
        engine_version: ENGINE_VERSION,
    }))
}

#[derive(Deserialize)]
pub struct SubmitRunRequest {
    pub run_id: Uuid,
    pub replay: ReplayPayload,
}

#[derive(Serialize)]
pub struct SubmitRunResponse {
    pub replay_id: Uuid,
    pub shared_on_leaderboard: bool,
    pub verification: ReplayVerification,
}

pub async fn submit_run(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<SubmitRunRequest>,
) -> Result<Json<SubmitRunResponse>, (StatusCode, String)> {
    let uid = extract_user_id(&state, &headers).map_err(|(c, m)| (c, m.to_string()))?;

    let (expected_seed, server_elapsed_ms, mode) = {
        let mut store = state.store.write().expect("store lock");
        let ticket = store
            .run_tickets
            .get_mut(&body.run_id)
            .ok_or((StatusCode::NOT_FOUND, "Unknown run_id".to_string()))?;
        if ticket.user_id != uid {
            return Err((StatusCode::FORBIDDEN, "Run ticket belongs to another user".to_string()));
        }
        if ticket.submitted {
            return Err((StatusCode::CONFLICT, "Run ticket already submitted".to_string()));
        }
        let elapsed = ticket.started_at.elapsed().as_millis() as u64;
        ticket.submitted = true;
        (ticket.seed, elapsed, ticket.mode.clone())
    };

    let verification = verify_replay_envelope(&body.replay, expected_seed, server_elapsed_ms)
        .map_err(|e| (StatusCode::UNPROCESSABLE_ENTITY, e.to_string()))?;

    let user = state
        .db
        .get_user(uid)
        .map_err(|err| {
            warn!("SQLite get_user failed: {err}");
            (StatusCode::INTERNAL_SERVER_ERROR, "Storage error".to_string())
        })?
        .ok_or((StatusCode::UNAUTHORIZED, "Unknown user".to_string()))?;
    let replay_id = Uuid::new_v4();
    let entry = LeaderboardEntry {
        replay_id,
        user_id: uid,
        display_name: user.display_name,
        mode,
        official_score: verification.official_score,
        official_time_ms: verification.official_time_ms,
        is_purist: verification.is_purist,
        created_at: unix_now_secs(),
    };
    if user.share_scores {
        state
            .db
            .insert_replay(&entry, &body.replay, &verification)
            .map_err(|err| {
                warn!("SQLite insert_replay failed: {err}");
                (StatusCode::INTERNAL_SERVER_ERROR, "Storage error".to_string())
            })?;
    }

    Ok(Json(SubmitRunResponse {
        replay_id,
        shared_on_leaderboard: user.share_scores,
        verification,
    }))
}

pub async fn get_leaderboard(
    State(state): State<AppState>,
) -> Result<Json<Vec<LeaderboardEntry>>, (StatusCode, &'static str)> {
    let entries = state.db.list_leaderboard(50).map_err(|err| {
        warn!("SQLite list_leaderboard failed: {err}");
        (StatusCode::INTERNAL_SERVER_ERROR, "Storage error")
    })?;
    Ok(Json(entries))
}

#[derive(Serialize)]
pub struct PublicReplayResponse {
    pub entry: LeaderboardEntry,
    pub replay: ReplayPayload,
    pub verification: ReplayVerification,
}

pub async fn get_replay(
    State(state): State<AppState>,
    Path(replay_id): Path<Uuid>,
) -> Result<Json<PublicReplayResponse>, (StatusCode, &'static str)> {
    let stored = state
        .db
        .get_public_replay(replay_id)
        .map_err(|err| {
            warn!("SQLite get_public_replay failed: {err}");
            (StatusCode::INTERNAL_SERVER_ERROR, "Storage error")
        })?
        .ok_or((StatusCode::NOT_FOUND, "Replay not found"))?;
    Ok(Json(PublicReplayResponse {
        entry: stored.entry,
        replay: stored.payload,
        verification: stored.verification,
    }))
}
