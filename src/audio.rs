#[cfg(any(target_arch = "wasm32", feature = "native-audio"))]
use macroquad::audio::{load_sound_from_bytes, play_sound, stop_sound, PlaySoundParams, Sound};
#[cfg(any(target_arch = "wasm32", feature = "native-audio"))]
use std::f32::consts::TAU;

#[cfg(any(target_arch = "wasm32", feature = "native-audio"))]
const SAMPLE_RATE: u32 = 44_100;
#[cfg(any(target_arch = "wasm32", feature = "native-audio"))]
const MUSIC_SAMPLE_RATE: u32 = 22_050;

/// GTA-style background music radio selector.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum RadioStation {
    #[default]
    Off,
    JardinKoto,
    PluieLofi,
    TempleMystique,
    FeverBalatro,
    NuitSakura,
}

impl RadioStation {
    pub fn label(self) -> &'static str {
        match self {
            RadioStation::Off => "Off",
            RadioStation::JardinKoto => "Jardin Koto",
            RadioStation::PluieLofi => "Pluie Lo-Fi",
            RadioStation::TempleMystique => "Temple Zen",
            RadioStation::FeverBalatro => "Fever Zen",
            RadioStation::NuitSakura => "Nuit Sakura",
        }
    }

    pub fn next(self) -> Self {
        match self {
            RadioStation::Off => RadioStation::JardinKoto,
            RadioStation::JardinKoto => RadioStation::PluieLofi,
            RadioStation::PluieLofi => RadioStation::TempleMystique,
            RadioStation::TempleMystique => RadioStation::FeverBalatro,
            RadioStation::FeverBalatro => RadioStation::NuitSakura,
            RadioStation::NuitSakura => RadioStation::Off,
        }
    }

    #[cfg(any(target_arch = "wasm32", feature = "native-audio"))]
    pub fn track_index(self) -> Option<usize> {
        match self {
            RadioStation::Off => None,
            RadioStation::JardinKoto => Some(0),
            RadioStation::PluieLofi => Some(1),
            RadioStation::TempleMystique => Some(2),
            RadioStation::FeverBalatro => Some(3),
            RadioStation::NuitSakura => Some(4),
        }
    }
}

/// Procedural zen audio bank synthesized directly into PCM WAV buffers in memory.
/// Enabled automatically on WebAssembly (WebAudio) and optionally on native via `--features native-audio`.
#[cfg(any(target_arch = "wasm32", feature = "native-audio"))]
pub struct SoundBank {
    pub enabled: bool,
    pub radio: RadioStation,
    tile_select: Option<Sound>,
    tile_clack: Option<Sound>,
    combo_notes: Vec<Option<Sound>>,
    score_ticks: Vec<Option<Sound>>,
    step_ping_base: Vec<Option<Sound>>,
    step_ping_xmult: Vec<Option<Sound>>,
    tier_sfx: Vec<Option<Sound>>,
    boss_phase2: Option<Sound>,
    big_score: Option<Sound>,
    gong_win: Option<Sound>,
    shuffle: Option<Sound>,
    ui_click: Option<Sound>,
    shop_buy: Option<Sound>,
    error_thud: Option<Sound>,
    glass_shatter: Option<Sound>,
    blast_boom: Option<Sound>,
    sequence_complete: Option<Sound>,
    radio_tracks: Vec<Option<Sound>>,
}

#[cfg(not(any(target_arch = "wasm32", feature = "native-audio")))]
pub struct SoundBank {
    pub enabled: bool,
    pub radio: RadioStation,
}

#[cfg(not(any(target_arch = "wasm32", feature = "native-audio")))]
impl SoundBank {
    pub async fn init() -> Self {
        Self {
            enabled: true,
            radio: RadioStation::Off,
        }
    }
    pub fn set_radio(&mut self, station: RadioStation) {
        self.radio = station;
    }
    pub fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }
    pub fn play_select(&self) {}
    pub fn play_pair_classic(&self) {}
    pub fn play_pair_combo(&self, _mult: i32) {}
    pub fn play_score_tick(&self, _step: usize) {}
    pub fn play_step_ping(&self, _step: usize, _is_xmult: bool) {}
    pub fn play_score_tier(&self, _tier_idx: usize) {}
    pub fn play_boss_phase2(&self) {}
    pub fn play_big_score(&self) {}
    pub fn play_gong(&self) {}
    pub fn play_shuffle(&self) {}
    pub fn play_ui_click(&self) {}
    pub fn play_shop_buy(&self) {}
    pub fn play_error(&self) {}
    pub fn play_glass_shatter(&self) {}
    pub fn play_blast(&self) {}
    pub fn play_sequence_complete(&self) {}
}

#[cfg(any(target_arch = "wasm32", feature = "native-audio"))]
impl SoundBank {
    pub async fn init() -> Self {
        let tile_select = load_wav(synth_tile_select()).await;
        let tile_clack = load_wav(synth_tile_clack()).await;

        // D Major Pentatonic ascending scale for Balatro-style combo pitch escalation:
        // D5, E5, F#5, A5, B5, D6, E6, F#6
        let freqs = [587.33, 659.25, 739.99, 880.00, 987.77, 1174.66, 1318.51, 1479.98];
        let mut combo_notes = Vec::with_capacity(freqs.len());
        for &f in &freqs {
            combo_notes.push(load_wav(synth_zen_pluck(f)).await);
        }

        // 14 crisp wooden/marimba ticks ascending from 580 Hz to 2150 Hz for hysterical tallying
        let mut score_ticks = Vec::with_capacity(14);
        for i in 0..14 {
            let ratio = i as f32 / 13.0;
            let f = 580.0 * (2150.0f32 / 580.0f32).powf(ratio);
            score_ticks.push(load_wav(synth_score_tick(f, ratio)).await);
        }

        // 10 ascending crisp pings for Mode Lent +Base/+Mult step-by-step calculation
        let step_base_freqs = [
            523.25, 587.33, 659.25, 739.99, 880.00, 987.77, 1046.50, 1174.66, 1318.51, 1479.98,
        ];
        let mut step_ping_base = Vec::with_capacity(step_base_freqs.len());
        for &f in &step_base_freqs {
            step_ping_base.push(load_wav(synth_step_ping_base(f)).await);
        }

        // 6 ascending resonant power-chord stings for xMult steps
        let step_x_freqs = [440.00, 523.25, 587.33, 659.25, 783.99, 880.00];
        let mut step_ping_xmult = Vec::with_capacity(step_x_freqs.len());
        for &f in &step_x_freqs {
            step_ping_xmult.push(load_wav(synth_step_ping_xmult(f)).await);
        }

        // 6 distinct unlockable Score-Tier SFX (Etincelle Bambou -> Eclipse Cosmique)
        let tier_sfx = vec![
            load_wav(synth_tier_etincelle_bambou()).await,
            load_wav(synth_tier_flamme_or()).await,
            load_wav(synth_tier_tonnerre_jade()).await,
            load_wav(synth_tier_fureur_dragon()).await,
            load_wav(synth_tier_supernova_celeste()).await,
            load_wav(synth_tier_eclipse_cosmique()).await,
        ];
        let boss_phase2 = load_wav(synth_boss_phase2()).await;

        let big_score = load_wav(synth_big_score_fanfare()).await;
        let gong_win = load_wav(synth_temple_gong()).await;
        let shuffle = load_wav(synth_shuffle()).await;
        let ui_click = load_wav(synth_ui_click()).await;
        let shop_buy = load_wav(synth_shop_buy()).await;
        let error_thud = load_wav(synth_error_thud()).await;
        let glass_shatter = load_wav(synth_glass_shatter()).await;
        let blast_boom = load_wav(synth_blast_boom()).await;
        let sequence_complete = load_wav(synth_sequence_complete()).await;

        let radio_tracks = vec![
            load_music_wav(synth_radio_jardin_koto()).await,
            load_music_wav(synth_radio_pluie_lofi()).await,
            load_music_wav(synth_radio_temple_mystique()).await,
            load_music_wav(synth_radio_fever_balatro()).await,
            load_music_wav(synth_radio_nuit_sakura()).await,
        ];

        Self {
            enabled: true,
            radio: RadioStation::Off,
            tile_select,
            tile_clack,
            combo_notes,
            score_ticks,
            step_ping_base,
            step_ping_xmult,
            tier_sfx,
            boss_phase2,
            big_score,
            gong_win,
            shuffle,
            ui_click,
            shop_buy,
            error_thud,
            glass_shatter,
            blast_boom,
            sequence_complete,
            radio_tracks,
        }
    }

