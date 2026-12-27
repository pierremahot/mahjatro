//! Pure, deterministic game logic & replay verification engine shared by
//! the Mahjatro WASM client and the K3s verification backend (`mahjatro-server`).
//!
//! Zero rendering, audio, or platform dependencies.

pub mod replay;
pub mod rng;

pub use replay::{
    AntiCheatFlag, GameMode, ReplayAction, ReplayPayload, ReplayValidationError,
    ReplayVerification, ENGINE_VERSION, REPLAY_FORMAT_VERSION,
};
pub use rng::Rng;
