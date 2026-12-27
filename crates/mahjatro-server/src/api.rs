use std::time::Instant;

use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::Json;
use rand::RngCore;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use mahjatro_core::replay::verify_replay_envelope;
use mahjatro_core::{GameMode, ReplayPayload, ReplayVerification, ENGINE_VERSION};

use crate::state::{
    sanitize_display_name, unix_now_secs, AppState, CloudSaveRecord, LeaderboardEntry, RunTicket,
    StoredReplay, UserProfile,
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
    let store = state.store.read().expect("store lock");
    let user = store
        .users
        .get(&uid)
        .cloned()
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
    let mut store = state.store.write().expect("store lock");
    let user = store
        .users
        .get_mut(&uid)
        .ok_or((StatusCode::UNAUTHORIZED, "Unknown user"))?;
    if let Some(raw_name) = body.display_name {
        let clean = sanitize_display_name(&raw_name)
            .ok_or((StatusCode::BAD_REQUEST, "Invalid display name (2-24 safe chars)"))?;
        user.display_name = clean;
    }
    if let Some(share) = body.share_scores {
        user.share_scores = share;
    }
    Ok(Json(user.clone()))
}

pub async fn get_cloud_save(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Option<CloudSaveRecord>>, (StatusCode, &'static str)> {
    let uid = extract_user_id(&state, &headers)?;
    let store = state.store.read().expect("store lock");
    Ok(Json(store.saves.get(&uid).cloned()))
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
    let mut store = state.store.write().expect("store lock");
    let next_rev = store.saves.get(&uid).map_or(1, |s| s.revision + 1);
    let rec = CloudSaveRecord {
        revision: next_rev,
        meta_payload: body.meta_payload,
        active_run_payload: body.active_run_payload,
        updated_at: unix_now_secs(),
    };
    store.saves.insert(uid, rec.clone());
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

    let mut store = state.store.write().expect("store lock");
    let user = store
        .users
        .get(&uid)
        .cloned()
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
        store.replays.insert(
            replay_id,
            StoredReplay {
                entry,
                payload: body.replay,
                verification: verification.clone(),
            },
        );
    }

    Ok(Json(SubmitRunResponse {
        replay_id,
        shared_on_leaderboard: user.share_scores,
        verification,
    }))
}

pub async fn get_leaderboard(
    State(state): State<AppState>,
) -> Json<Vec<LeaderboardEntry>> {
    let store = state.store.read().expect("store lock");
    let mut entries: Vec<LeaderboardEntry> = store
        .replays
        .values()
        .filter(|r| {
            store
                .users
                .get(&r.entry.user_id)
                .is_some_and(|u| u.share_scores)
        })
        .map(|r| r.entry.clone())
        .collect();
    entries.sort_by(|a, b| {
        b.official_score
            .cmp(&a.official_score)
            .then_with(|| a.official_time_ms.cmp(&b.official_time_ms))
    });
    entries.truncate(50);
    Json(entries)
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
    let store = state.store.read().expect("store lock");
    let stored = store
        .replays
        .get(&replay_id)
        .ok_or((StatusCode::NOT_FOUND, "Replay not found"))?;
    let shared = store
        .users
        .get(&stored.entry.user_id)
        .is_some_and(|u| u.share_scores);
    if !shared {
        return Err((StatusCode::NOT_FOUND, "Replay not public"));
    }
    Ok(Json(PublicReplayResponse {
        entry: stored.entry.clone(),
        replay: stored.payload.clone(),
        verification: stored.verification.clone(),
    }))
}