    pub fn set_radio(&mut self, station: RadioStation) {
        // Stop any currently playing station
        for s in self.radio_tracks.iter().flatten() {
            stop_sound(s);
        }
        self.radio = station;
        if self.enabled {
            if let Some(idx) = station.track_index() {
                if let Some(Some(s)) = self.radio_tracks.get(idx) {
                    play_sound(
                        s,
                        PlaySoundParams {
                            looped: true,
                            volume: 0.28,
                        },
                    );
                }
            }
        }
    }

    pub fn set_enabled(&mut self, enabled: bool) {
        if self.enabled == enabled {
            return;
        }
        self.enabled = enabled;
        if !enabled {
            for s in self.radio_tracks.iter().flatten() {
                stop_sound(s);
            }
        } else if let Some(idx) = self.radio.track_index() {
            if let Some(Some(s)) = self.radio_tracks.get(idx) {
                play_sound(
                    s,
                    PlaySoundParams {
                        looped: true,
                        volume: 0.28,
                    },
                );
            }
        }
    }

    fn play(&self, sound: &Option<Sound>, volume: f32) {
        if !self.enabled {
            return;
        }
        if let Some(s) = sound {
            play_sound(
                s,
                PlaySoundParams {
                    looped: false,
                    volume,
                },
            );
        }
    }

    pub fn play_select(&self) {
        self.play(&self.tile_select, 0.45);
    }

    pub fn play_pair_classic(&self) {
        self.play(&self.tile_clack, 0.58);
        if let Some(note) = self.combo_notes.first() {
            self.play(note, 0.25);
        }
    }

    /// Plays tactile tile clack + ascending pentatonic note scaled by combo multiplier.
    pub fn play_pair_combo(&self, mult: i32) {
        self.play(&self.tile_clack, 0.58);
        let idx = ((mult.max(1) - 1) as usize).min(self.combo_notes.len().saturating_sub(1));
        if let Some(note) = self.combo_notes.get(idx) {
            let vol = (0.34 + (idx as f32) * 0.035).min(0.62);
            self.play(note, vol);
        }
    }

    pub fn play_score_tick(&self, step: usize) {
        if self.score_ticks.is_empty() {
            return;
        }
        let idx = step.min(self.score_ticks.len() - 1);
        let vol = (0.34 + (idx as f32) * 0.022).min(0.62);
        self.play(&self.score_ticks[idx], vol);
    }

    pub fn play_step_ping(&self, step: usize, is_xmult: bool) {
        if is_xmult {
            if self.step_ping_xmult.is_empty() {
                return;
            }
            let idx = step.min(self.step_ping_xmult.len() - 1);
            let vol = (0.48 + (idx as f32) * 0.03).min(0.68);
            self.play(&self.step_ping_xmult[idx], vol);
        } else {
            if self.step_ping_base.is_empty() {
                return;
            }
            let idx = step.min(self.step_ping_base.len() - 1);
            let vol = (0.38 + (idx as f32) * 0.022).min(0.58);
            self.play(&self.step_ping_base[idx], vol);
        }
    }

    pub fn play_score_tier(&self, tier_idx: usize) {
        if let Some(sfx) = self.tier_sfx.get(tier_idx.min(self.tier_sfx.len().saturating_sub(1))) {
            let vol = (0.52 + tier_idx as f32 * 0.045).min(0.76);
            self.play(sfx, vol);
        }
    }

    pub fn play_boss_phase2(&self) {
        self.play(&self.boss_phase2, 0.72);
    }

    pub fn play_big_score(&self) {
        self.play(&self.big_score, 0.65);
    }

    pub fn play_gong(&self) {
        self.play(&self.gong_win, 0.68);
    }

    pub fn play_shuffle(&self) {
        self.play(&self.shuffle, 0.50);
    }

    pub fn play_ui_click(&self) {
        self.play(&self.ui_click, 0.35);
    }

    pub fn play_shop_buy(&self) {
        self.play(&self.shop_buy, 0.52);
    }

    pub fn play_error(&self) {
        self.play(&self.error_thud, 0.42);
    }

    pub fn play_glass_shatter(&self) {
        self.play(&self.glass_shatter, 0.58);
    }

    pub fn play_blast(&self) {
        self.play(&self.blast_boom, 0.62);
    }

    pub fn play_sequence_complete(&self) {
        self.play(&self.sequence_complete, 0.64);
    }
}

#[cfg(any(target_arch = "wasm32", feature = "native-audio"))]
async fn load_wav(samples: Vec<f32>) -> Option<Sound> {
    let wav = encode_wav_mono_16(&samples, SAMPLE_RATE);
    load_sound_from_bytes(&wav).await.ok()
}

#[cfg(any(target_arch = "wasm32", feature = "native-audio"))]
async fn load_music_wav(samples: Vec<f32>) -> Option<Sound> {
    let wav = encode_wav_mono_16(&samples, MUSIC_SAMPLE_RATE);
    load_sound_from_bytes(&wav).await.ok()
}

#[cfg(any(target_arch = "wasm32", feature = "native-audio"))]
fn apply_warm_delay(buf: &mut [f32], delay_ms: f32, feedback: f32, mix: f32) {
    let n = buf.len();
    if n == 0 {
        return;
    }
    let d = ((MUSIC_SAMPLE_RATE as f32 * delay_ms * 0.001).round() as usize).clamp(1, n - 1);
    let mut wet = vec![0.0f32; n];
    // Run two circular passes so echoes wrap seamlessly across loop boundaries.
    let mut lp = 0.0f32;
    for _pass in 0..2 {
        for i in 0..n {
            let prev = (i + n - d) % n;
            let tap = buf[prev] + wet[prev] * feedback;
            lp = lp * 0.52 + tap * 0.48;
            wet[i] = lp;
        }
    }
    for i in 0..n {
        buf[i] = buf[i] * (1.0 - mix * 0.35) + wet[i] * mix;
    }
}

#[cfg(any(target_arch = "wasm32", feature = "native-audio"))]
fn normalize_and_softclip(buf: &mut [f32], gain: f32, ceiling: f32) {
    let mut peak = 0.001f32;
    for &s in buf.iter() {
        let a = s.abs();
        if a > peak {
            peak = a;
        }
    }
    let norm = (gain / peak).min(2.2);
    for s in buf.iter_mut() {
        *s = (*s * norm).tanh() * ceiling;
    }
}

#[cfg(any(target_arch = "wasm32", feature = "native-audio"))]
fn add_music_pluck(out: &mut [f32], start_s: f32, freq: f32, dur_s: f32, amp: f32, decay: f32, seed: u32) {
    let n = out.len();
    let start = (start_s * MUSIC_SAMPLE_RATE as f32) as usize;
    let len = (dur_s * MUSIC_SAMPLE_RATE as f32) as usize;
    let mut rng = seed;
    for i in 0..len {
        let t = i as f32 / MUSIC_SAMPLE_RATE as f32;
        let attack = (t / 0.006).min(1.0);
        let transient = noise_sample(&mut rng) * (-t * 280.0).exp() * 0.14;
        let body = (TAU * freq * t).sin() * (-t * decay).exp() * 0.66
            + (TAU * freq * 2.0 * t).sin() * (-t * (decay * 1.85)).exp() * 0.24
            + (TAU * freq * 3.0 * t).sin() * (-t * (decay * 2.8)).exp() * 0.10;
        out[(start + i) % n] += (body + transient) * attack * amp;
    }
}

