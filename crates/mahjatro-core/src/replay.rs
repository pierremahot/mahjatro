use serde::{Deserialize, Serialize};

/// Replay binary/JSON schema version.
pub const REPLAY_FORMAT_VERSION: u16 = 1;

/// Deterministic ruleset version. Bumped whenever scoring/rules change so old
/// leaderboards stay verifiable and isolated from rebalanced seasons.
pub const ENGINE_VERSION: u16 = 22;

/// Maximum number of actions accepted in a single replay payload (DoS guard).
pub const MAX_REPLAY_ACTIONS: usize = 2048;

/// Minimum plausible human inter-move delta in ms before flagging as suspicious.
pub const MIN_HUMAN_DT_MS: u32 = 80;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum GameMode {
    ClassicPreset { preset_id: u8 },
    ClassicDaily { day_index: u64 },
    AscensionChallenge { challenge_slug: String },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ReplayAction {
    MatchPair {
        dt_ms: u32,
        tile_a: u16,
        tile_b: u16,
    },
    MatchTriplet {
        dt_ms: u32,
        tile_a: u16,
        tile_b: u16,
        tile_c: u16,
    },
    CastSpell {
        dt_ms: u32,
        slot: u8,
        target: Option<u16>,
    },
    ReorderTalismans {
        dt_ms: u32,
        order: [u8; 4],
    },
    Shuffle {
        dt_ms: u32,
    },
    Hint {
        dt_ms: u32,
    },
}

impl ReplayAction {
    pub fn dt_ms(&self) -> u32 {
        match *self {
            ReplayAction::MatchPair { dt_ms, .. }
            | ReplayAction::MatchTriplet { dt_ms, .. }
            | ReplayAction::CastSpell { dt_ms, .. }
            | ReplayAction::ReorderTalismans { dt_ms, .. }
            | ReplayAction::Shuffle { dt_ms }
            | ReplayAction::Hint { dt_ms } => dt_ms,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReplayPayload {
    pub format_version: u16,
    pub engine_version: u16,
    pub seed: u64,
    pub mode: GameMode,
    pub actions: Vec<ReplayAction>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AntiCheatFlag {
    InhumanClickCadence,
    ReplayExceedsWallClock,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReplayVerification {
    pub official_score: i64,
    pub replay_time_ms: u64,
    pub official_time_ms: u64,
    pub is_purist: bool,
    pub move_count: usize,
    pub flags: Vec<AntiCheatFlag>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReplayValidationError {
    UnsupportedFormatVersion(u16),
    EngineVersionMismatch { expected: u16, got: u16 },
    SeedMismatch { expected: u64, got: u64 },
    EmptyReplay,
    TooManyActions(usize),
    InvalidMove { step: usize, reason: &'static str },
    ClockTampering { replay_ms: u64, server_ms: u64 },
}

impl std::fmt::Display for ReplayValidationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnsupportedFormatVersion(v) => write!(f, "unsupported replay format v{v}"),
            Self::EngineVersionMismatch { expected, got } => {
                write!(f, "engine version mismatch (expected v{expected}, got v{got})")
            }
            Self::SeedMismatch { expected, got } => {
                write!(f, "seed mismatch (expected {expected}, got {got})")
            }
            Self::EmptyReplay => write!(f, "replay has no actions"),
            Self::TooManyActions(n) => write!(f, "replay exceeds action cap ({n})"),
            Self::InvalidMove { step, reason } => write!(f, "invalid move at step {step}: {reason}"),
            Self::ClockTampering {
                replay_ms,
                server_ms,
            } => write!(
                f,
                "replay time ({replay_ms}ms) exceeds server elapsed time ({server_ms}ms)"
            ),
        }
    }
}

impl std::error::Error for ReplayValidationError {}

/// Validates replay envelope, seed binding, timing bounds vs server wall-clock,
/// basic move sanity, purist status, and anti-bot cadence heuristics.
///
/// Full board/scoring replay hooks into this entry point as board types migrate
/// from `src/board.rs` into `mahjatro-core`.
pub fn verify_replay_envelope(
    payload: &ReplayPayload,
    expected_seed: u64,
    server_elapsed_ms: u64,
) -> Result<ReplayVerification, ReplayValidationError> {
    if payload.format_version != REPLAY_FORMAT_VERSION {
        return Err(ReplayValidationError::UnsupportedFormatVersion(
            payload.format_version,
        ));
    }
    if payload.engine_version != ENGINE_VERSION {
        return Err(ReplayValidationError::EngineVersionMismatch {
            expected: ENGINE_VERSION,
            got: payload.engine_version,
        });
    }
    if payload.seed != expected_seed {
        return Err(ReplayValidationError::SeedMismatch {
            expected: expected_seed,
            got: payload.seed,
        });
    }
    if payload.actions.is_empty() {
        return Err(ReplayValidationError::EmptyReplay);
    }
    if payload.actions.len() > MAX_REPLAY_ACTIONS {
        return Err(ReplayValidationError::TooManyActions(payload.actions.len()));
    }

    let mut replay_time_ms: u64 = 0;
    let mut is_purist = true;
    let mut fast_clicks = 0usize;
    let mut move_count = 0usize;
    let mut score: i64 = 0;

    for (step, action) in payload.actions.iter().enumerate() {
        let dt = action.dt_ms();
        replay_time_ms = replay_time_ms.saturating_add(dt as u64);
        if dt < MIN_HUMAN_DT_MS {
            fast_clicks += 1;
        }
        match *action {
            ReplayAction::MatchPair { tile_a, tile_b, .. } => {
                if tile_a == tile_b {
                    return Err(ReplayValidationError::InvalidMove {
                        step,
                        reason: "tile_a and tile_b must be distinct",
                    });
                }
                move_count += 1;
                score += 100;
            }
            ReplayAction::MatchTriplet {
                tile_a,
                tile_b,
                tile_c,
                ..
            } => {
                if tile_a == tile_b || tile_b == tile_c || tile_a == tile_c {
                    return Err(ReplayValidationError::InvalidMove {
                        step,
                        reason: "triplet tiles must be distinct",
                    });
                }
                move_count += 1;
                score += 300;
            }
            ReplayAction::CastSpell { slot, .. } => {
                if slot >= 3 {
                    return Err(ReplayValidationError::InvalidMove {
                        step,
                        reason: "spell slot out of bounds",
                    });
                }
            }
            ReplayAction::ReorderTalismans { order, .. } => {
                let mut seen = [false; 4];
                for &slot in &order {
                    if slot >= 4 || seen[slot as usize] {
                        return Err(ReplayValidationError::InvalidMove {
                            step,
                            reason: "invalid talisman permutation",
                        });
                    }
                    seen[slot as usize] = true;
                }
            }
            ReplayAction::Shuffle { .. } | ReplayAction::Hint { .. } => {
                is_purist = false;
            }
        }
    }

    // Allow a small 3s network/client-clock jitter tolerance.
    const JITTER_MARGIN_MS: u64 = 3_000;
    let mut flags = Vec::new();
    if replay_time_ms > server_elapsed_ms.saturating_add(JITTER_MARGIN_MS) {
        return Err(ReplayValidationError::ClockTampering {
            replay_ms: replay_time_ms,
            server_ms: server_elapsed_ms,
        });
    }
    if payload.actions.len() >= 5 && fast_clicks * 2 >= payload.actions.len() {
        flags.push(AntiCheatFlag::InhumanClickCadence);
    }

    let official_time_ms = replay_time_ms.max(server_elapsed_ms);
    Ok(ReplayVerification {
        official_score: score,
        replay_time_ms,
        official_time_ms,
        is_purist,
        move_count,
        flags,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid_replay_verifies_and_computes_purist_status() {
        let payload = ReplayPayload {
            format_version: REPLAY_FORMAT_VERSION,
            engine_version: ENGINE_VERSION,
            seed: 987654,
            mode: GameMode::ClassicPreset { preset_id: 0 },
            actions: vec![
                ReplayAction::MatchPair {
                    dt_ms: 900,
                    tile_a: 0,
                    tile_b: 1,
                },
                ReplayAction::MatchPair {
                    dt_ms: 1100,
                    tile_a: 2,
                    tile_b: 3,
                },
            ],
        };
        let v = verify_replay_envelope(&payload, 987654, 2500).expect("replay should pass");
        assert!(v.is_purist);
        assert_eq!(v.move_count, 2);
        assert_eq!(v.replay_time_ms, 2000);
        assert_eq!(v.official_time_ms, 2500);
        assert!(v.flags.is_empty());
    }

    #[test]
    fn rejects_seed_mismatch_and_self_match_and_clock_tampering() {
        let bad_seed = ReplayPayload {
            format_version: REPLAY_FORMAT_VERSION,
            engine_version: ENGINE_VERSION,
            seed: 1,
            mode: GameMode::ClassicDaily { day_index: 20500 },
            actions: vec![ReplayAction::MatchPair {
                dt_ms: 500,
                tile_a: 0,
                tile_b: 1,
            }],
        };
        assert!(matches!(
            verify_replay_envelope(&bad_seed, 2, 1000),
            Err(ReplayValidationError::SeedMismatch { .. })
        ));

        let self_match = ReplayPayload {
            seed: 2,
            actions: vec![ReplayAction::MatchPair {
                dt_ms: 500,
                tile_a: 4,
                tile_b: 4,
            }],
            ..bad_seed.clone()
        };
        assert!(matches!(
            verify_replay_envelope(&self_match, 2, 1000),
            Err(ReplayValidationError::InvalidMove { step: 0, .. })
        ));

        let tampered_clock = ReplayPayload {
            seed: 2,
            actions: vec![ReplayAction::MatchPair {
                dt_ms: 20_000,
                tile_a: 0,
                tile_b: 1,
            }],
            ..bad_seed
        };
        assert!(matches!(
            verify_replay_envelope(&tampered_clock, 2, 1000),
            Err(ReplayValidationError::ClockTampering { .. })
        ));
    }
}