#[cfg(any(target_arch = "wasm32", feature = "native-audio"))]
fn add_flute_note(out: &mut [f32], start_s: f32, freq: f32, dur_s: f32, amp: f32, seed: u32) {
    let n = out.len();
    let start = (start_s * MUSIC_SAMPLE_RATE as f32) as usize;
    let len = (dur_s * MUSIC_SAMPLE_RATE as f32) as usize;
    let mut rng = seed;
    let mut lp = 0.0f32;
    let mut phase = 0.0f32;
    for i in 0..len {
        let t = i as f32 / MUSIC_SAMPLE_RATE as f32;
        let u = t / dur_s;
        let env = (t / 0.09).min(1.0) * ((dur_s - t).max(0.0) / 0.22).min(1.0);
        let vib = 1.0 + 0.0065 * (TAU * 5.2 * t).sin() * u.min(0.6);
        phase += TAU * freq * vib / MUSIC_SAMPLE_RATE as f32;
        let breath_raw = noise_sample(&mut rng);
        lp = lp * 0.86 + breath_raw * 0.14;
        let tone = phase.sin() * 0.72 + (phase * 2.0).sin() * 0.16 + lp * 0.24;
        out[(start + i) % n] += tone * env * amp;
    }
}

#[cfg(any(target_arch = "wasm32", feature = "native-audio"))]
fn add_kick(out: &mut [f32], start_s: f32, amp: f32, f_start: f32, f_end: f32) {
    let n = out.len();
    let start = (start_s * MUSIC_SAMPLE_RATE as f32) as usize;
    let len = (0.22 * MUSIC_SAMPLE_RATE as f32) as usize;
    let mut phase = 0.0f32;
    for i in 0..len {
        let t = i as f32 / MUSIC_SAMPLE_RATE as f32;
        let f = f_end + (f_start - f_end) * (-t * 28.0).exp();
        phase += TAU * f / MUSIC_SAMPLE_RATE as f32;
        let env = (t / 0.003).min(1.0) * (-t * 14.0).exp();
        out[(start + i) % n] += phase.sin() * env * amp;
    }
}

#[cfg(any(target_arch = "wasm32", feature = "native-audio"))]
fn add_snare(out: &mut [f32], start_s: f32, amp: f32, soft: bool, seed: u32) {
    let n = out.len();
    let start = (start_s * MUSIC_SAMPLE_RATE as f32) as usize;
    let len = (0.16 * MUSIC_SAMPLE_RATE as f32) as usize;
    let mut rng = seed;
    let mut lp = 0.0f32;
    for i in 0..len {
        let t = i as f32 / MUSIC_SAMPLE_RATE as f32;
        let raw = noise_sample(&mut rng);
        lp = if soft {
            lp * 0.72 + raw * 0.28
        } else {
            lp * 0.35 + raw * 0.65
        };
        let env = (-t * if soft { 24.0 } else { 32.0 }).exp();
        let body = (TAU * 185.0 * t).sin() * (-t * 42.0).exp() * 0.28;
        out[(start + i) % n] += (lp * 0.72 + body) * env * amp;
    }
}

#[cfg(any(target_arch = "wasm32", feature = "native-audio"))]
fn add_hat(out: &mut [f32], start_s: f32, amp: f32, seed: u32) {
    let n = out.len();
    let start = (start_s * MUSIC_SAMPLE_RATE as f32) as usize;
    let len = (0.045 * MUSIC_SAMPLE_RATE as f32) as usize;
    let mut rng = seed;
    let mut prev = 0.0f32;
    for i in 0..len {
        let t = i as f32 / MUSIC_SAMPLE_RATE as f32;
        let raw = noise_sample(&mut rng);
        let hp = raw - prev * 0.85;
        prev = raw;
        out[(start + i) % n] += hp * (-t * 88.0).exp() * amp;
    }
}

#[cfg(any(target_arch = "wasm32", feature = "native-audio"))]
fn synth_radio_jardin_koto() -> Vec<f32> {
    // 12.8s seamless A-B composition in D major pentatonic with koto, shakuhachi flute, drone & bamboo clack
    let dur = 12.8f32;
    let n = (MUSIC_SAMPLE_RATE as f32 * dur) as usize;
    let mut out = vec![0.0; n];
    let scale = [
        293.66, 329.63, 369.99, 440.00, 493.88, 587.33, 659.25, 739.99, 880.00,
    ];

    // Warm harmonic drone (D3 + A3 + subtle E4 swell across A/B)
    for (i, slot) in out.iter_mut().enumerate() {
        let t = i as f32 / MUSIC_SAMPLE_RATE as f32;
        let swell = 0.68 + 0.32 * (TAU * t / dur).sin();
        let root = if t < 6.4 { 146.83 } else { 123.47 }; // D3 -> B2 modal shift in B section
        let fifth = if t < 6.4 { 220.0 } else { 185.0 };
        *slot += ((TAU * root * t).sin() * 0.14
            + (TAU * fifth * t).sin() * 0.09
            + (TAU * (root * 2.0) * t).sin() * 0.04)
            * swell;
    }

    // Phrase A (0.0 .. 6.4) + Phrase B (6.4 .. 12.8)
    let koto_a: [(f32, usize, f32); 14] = [
        (0.0, 0, 0.42), (0.4, 3, 0.32), (0.8, 5, 0.38), (1.2, 4, 0.24), (1.6, 4, 0.34),
        (2.0, 2, 0.36), (2.4, 3, 0.30), (3.2, 1, 0.40), (3.6, 4, 0.30), (4.0, 6, 0.38),
        (4.4, 5, 0.26), (4.8, 5, 0.34), (5.2, 3, 0.28), (5.6, 2, 0.36),
    ];
    let koto_b: [(f32, usize, f32); 14] = [
        (6.4, 4, 0.40), (6.8, 6, 0.32), (7.2, 8, 0.36), (7.6, 7, 0.26), (8.0, 5, 0.36),
        (8.4, 4, 0.30), (8.8, 3, 0.34), (9.6, 2, 0.38), (10.0, 5, 0.32), (10.4, 7, 0.36),
        (10.8, 6, 0.28), (11.2, 5, 0.36), (11.6, 3, 0.30), (12.0, 0, 0.42),
    ];
    for (idx, &(st, note_i, amp)) in koto_a.iter().chain(koto_b.iter()).enumerate() {
        add_music_pluck(&mut out, st, scale[note_i], 1.15, amp, 3.6, 0x1010 + idx as u32 * 97);
    }

    // Airy shakuhachi counter-melody
    let flute: [(f32, f32, f32, f32); 6] = [
        (1.6, 587.33, 1.5, 0.16),
        (4.0, 659.25, 1.8, 0.15),
        (6.8, 739.99, 1.5, 0.17),
        (8.4, 587.33, 1.4, 0.15),
        (10.0, 493.88, 1.2, 0.14),
        (11.4, 440.00, 1.3, 0.15),
    ];
    for (idx, &(st, f, d, amp)) in flute.iter().enumerate() {
        add_flute_note(&mut out, st, f, d, amp, 0x2200 + idx as u32 * 131);
    }

    // Gentle wooden bamboo clack (shishi-odoshi) accent
    for (idx, &st) in [3.0f32, 9.4f32].iter().enumerate() {
        let start = (st * MUSIC_SAMPLE_RATE as f32) as usize;
        for i in 0..(MUSIC_SAMPLE_RATE as usize / 6) {
            let t = i as f32 / MUSIC_SAMPLE_RATE as f32;
            let clack = (TAU * 520.0 * t).sin() * (-t * 42.0).exp() * 0.18
                + (TAU * 1080.0 * t).sin() * (-t * 68.0).exp() * 0.10;
            out[(start + i + idx * 12) % n] += clack;
        }
    }

    apply_warm_delay(&mut out, 380.0, 0.36, 0.28);
    normalize_and_softclip(&mut out, 0.90, 0.78);
    out
}

#[cfg(any(target_arch = "wasm32", feature = "native-audio"))]
fn synth_radio_pluie_lofi() -> Vec<f32> {
    // 12.8s 8-bar lo-fi jazz Rhodes with soft rain, walking sub-bass & chill boom-bap drums
    let dur = 12.8f32;
    let n = (MUSIC_SAMPLE_RATE as f32 * dur) as usize;
    let mut out = vec![0.0; n];
    let mut rng = 0x71A1_40F1u32;
    let mut lp = 0.0f32;
    let mut lp2 = 0.0f32;

    // 8 bars x 1.6s: Dm9 -> G13 -> Cmaj9 -> A7 -> Bm7 -> E9 -> Am9 -> D13
    let chords: [[f32; 4]; 8] = [
        [146.83, 220.00, 261.63, 329.63],
        [196.00, 246.94, 329.63, 349.23],
        [130.81, 196.00, 246.94, 293.66],
        [110.00, 164.81, 196.00, 277.18],
        [123.47, 185.00, 220.00, 293.66],
        [164.81, 207.65, 246.94, 293.66],
        [110.00, 164.81, 196.00, 246.94],
        [146.83, 185.00, 246.94, 261.63],
    ];
    let bass_roots = [73.42, 98.00, 65.41, 55.00, 61.74, 82.41, 55.00, 73.42];

    for (i, slot) in out.iter_mut().enumerate() {
        let t = i as f32 / MUSIC_SAMPLE_RATE as f32;
        // Soft rain (two-stage low-pass) + subtle vinyl dust crackle
        let raw = noise_sample(&mut rng);
        lp = lp * 0.88 + raw * 0.12;
        lp2 = lp2 * 0.78 + lp * 0.22;
        let vinyl = if noise_sample(&mut rng) > 0.9992 { 0.09 } else { 0.0 };
        let rain = lp2 * 0.22 + vinyl;

        let bar = ((t / 1.6) as usize) % 8;
        let local_t = t % 1.6;
        let env = (local_t / 0.045).min(1.0) * (-local_t * 1.10).exp();
        let trem = 0.82 + 0.18 * (TAU * 3.1 * t).sin();
        let ch = chords[bar];
        let rhodes = ((TAU * ch[0] * t).sin()
            + (TAU * ch[1] * t).sin() * 0.92
            + (TAU * ch[2] * t).sin() * 0.80
            + (TAU * ch[3] * t).sin() * 0.65
            + (TAU * ch[1] * 2.0 * t).sin() * (-local_t * 4.5).exp() * 0.22)
            * 0.12
            * env
            * trem;

        // Round sub-bass
        let bf = if local_t < 1.2 { bass_roots[bar] } else { bass_roots[bar] * 1.25 };
        let b_env = ((local_t % 1.2) / 0.025).min(1.0) * (-(local_t % 1.2) * 2.2).exp();
        let bass = (TAU * bf * t).sin() * 0.22 * b_env;

        *slot = rain + rhodes + bass;
    }

    // Soft boom-bap groove across 8 bars (0.4s per beat, 32 beats)
    for beat in 0..32usize {
        let bt = beat as f32 * 0.4;
        let in_bar = beat % 4;
        if in_bar == 0 {
            add_kick(&mut out, bt, 0.24, 118.0, 48.0);
        }
        if in_bar == 2 {
            add_snare(&mut out, bt, 0.12, true, 0x3300 + beat as u32 * 31);
            add_kick(&mut out, bt + 0.22, 0.13, 110.0, 48.0);
        }
        add_hat(&mut out, bt, 0.045, 0x4400 + beat as u32 * 17);
        add_hat(&mut out, bt + 0.21, 0.032, 0x4900 + beat as u32 * 19);
    }

    // Delicate mellow melody sprinkles
    let mel: [(f32, f32, f32); 8] = [
        (0.8, 523.25, 0.16), (2.4, 587.33, 0.15), (4.0, 493.88, 0.16), (5.6, 440.00, 0.15),
        (7.2, 587.33, 0.16), (8.8, 493.88, 0.15), (10.4, 440.00, 0.16), (12.0, 392.00, 0.15),
    ];
    for (idx, &(st, f, amp)) in mel.iter().enumerate() {
        add_music_pluck(&mut out, st, f, 0.9, amp, 4.2, 0x5500 + idx as u32 * 41);
    }

    apply_warm_delay(&mut out, 300.0, 0.30, 0.18);
    normalize_and_softclip(&mut out, 0.90, 0.76);
    out
}

#[cfg(any(target_arch = "wasm32", feature = "native-audio"))]
fn synth_radio_temple_mystique() -> Vec<f32> {
    // 16.0s deep meditative singing-bowl soundscape + low flute + spaced temple bells
    let dur = 16.0f32;
    let n = (MUSIC_SAMPLE_RATE as f32 * dur) as usize;
    let mut out = vec![0.0; n];

    for (i, slot) in out.iter_mut().enumerate() {
        let t = i as f32 / MUSIC_SAMPLE_RATE as f32;
        let lfo1 = 0.72 + 0.28 * (TAU * t / dur).sin();
        let lfo2 = 0.65 + 0.35 * (TAU * t / (dur * 0.5)).cos();
        let bowl = (TAU * 98.0 * t).sin() * 0.24
            + (TAU * 98.45 * t).sin() * 0.10 * lfo1
            + (TAU * 147.0 * t).sin() * 0.14 * lfo2
            + (TAU * 196.35 * t).sin() * 0.09 * lfo1
            + (TAU * 294.2 * t).sin() * 0.04 * (0.5 + 0.5 * (TAU * t / 4.0).sin());
        *slot += bowl;
    }

    // Slow haunting pentatonic bass flute phrases
    let flute: [(f32, f32, f32, f32); 5] = [
        (1.0, 293.66, 2.8, 0.18),
        (4.6, 392.00, 2.4, 0.16),
        (7.8, 349.23, 2.6, 0.17),
        (11.0, 293.66, 2.2, 0.15),
        (13.4, 261.63, 2.2, 0.14),
    ];
    for (idx, &(st, f, d, amp)) in flute.iter().enumerate() {
        add_flute_note(&mut out, st, f, d, amp, 0x6100 + idx as u32 * 83);
    }

    // Four resonant temple bells with harmonic partials
    let bells = [(0.6f32, 587.33f32), (4.6, 783.99), (8.6, 659.25), (12.6, 523.25)];
    for &(start_s, f) in &bells {
        let start = (start_s * MUSIC_SAMPLE_RATE as f32) as usize;
        let len = (MUSIC_SAMPLE_RATE as f32 * 3.8) as usize;
        for i in 0..len {
            let t = i as f32 / MUSIC_SAMPLE_RATE as f32;
            let s = ((TAU * f * t).sin() * (-t * 1.15).exp() * 0.22
                + (TAU * (f * 2.02) * t).sin() * (-t * 1.8).exp() * 0.10
                + (TAU * (f * 2.71) * t).sin() * (-t * 2.5).exp() * 0.06)
                * (t / 0.012).min(1.0);
            out[(start + i) % n] += s;
        }
    }

    apply_warm_delay(&mut out, 620.0, 0.44, 0.30);
    normalize_and_softclip(&mut out, 0.88, 0.78);
    out
}

#[cfg(any(target_arch = "wasm32", feature = "native-audio"))]
fn synth_radio_fever_balatro() -> Vec<f32> {
    // 12.8s upbeat funky A/B groove (64 steps @ 0.2s): walking bass, organ stabs, syncopated lead & drums
    let dur = 12.8f32;
    let n = (MUSIC_SAMPLE_RATE as f32 * dur) as usize;
    let mut out = vec![0.0; n];
    let step_s = 0.2f32;
    let steps = 64usize;

    let bass_a = [
        146.83, 146.83, 174.61, 196.00, 146.83, 130.81, 110.00, 130.81,
    ];
    let bass_b = [
        164.81, 164.81, 196.00, 220.00, 174.61, 146.83, 130.81, 146.83,
    ];
    let lead_a = [
        293.66, 0.0, 349.23, 440.0, 0.0, 392.0, 349.23, 329.63,
        293.66, 0.0, 440.0, 523.25, 0.0, 493.88, 440.0, 392.0,
    ];
    let lead_b = [
        523.25, 0.0, 587.33, 659.25, 0.0, 587.33, 523.25, 440.0,
        493.88, 0.0, 440.0, 392.0, 349.23, 0.0, 329.63, 293.66,
    ];
    let organ_chords: [[f32; 3]; 4] = [
        [293.66, 349.23, 440.00], // Dm
        [261.63, 329.63, 392.00], // C
        [220.00, 261.63, 329.63], // Am
        [233.08, 293.66, 349.23], // Bb
    ];

    for st in 0..steps {
        let st_t = st as f32 * step_s;
        let is_b = st >= 32;
        let start = (st_t * MUSIC_SAMPLE_RATE as f32) as usize;

        // Walking bass on even steps
        if st % 2 == 0 {
            let bf = if is_b {
                bass_b[(st / 4) % bass_b.len()]
            } else {
                bass_a[(st / 4) % bass_a.len()]
            };
            let len = (step_s * 1.45 * MUSIC_SAMPLE_RATE as f32) as usize;
            for i in 0..len {
                let t = i as f32 / MUSIC_SAMPLE_RATE as f32;
                let s = ((TAU * bf * t).sin() * 0.78 + (TAU * bf * 2.0 * t).sin() * 0.22)
                    * (-t * 8.5).exp()
                    * 0.28
                    * (t / 0.004).min(1.0);
                out[(start + i) % n] += s;
            }
        }

        // Electric organ chord stabs on offbeats
        if st % 4 == 2 {
            let ch = organ_chords[(st / 8) % organ_chords.len()];
            let len = (step_s * 1.1 * MUSIC_SAMPLE_RATE as f32) as usize;
            for i in 0..len {
                let t = i as f32 / MUSIC_SAMPLE_RATE as f32;
                let env = (t / 0.006).min(1.0) * (-t * 10.0).exp();
                let s = ((TAU * ch[0] * t).sin()
                    + (TAU * ch[1] * t).sin()
                    + (TAU * ch[2] * t).sin())
                    * 0.075
                    * env;
                out[(start + i) % n] += s;
            }
        }

        // Playful syncopated lead with octave sparkle in B section
        let lf = if is_b {
            lead_b[st % lead_b.len()]
        } else {
            lead_a[st % lead_a.len()]
        };
        if lf > 0.0 {
            let len = (step_s * 1.55 * MUSIC_SAMPLE_RATE as f32) as usize;
            for i in 0..len {
                let t = i as f32 / MUSIC_SAMPLE_RATE as f32;
                let vib = 1.0 + 0.005 * (TAU * 6.5 * t).sin();
                let s = ((TAU * lf * vib * t).sin() * (-t * 8.0).exp() * 0.22
                    + (TAU * lf * 2.0 * vib * t).sin() * (-t * 14.0).exp() * if is_b { 0.11 } else { 0.06 })
                    * (t / 0.003).min(1.0);
                out[(start + i) % n] += s;
            }
        }

        // Punchy drums
        if st % 4 == 0 {
            add_kick(&mut out, st_t, 0.26, 138.0, 52.0);
        }
        if st % 4 == 2 {
            add_snare(&mut out, st_t, 0.14, false, 0x7700 + st as u32 * 23);
        }
        add_hat(&mut out, st_t, if st % 2 == 0 { 0.055 } else { 0.032 }, 0x8800 + st as u32 * 13);
    }

    apply_warm_delay(&mut out, 200.0, 0.26, 0.16);
    normalize_and_softclip(&mut out, 0.92, 0.78);
    out
}

#[cfg(any(target_arch = "wasm32", feature = "native-audio"))]
fn synth_radio_nuit_sakura() -> Vec<f32> {
    // 12.8s nocturnal zen waltz (felt piano arpeggios, silky pad & high celesta sparkles)
    let dur = 12.8f32;
    let n = (MUSIC_SAMPLE_RATE as f32 * dur) as usize;
    let mut out = vec![0.0; n];

    // 8 bars x 1.6s: Am9 -> Fmaj7 -> Cmaj9 -> G6 -> Dm9 -> Am7 -> Fmaj7 -> E7sus4
    let arps: [[f32; 4]; 8] = [
        [220.00, 261.63, 329.63, 493.88],
        [174.61, 220.00, 261.63, 329.63],
        [130.81, 196.00, 246.94, 293.66],
        [196.00, 246.94, 293.66, 329.63],
        [146.83, 220.00, 261.63, 329.63],
        [220.00, 261.63, 329.63, 392.00],
        [174.61, 220.00, 261.63, 329.63],
        [164.81, 220.00, 246.94, 293.66],
    ];
    let sparkles = [659.25, 783.99, 880.00, 987.77, 1046.50, 783.99, 659.25, 587.33];

    // Silky harmonic night pad
    for (i, slot) in out.iter_mut().enumerate() {
        let t = i as f32 / MUSIC_SAMPLE_RATE as f32;
        let bar = ((t / 1.6) as usize) % 8;
        let local_t = t % 1.6;
        let swell = (local_t / 0.28).min(1.0) * ((1.6 - local_t).max(0.0) / 0.35).min(1.0);
        let ch = arps[bar];
        *slot += ((TAU * (ch[0] * 0.5) * t).sin() * 0.14
            + (TAU * ch[1] * t).sin() * 0.06
            + (TAU * ch[2] * t).sin() * 0.05)
            * (0.55 + 0.45 * swell);
    }

    for bar in 0..8usize {
        let ch = arps[bar];
        let base_t = bar as f32 * 1.6;
        // Felt piano arpeggio across bar
        for (step, &f) in ch.iter().enumerate() {
            add_music_pluck(
                &mut out,
                base_t + step as f32 * 0.38,
                f,
                1.45,
                0.28,
                2.8,
                0x9100 + bar as u32 * 41 + step as u32,
            );
        }
        // High celesta / sakura bell sparkle on beat 3
        let sf = sparkles[bar];
        add_music_pluck(
            &mut out,
            base_t + 0.95,
            sf,
            1.2,
            0.14,
            3.8,
            0x9500 + bar as u32 * 53,
        );
    }

    apply_warm_delay(&mut out, 460.0, 0.42, 0.34);
    normalize_and_softclip(&mut out, 0.88, 0.76);
    out
}

/// Deterministic white-noise generator for realistic percussive transients.
#[cfg(any(target_arch = "wasm32", feature = "native-audio"))]
fn noise_sample(seed: &mut u32) -> f32 {
    *seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
    let bits = (*seed >> 8) as f32 / ((1u32 << 24) as f32);
    bits * 2.0 - 1.0
}

#[cfg(any(target_arch = "wasm32", feature = "native-audio"))]
fn synth_tile_select() -> Vec<f32> {
    let dur = 0.055;
    let n = (SAMPLE_RATE as f32 * dur) as usize;
    let mut out = Vec::with_capacity(n);
    let mut rng = 0x1234_5678u32;
    for i in 0..n {
        let t = i as f32 / SAMPLE_RATE as f32;
        let click = noise_sample(&mut rng) * (-t * 420.0).exp() * 0.45;
        let wood = (TAU * 790.0 * t).sin() * (-t * 68.0).exp() * 0.55
            + (TAU * 1640.0 * t).sin() * (-t * 115.0).exp() * 0.25;
        let attack = (t / 0.0015).min(1.0);
        out.push(((click + wood) * attack).tanh() * 0.85);
    }
    out
}

#[cfg(any(target_arch = "wasm32", feature = "native-audio"))]
fn synth_tile_clack() -> Vec<f32> {
    let dur = 0.115;
    let n = (SAMPLE_RATE as f32 * dur) as usize;
    let mut out = vec![0.0; n];
    let mut rng = 0xDEAD_BEEFu32;

    // Two porcelain impacts slightly offset (0ms and 19ms) for authentic double-tile clack
    let hits = [(0.0f32, 0.85f32, 1180.0f32), (0.019f32, 1.0f32, 1340.0f32)];
    for (offset, amp, base_f) in hits {
        let start = (offset * SAMPLE_RATE as f32) as usize;
        for (i, slot) in out.iter_mut().enumerate().skip(start) {
            let t = (i - start) as f32 / SAMPLE_RATE as f32;
            let attack = (t / 0.0012).min(1.0);
            let transient = noise_sample(&mut rng) * (-t * 360.0).exp() * 0.55;
            let body = (TAU * base_f * t).sin() * (-t * 58.0).exp() * 0.55
                + (TAU * (base_f * 1.94) * t).sin() * (-t * 92.0).exp() * 0.30
                + (TAU * (base_f * 3.12) * t).sin() * (-t * 150.0).exp() * 0.15;
            *slot += (transient + body) * attack * amp;
        }
    }

    for s in &mut out {
        *s = (*s * 0.9).tanh() * 0.9;
    }
    out
}

#[cfg(any(target_arch = "wasm32", feature = "native-audio"))]
fn synth_zen_pluck(freq: f32) -> Vec<f32> {
    let dur = 0.42;
    let n = (SAMPLE_RATE as f32 * dur) as usize;
    let mut out = Vec::with_capacity(n);
    let mut rng = (freq as u32).wrapping_mul(2654435761);
    for i in 0..n {
        let t = i as f32 / SAMPLE_RATE as f32;
        let attack = (t / 0.004).min(1.0);
        let pluck_noise = noise_sample(&mut rng) * (-t * 280.0).exp() * 0.12;
        let fund = (TAU * freq * t).sin() * (-t * 6.8).exp() * 0.72;
        let h2 = (TAU * freq * 2.0 * t).sin() * (-t * 11.5).exp() * 0.28;
        let h3 = (TAU * freq * 3.0 * t).sin() * (-t * 19.0).exp() * 0.12;
        let shimmer = 1.0 + 0.05 * (TAU * 5.2 * t).sin();
        let val = ((fund + h2 + h3) * shimmer + pluck_noise) * attack;
        out.push(val.tanh() * 0.85);
    }
    out
}

#[cfg(any(target_arch = "wasm32", feature = "native-audio"))]
fn synth_score_tick(freq: f32, brightness: f32) -> Vec<f32> {
    let dur = 0.024;
    let n = (SAMPLE_RATE as f32 * dur) as usize;
    let mut out = Vec::with_capacity(n);
    let mut rng = (freq as u32).wrapping_mul(1_103_515_245);
    for i in 0..n {
        let t = i as f32 / SAMPLE_RATE as f32;
        let attack = (t / 0.001).min(1.0);
        let snap = noise_sample(&mut rng) * (-t * 540.0).exp() * (0.24 + brightness * 0.14);
        let wood = (TAU * freq * t).sin() * (-t * 150.0).exp() * 0.62
            + (TAU * (freq * 2.02) * t).sin() * (-t * 240.0).exp() * (0.20 + brightness * 0.20)
            + (TAU * (freq * 3.01) * t).sin() * (-t * 320.0).exp() * (brightness * 0.16);
        out.push(((snap + wood) * attack).tanh() * 0.88);
    }
    out
}

#[cfg(any(target_arch = "wasm32", feature = "native-audio"))]
fn synth_big_score_fanfare() -> Vec<f32> {
    let dur = 0.65;
    let n = (SAMPLE_RATE as f32 * dur) as usize;
    let mut out = vec![0.0; n];
    // Sparkling ascending golden chord arpeggio (D5, F#5, A5, D6, F#6)
    let notes = [
        (0.00f32, 587.33f32),
        (0.055, 739.99),
        (0.11, 880.00),
        (0.165, 1174.66),
        (0.22, 1479.98),
    ];
    for (offset, f) in notes {
        let start = (offset * SAMPLE_RATE as f32) as usize;
        for (i, slot) in out.iter_mut().enumerate().skip(start) {
            let t = (i - start) as f32 / SAMPLE_RATE as f32;
            let attack = (t / 0.003).min(1.0);
            let s = ((TAU * f * t).sin() * (-t * 5.8).exp() * 0.50
                + (TAU * f * 2.0 * t).sin() * (-t * 10.5).exp() * 0.22)
                * attack;
            *slot += s;
        }
    }
    for s in &mut out {
        *s = (*s * 0.85).tanh() * 0.9;
    }
    out
}

#[cfg(any(target_arch = "wasm32", feature = "native-audio"))]
fn synth_temple_gong() -> Vec<f32> {
    let dur = 2.4;
    let n = (SAMPLE_RATE as f32 * dur) as usize;
    let mut out = Vec::with_capacity(n);
    let mut rng = 0x5A17_900Du32;

    // Warm resonant bronze partials (slightly inharmonic for authentic temple gong character)
    let partials: [(f32, f32, f32); 7] = [
        (110.0, 0.60, 1.25),
        (164.5, 0.36, 1.55),
        (223.8, 0.28, 1.90),
        (336.0, 0.22, 2.45),
        (451.2, 0.16, 3.10),
        (615.0, 0.10, 4.20),
        (828.0, 0.06, 5.80),
    ];

    for i in 0..n {
        let t = i as f32 / SAMPLE_RATE as f32;
        // Soft padded mallet swell
        let swell = (t / 0.028).min(1.0);
        let mallet = (TAU * 72.0 * t).sin() * (-t * 28.0).exp() * 0.35
            + noise_sample(&mut rng) * (-t * 85.0).exp() * 0.12;

        // Slow metallic shimmer modulation
        let shimmer = 0.84 + 0.16 * (TAU * 2.4 * t).sin();

        let mut bronze = 0.0;
        for &(f, amp, decay) in &partials {
            bronze += (TAU * f * t).sin() * (-t * decay).exp() * amp;
        }
        // Subtle harmonic bloom around 0.12s
        let bloom = 1.0 + 0.22 * (-(t - 0.14).powi(2) / 0.015).exp();

        let fade_out = if t > dur - 0.15 {
            ((dur - t) / 0.15).clamp(0.0, 1.0)
        } else {
            1.0
        };

        let sample = ((bronze * shimmer * bloom) * swell + mallet) * fade_out;
        out.push((sample * 0.85).tanh() * 0.92);
    }
    out
}

#[cfg(any(target_arch = "wasm32", feature = "native-audio"))]
fn synth_shuffle() -> Vec<f32> {
    let dur = 0.28;
    let n = (SAMPLE_RATE as f32 * dur) as usize;
    let mut out = vec![0.0; n];
    let mut rng = 0xCAFE_BABEu32;
    for k in 0..6 {
        let start = ((k as f32) * 0.036 * SAMPLE_RATE as f32) as usize;
        let f = 920.0 + (k as f32) * 95.0;
        for (i, slot) in out.iter_mut().enumerate().skip(start) {
            let t = (i - start) as f32 / SAMPLE_RATE as f32;
            if t > 0.06 {
                break;
            }
            let click = noise_sample(&mut rng) * (-t * 340.0).exp() * 0.32;
            let tone = (TAU * f * t).sin() * (-t * 75.0).exp() * 0.36;
            *slot += click + tone;
        }
    }
    for s in &mut out {
        *s = s.tanh() * 0.85;
    }
    out
}

#[cfg(any(target_arch = "wasm32", feature = "native-audio"))]
fn synth_ui_click() -> Vec<f32> {
    let dur = 0.036;
    let n = (SAMPLE_RATE as f32 * dur) as usize;
    let mut out = Vec::with_capacity(n);
    let mut rng = 0x00C0_FFEEu32;
    for i in 0..n {
        let t = i as f32 / SAMPLE_RATE as f32;
        let attack = (t / 0.001).min(1.0);
        let s = (TAU * 560.0 * t).sin() * (-t * 110.0).exp() * 0.55
            + noise_sample(&mut rng) * (-t * 480.0).exp() * 0.25;
        out.push((s * attack).tanh() * 0.8);
    }
    out
}

#[cfg(any(target_arch = "wasm32", feature = "native-audio"))]
fn synth_shop_buy() -> Vec<f32> {
    let dur = 0.45;
    let n = (SAMPLE_RATE as f32 * dur) as usize;
    let mut out = vec![0.0; n];
    let notes = [(0.0f32, 880.0f32), (0.085f32, 1318.51f32)];
    for (offset, f) in notes {
        let start = (offset * SAMPLE_RATE as f32) as usize;
        for (i, slot) in out.iter_mut().enumerate().skip(start) {
            let t = (i - start) as f32 / SAMPLE_RATE as f32;
            let attack = (t / 0.003).min(1.0);
            let s = ((TAU * f * t).sin() * (-t * 7.5).exp() * 0.65
                + (TAU * f * 2.0 * t).sin() * (-t * 14.0).exp() * 0.25)
                * attack;
            *slot += s;
        }
    }
    for s in &mut out {
        *s = s.tanh() * 0.85;
    }
    out
}

#[cfg(any(target_arch = "wasm32", feature = "native-audio"))]
fn synth_error_thud() -> Vec<f32> {
    let dur = 0.13;
    let n = (SAMPLE_RATE as f32 * dur) as usize;
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let t = i as f32 / SAMPLE_RATE as f32;
        let f = 210.0 - 80.0 * (t / dur);
        let s = (TAU * f * t).sin() * (-t * 24.0).exp() * 0.7;
        out.push(s.tanh() * 0.8);
    }
    out
}

#[cfg(any(target_arch = "wasm32", feature = "native-audio"))]
fn synth_step_ping_base(freq: f32) -> Vec<f32> {
    let dur = 0.14;
    let n = (SAMPLE_RATE as f32 * dur) as usize;
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let t = i as f32 / SAMPLE_RATE as f32;
        let atk = (t / 0.0025).min(1.0);
        let s = (TAU * freq * t).sin() * (-t * 24.0).exp() * 0.68
            + (TAU * freq * 2.0 * t).sin() * (-t * 42.0).exp() * 0.24
            + (TAU * freq * 3.0 * t).sin() * (-t * 68.0).exp() * 0.10;
        out.push((s * atk).tanh() * 0.82);
    }
    out
}

#[cfg(any(target_arch = "wasm32", feature = "native-audio"))]
fn synth_step_ping_xmult(root: f32) -> Vec<f32> {
    let dur = 0.28;
    let n = (SAMPLE_RATE as f32 * dur) as usize;
    let mut out = Vec::with_capacity(n);
    let freqs = [root, root * 1.498, root * 2.0];
    for i in 0..n {
        let t = i as f32 / SAMPLE_RATE as f32;
        let atk = (t / 0.004).min(1.0);
        let mut s = 0.0f32;
        for (idx, &f) in freqs.iter().enumerate() {
            let amp = if idx == 0 { 0.45 } else { 0.30 };
            s += (TAU * f * t).sin() * (-t * (10.0 + idx as f32 * 4.0)).exp() * amp
                + (TAU * f * 2.0 * t).sin() * (-t * 22.0).exp() * (amp * 0.25);
        }
        out.push((s * atk).tanh() * 0.88);
    }
    out
}

#[cfg(any(target_arch = "wasm32", feature = "native-audio"))]
fn synth_tier_etincelle_bambou() -> Vec<f32> {
    // Bright double bamboo woodblock chime
    let dur = 0.26;
    let n = (SAMPLE_RATE as f32 * dur) as usize;
    let mut out = vec![0.0; n];
    for (off, f) in [(0.0f32, 880.0f32), (0.065, 1174.66)] {
        let start = (off * SAMPLE_RATE as f32) as usize;
        for (i, slot) in out.iter_mut().enumerate().skip(start) {
            let t = (i - start) as f32 / SAMPLE_RATE as f32;
            let atk = (t / 0.002).min(1.0);
            *slot += ((TAU * f * t).sin() * (-t * 24.0).exp() * 0.65
                + (TAU * f * 2.7 * t).sin() * (-t * 58.0).exp() * 0.28)
                * atk;
        }
    }
    for s in &mut out {
        *s = s.tanh() * 0.85;
    }
    out
}

#[cfg(any(target_arch = "wasm32", feature = "native-audio"))]
fn synth_tier_flamme_or() -> Vec<f32> {
    // Warm bronze bell + golden shimmer harmonics
    let dur = 0.65;
    let n = (SAMPLE_RATE as f32 * dur) as usize;
    let mut out = vec![0.0; n];
    for (off, f, amp) in [(0.0f32, 587.33f32, 0.55f32), (0.05, 880.0, 0.42), (0.11, 1318.51, 0.36)] {
        let start = (off * SAMPLE_RATE as f32) as usize;
        for (i, slot) in out.iter_mut().enumerate().skip(start) {
            let t = (i - start) as f32 / SAMPLE_RATE as f32;
            let atk = (t / 0.004).min(1.0);
            *slot += ((TAU * f * t).sin() * (-t * 5.2).exp()
                + (TAU * f * 2.02 * t).sin() * (-t * 10.5).exp() * 0.35
                + (TAU * f * 3.01 * t).sin() * (-t * 18.0).exp() * 0.16)
                * atk
                * amp;
        }
    }
    for s in &mut out {
        *s = s.tanh() * 0.88;
    }
    out
}

#[cfg(any(target_arch = "wasm32", feature = "native-audio"))]
fn synth_tier_tonnerre_jade() -> Vec<f32> {
    // Deep taiko drum hit + electric crackle + jade fifth chord
    let dur = 0.82;
    let n = (SAMPLE_RATE as f32 * dur) as usize;
    let mut out = vec![0.0; n];
    let mut rng = 0x7A1E_5501u32;
    let mut phase = 0.0f32;
    for (i, slot) in out.iter_mut().enumerate() {
        let t = i as f32 / SAMPLE_RATE as f32;
        let f = 68.0 + 135.0 * (-t * 22.0).exp();
        phase += TAU * f / SAMPLE_RATE as f32;
        let taiko = phase.sin() * (-t * 6.0).exp() * 0.72;
        let crackle = noise_sample(&mut rng) * (-t * 36.0).exp() * 0.32;
        let chord = ((TAU * 369.99 * t).sin() * 0.25 + (TAU * 554.37 * t).sin() * 0.22)
            * (-t * 4.5).exp()
            * (t / 0.02).min(1.0);
        *slot = (taiko + crackle + chord).tanh() * 0.90;
    }
    out
}

#[cfg(any(target_arch = "wasm32", feature = "native-audio"))]
fn synth_tier_fureur_dragon() -> Vec<f32> {
    // Rapid 5-note ascending guzheng arpeggio + brassy gong accent
    let dur = 1.05;
    let n = (SAMPLE_RATE as f32 * dur) as usize;
    let mut out = vec![0.0; n];
    let notes = [587.33f32, 739.99, 880.0, 1174.66, 1479.98];
    for (idx, &f) in notes.iter().enumerate() {
        let start = ((idx as f32 * 0.055) * SAMPLE_RATE as f32) as usize;
        for (i, slot) in out.iter_mut().enumerate().skip(start) {
            let t = (i - start) as f32 / SAMPLE_RATE as f32;
            let atk = (t / 0.002).min(1.0);
            *slot += ((TAU * f * t).sin() * (-t * 5.0).exp() * 0.42
                + (TAU * f * 2.0 * t).sin() * (-t * 9.5).exp() * 0.22)
                * atk;
        }
    }
    // Brassy gong hit at 0.24s
    let gs = (0.24 * SAMPLE_RATE as f32) as usize;
    for (i, slot) in out.iter_mut().enumerate().skip(gs) {
        let t = (i - gs) as f32 / SAMPLE_RATE as f32;
        let atk = (t / 0.008).min(1.0);
        *slot += ((TAU * 196.0 * t).sin() * 0.42
            + (TAU * 293.66 * t).sin() * 0.24
            + (TAU * 415.0 * t).sin() * 0.16)
            * (-t * 3.0).exp()
            * atk;
    }
    for s in &mut out {
        *s = s.tanh() * 0.90;
    }
    out
}

#[cfg(any(target_arch = "wasm32", feature = "native-audio"))]
fn synth_tier_supernova_celeste() -> Vec<f32> {
    // Shimmering crystalline major-9th harmonic choir + sparkling burst
    let dur = 1.25;
    let n = (SAMPLE_RATE as f32 * dur) as usize;
    let mut out = vec![0.0; n];
    let freqs = [587.33f32, 739.99, 880.0, 1108.73, 1318.51, 1760.0];
    for (idx, &f) in freqs.iter().enumerate() {
        let start = ((idx as f32 * 0.04) * SAMPLE_RATE as f32) as usize;
        for (i, slot) in out.iter_mut().enumerate().skip(start) {
            let t = (i - start) as f32 / SAMPLE_RATE as f32;
            let atk = (t / 0.012).min(1.0);
            let shimmer = 1.0 + 0.005 * (TAU * 6.5 * t).sin();
            *slot += ((TAU * f * shimmer * t).sin() * 0.28
                + (TAU * f * 2.0 * t).sin() * 0.11 * (-t * 6.0).exp())
                * (-t * 2.8).exp()
                * atk;
        }
    }
    for s in &mut out {
        *s = s.tanh() * 0.90;
    }
    out
}

#[cfg(any(target_arch = "wasm32", feature = "native-audio"))]
fn synth_tier_eclipse_cosmique() -> Vec<f32> {
    // Deep imperial temple gong + sub-bass boom + celestial ascending cascade
    let dur = 1.55;
    let n = (SAMPLE_RATE as f32 * dur) as usize;
    let mut out = vec![0.0; n];
    let mut phase = 0.0f32;
    for (i, slot) in out.iter_mut().enumerate() {
        let t = i as f32 / SAMPLE_RATE as f32;
        let sub_f = 52.0 + 68.0 * (-t * 14.0).exp();
        phase += TAU * sub_f / SAMPLE_RATE as f32;
        let gong = (phase.sin() * 0.52
            + (TAU * 110.0 * t).sin() * 0.30
            + (TAU * 165.4 * t).sin() * 0.22
            + (TAU * 233.1 * t).sin() * 0.16)
            * (-t * 1.9).exp()
            * (t / 0.01).min(1.0);
        *slot += gong;
    }
    let cascade = [587.33f32, 739.99, 880.0, 1174.66, 1318.51, 1479.98, 1760.0, 2349.32];
    for (idx, &f) in cascade.iter().enumerate() {
        let start = ((0.12 + idx as f32 * 0.06) * SAMPLE_RATE as f32) as usize;
        for (i, slot) in out.iter_mut().enumerate().skip(start) {
            let t = (i - start) as f32 / SAMPLE_RATE as f32;
            let atk = (t / 0.005).min(1.0);
            *slot += (TAU * f * t).sin() * (-t * 4.2).exp() * atk * 0.22;
        }
    }
    for s in &mut out {
        *s = s.tanh() * 0.92;
    }
    out
}

#[cfg(any(target_arch = "wasm32", feature = "native-audio"))]
fn synth_boss_phase2() -> Vec<f32> {
    // Dramatic low taiko double-hit + dissonant gong swell
    let dur = 0.95;
    let n = (SAMPLE_RATE as f32 * dur) as usize;
    let mut out = vec![0.0; n];
    for off in [0.0f32, 0.14f32] {
        let start = (off * SAMPLE_RATE as f32) as usize;
        let mut phase = 0.0f32;
        for (i, slot) in out.iter_mut().enumerate().skip(start) {
            let t = (i - start) as f32 / SAMPLE_RATE as f32;
            let f = 58.0 + 120.0 * (-t * 24.0).exp();
            phase += TAU * f / SAMPLE_RATE as f32;
            *slot += phase.sin() * (-t * 5.8).exp() * 0.56;
        }
    }
    for (i, slot) in out.iter_mut().enumerate() {
        let t = i as f32 / SAMPLE_RATE as f32;
        let swell = (t / 0.14).min(1.0) * (-t * 2.5).exp();
        *slot += ((TAU * 138.59 * t).sin() * 0.26
            + (TAU * 146.83 * t).sin() * 0.22
            + (TAU * 207.65 * t).sin() * 0.18)
            * swell;
        *slot = slot.tanh() * 0.90;
    }
    out
}

/// Crystalline high-frequency ringing shards + crisp short decay for shattering Glass tiles.
#[cfg(any(target_arch = "wasm32", feature = "native-audio"))]
fn synth_glass_shatter() -> Vec<f32> {
    let dur = 0.52;
    let len = (dur * SAMPLE_RATE as f32) as usize;
    let mut out = vec![0.0f32; len];
    let mut rng: u32 = 0x91A5_57E1;
    let freqs = [2420.0f32, 3180.0, 3890.0, 4620.0, 5210.0];
    let offsets = [0.0f32, 0.025, 0.055, 0.095, 0.145];
    for (i, slot) in out.iter_mut().enumerate() {
        let t = i as f32 / SAMPLE_RATE as f32;
        let burst_n = noise_sample(&mut rng) * (-t * 22.0).exp() * 0.42;
        let mut ping = 0.0f32;
        for (&f, &off) in freqs.iter().zip(offsets.iter()) {
            if t >= off {
                let lt = t - off;
                ping += (TAU * f * lt).sin() * (-lt * 13.5).exp() * 0.16;
            }
        }
        *slot = (burst_n + ping).tanh() * 0.85;
    }
    out
}

/// Punchy sub-bass pitch drop + warm ember crackle for Bomb/Prism zone triggers.
#[cfg(any(target_arch = "wasm32", feature = "native-audio"))]
fn synth_blast_boom() -> Vec<f32> {
    let dur = 0.58;
    let len = (dur * SAMPLE_RATE as f32) as usize;
    let mut out = vec![0.0f32; len];
    let mut rng: u32 = 0xB0AB_C2A7;
    let mut phase = 0.0f32;
    let mut lp = 0.0f32;
    for (i, slot) in out.iter_mut().enumerate() {
        let t = i as f32 / SAMPLE_RATE as f32;
        let f = 36.0 + 112.0 * (-t * 14.0).exp();
        phase += TAU * f / SAMPLE_RATE as f32;
        let sub = phase.sin() * (-t * 6.5).exp() * 0.72;
        let raw = noise_sample(&mut rng);
        lp = lp * 0.78 + raw * 0.22;
        let crackle = lp * (-t * 9.0).exp() * 0.55;
        *slot = (sub + crackle).tanh() * 0.88;
    }
    out
}

/// Sparkling ascending 4-note pentatonic chime (C5-E5-G5-C6) for completing an Ordered Sequence.
#[cfg(any(target_arch = "wasm32", feature = "native-audio"))]
fn synth_sequence_complete() -> Vec<f32> {
    let dur = 0.78;
    let len = (dur * SAMPLE_RATE as f32) as usize;
    let mut out = vec![0.0f32; len];
    let notes = [523.25f32, 659.25, 783.99, 1046.50];
    let starts = [0.0f32, 0.075, 0.15, 0.225];
    for (i, slot) in out.iter_mut().enumerate() {
        let t = i as f32 / SAMPLE_RATE as f32;
        let mut s = 0.0f32;
        for (&f, &st) in notes.iter().zip(starts.iter()) {
            if t >= st {
                let lt = t - st;
                let env = (lt / 0.008).min(1.0) * (-lt * 5.2).exp();
                s += ((TAU * f * lt).sin() * 0.52 + (TAU * f * 2.0 * lt).sin() * 0.18) * env * 0.36;
            }
        }
        *slot = s.tanh() * 0.90;
    }
    out
}

#[cfg(any(target_arch = "wasm32", feature = "native-audio"))]
fn encode_wav_mono_16(samples: &[f32], sample_rate: u32) -> Vec<u8> {
    let data_bytes = (samples.len() * 2) as u32;
    let file_size = 36 + data_bytes;
    let mut buf = Vec::with_capacity((44 + data_bytes) as usize);

    buf.extend_from_slice(b"RIFF");
    buf.extend_from_slice(&file_size.to_le_bytes());
    buf.extend_from_slice(b"WAVE");

    buf.extend_from_slice(b"fmt ");
    buf.extend_from_slice(&16u32.to_le_bytes()); // PCM chunk size
    buf.extend_from_slice(&1u16.to_le_bytes()); // AudioFormat = PCM
    buf.extend_from_slice(&1u16.to_le_bytes()); // NumChannels = 1
    buf.extend_from_slice(&sample_rate.to_le_bytes());
    buf.extend_from_slice(&(sample_rate * 2).to_le_bytes()); // ByteRate
    buf.extend_from_slice(&2u16.to_le_bytes()); // BlockAlign
    buf.extend_from_slice(&16u16.to_le_bytes()); // BitsPerSample

    buf.extend_from_slice(b"data");
    buf.extend_from_slice(&data_bytes.to_le_bytes());
    for &s in samples {
        let clamped = s.clamp(-1.0, 1.0);
        let pcm = (clamped * i16::MAX as f32) as i16;
        buf.extend_from_slice(&pcm.to_le_bytes());
    }
    buf
}
