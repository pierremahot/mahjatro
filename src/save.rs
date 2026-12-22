use crate::tiles::{DigitSize, VisualSettings};
use crate::ui::{MetaProgress, RuleSealKind, TalismanKind};

fn talisman_id(t: TalismanKind) -> u8 {
    match t {
        TalismanKind::JadePur => 0,
        TalismanKind::FlammeRouge => 1,
        TalismanKind::BoussoleOr => 2,
        TalismanKind::CouronneSolaire => 3,
        TalismanKind::SceauCombo => 4,
        TalismanKind::OeilSage => 5,
        TalismanKind::DragonEmpereur => 6,
        TalismanKind::SablierZen => 7,
        TalismanKind::BourseJade => 8,
        TalismanKind::LotusPair => 9,
        TalismanKind::BambouMillenaire => 10,
        TalismanKind::MiroirOr => 11,
        TalismanKind::ClocheTriples => 12,
        TalismanKind::EclairJade => 13,
        TalismanKind::MasqueBouffon => 14,
        TalismanKind::LingotImperial => 15,
        TalismanKind::PhenixCombo => 16,
        TalismanKind::TroneDragon => 17,
        TalismanKind::CouronneChaos => 18,
        TalismanKind::EtoileCeleste => 19,
    }
}

fn talisman_from_id(id: u8) -> Option<TalismanKind> {
    match id {
        0 => Some(TalismanKind::JadePur),
        1 => Some(TalismanKind::FlammeRouge),
        2 => Some(TalismanKind::BoussoleOr),
        3 => Some(TalismanKind::CouronneSolaire),
        4 => Some(TalismanKind::SceauCombo),
        5 => Some(TalismanKind::OeilSage),
        6 => Some(TalismanKind::DragonEmpereur),
        7 => Some(TalismanKind::SablierZen),
        8 => Some(TalismanKind::BourseJade),
        9 => Some(TalismanKind::LotusPair),
        10 => Some(TalismanKind::BambouMillenaire),
        11 => Some(TalismanKind::MiroirOr),
        12 => Some(TalismanKind::ClocheTriples),
        13 => Some(TalismanKind::EclairJade),
        14 => Some(TalismanKind::MasqueBouffon),
        15 => Some(TalismanKind::LingotImperial),
        16 => Some(TalismanKind::PhenixCombo),
        17 => Some(TalismanKind::TroneDragon),
        18 => Some(TalismanKind::CouronneChaos),
        19 => Some(TalismanKind::EtoileCeleste),
        _ => None,
    }
}

fn seal_id(s: RuleSealKind) -> u8 {
    match s {
        RuleSealKind::Sommet => 0,
        RuleSealKind::Harmonie => 1,
        RuleSealKind::Miroir => 2,
        RuleSealKind::Trio => 3,
        RuleSealKind::Cascade => 4,
        RuleSealKind::Souverain => 5,
        RuleSealKind::Alchimie => 6,
        RuleSealKind::EchoJoker => 7,
    }
}

fn seal_from_id(id: u8) -> Option<RuleSealKind> {
    match id {
        0 => Some(RuleSealKind::Sommet),
        1 => Some(RuleSealKind::Harmonie),
        2 => Some(RuleSealKind::Miroir),
        3 => Some(RuleSealKind::Trio),
        4 => Some(RuleSealKind::Cascade),
        5 => Some(RuleSealKind::Souverain),
        6 => Some(RuleSealKind::Alchimie),
        7 => Some(RuleSealKind::EchoJoker),
        _ => None,
    }
}

fn serialize(settings: &VisualSettings, sound_enabled: bool, meta: &MetaProgress) -> String {
    let digit = match settings.digit_size {
        DigitSize::Normal => 0,
        DigitSize::Large => 1,
        DigitSize::ExtraLarge => 2,
    };
    let preset_wins = meta
        .classic_preset_wins
        .iter()
        .map(|n| n.to_string())
        .collect::<Vec<_>>()
        .join(",");
    let preset_best_secs = meta
        .classic_preset_best_secs
        .iter()
        .map(|n| n.to_string())
        .collect::<Vec<_>>()
        .join(",");
    let tals = meta
        .seen_talismans
        .iter()
        .map(|&t| talisman_id(t).to_string())
        .collect::<Vec<_>>()
        .join(",");
    let seals = meta
        .seen_seals
        .iter()
        .map(|&s| seal_id(s).to_string())
        .collect::<Vec<_>>()
        .join(",");
    let bosses = meta
        .seen_boss_ids
        .iter()
        .map(|b| b.to_string())
        .collect::<Vec<_>>()
        .join(",");

    format!(
        "digit_size={digit}\n\
         large_classic_board={}\n\
         high_contrast_blocked={}\n\
         sound_enabled={}\n\
         classic_wins={}\n\
         classic_preset_wins={preset_wins}\n\
         classic_preset_best_secs={preset_best_secs}\n\
         classic_journey_level={}\n\
         classic_journey_best_secs={}\n\
         classic_purist_stars={}\n\
         daily_last_day={}\n\
         daily_streak={}\n\
         daily_best_secs={}\n\
         ascension_wins={}\n\
         best_act={}\n\
         best_combo={}\n\
         best_single_move={}\n\
         total_joker_pairs={}\n\
         total_triplets={}\n\
         best_coins={}\n\
         total_speed_pairs={}\n\
         seen_talismans={tals}\n\
         seen_seals={seals}\n\
         seen_boss_ids={bosses}\n",
        u8::from(settings.large_classic_board),
        u8::from(settings.high_contrast_blocked),
        u8::from(sound_enabled),
        meta.classic_wins,
        meta.classic_journey_level,
        meta.classic_journey_best_secs,
        meta.classic_purist_stars,
        meta.daily_last_day,
        meta.daily_streak,
        meta.daily_best_secs,
        meta.ascension_wins,
        meta.best_act,
        meta.best_combo,
        meta.best_single_move,
        meta.total_joker_pairs,
        meta.total_triplets,
        meta.best_coins,
        meta.total_speed_pairs
    )
}

fn deserialize(raw: &str) -> (VisualSettings, bool, MetaProgress) {
    let mut settings = VisualSettings::default();
    let mut sound_enabled = true;
    let mut meta = MetaProgress {
        best_act: 1,
        ..Default::default()
    };

    for line in raw.lines() {
        let Some((key, val)) = line.split_once('=') else {
            continue;
        };
        let val = val.trim();
        match key.trim() {
            "digit_size" => {
                settings.digit_size = match val {
                    "0" => DigitSize::Normal,
                    "2" => DigitSize::ExtraLarge,
                    _ => DigitSize::Large,
                };
            }
            "large_classic_board" => settings.large_classic_board = val == "1",
            "high_contrast_blocked" => settings.high_contrast_blocked = val == "1",
            "sound_enabled" => sound_enabled = val != "0",
            "classic_wins" => {
                if let Ok(n) = val.parse::<usize>() {
                    meta.classic_wins = n;
                }
            }
            "classic_preset_wins" => {
                for (i, part) in val.split(',').enumerate().take(12) {
                    if let Ok(n) = part.trim().parse::<usize>() {
                        meta.classic_preset_wins[i] = n;
                    }
                }
            }
            "classic_preset_best_secs" => {
                for (i, part) in val.split(',').enumerate().take(12) {
                    if let Ok(n) = part.trim().parse::<u32>() {
                        meta.classic_preset_best_secs[i] = n;
                    }
                }
            }
            "classic_journey_level" => {
                if let Ok(n) = val.parse::<usize>() {
                    meta.classic_journey_level = n.max(1);
                }
            }
            "classic_journey_best_secs" => {
                if let Ok(n) = val.parse::<u32>() {
                    meta.classic_journey_best_secs = n;
                }
            }
            "classic_purist_stars" => {
                if let Ok(n) = val.parse::<usize>() {
                    meta.classic_purist_stars = n;
                }
            }
            "daily_last_day" => {
                if let Ok(n) = val.parse::<u64>() {
                    meta.daily_last_day = n;
                }
            }
            "daily_streak" => {
                if let Ok(n) = val.parse::<usize>() {
                    meta.daily_streak = n;
                }
            }
            "daily_best_secs" => {
                if let Ok(n) = val.parse::<u32>() {
                    meta.daily_best_secs = n;
                }
            }
            "ascension_wins" => {
                if let Ok(n) = val.parse::<usize>() {
                    meta.ascension_wins = n;
                }
            }
            "best_act" => {
                if let Ok(n) = val.parse::<usize>() {
                    meta.best_act = n.max(1);
                }
            }
            "best_combo" => {
                if let Ok(n) = val.parse::<i32>() {
                    meta.best_combo = n;
                }
            }
            "best_single_move" => {
                if let Ok(n) = val.parse::<i64>() {
                    meta.best_single_move = n;
                }
            }
            "total_joker_pairs" => {
                if let Ok(n) = val.parse::<usize>() {
                    meta.total_joker_pairs = n;
                }
            }
            "total_triplets" => {
                if let Ok(n) = val.parse::<usize>() {
                    meta.total_triplets = n;
                }
            }
            "best_coins" => {
                if let Ok(n) = val.parse::<i32>() {
                    meta.best_coins = n;
                }
            }
            "total_speed_pairs" => {
                if let Ok(n) = val.parse::<usize>() {
                    meta.total_speed_pairs = n;
                }
            }
            "seen_talismans" => {
                for part in val.split(',') {
                    if let Ok(id) = part.trim().parse::<u8>() {
                        if let Some(t) = talisman_from_id(id) {
                            meta.mark_talisman(t);
                        }
                    }
                }
            }
            "seen_seals" => {
                for part in val.split(',') {
                    if let Ok(id) = part.trim().parse::<u8>() {
                        if let Some(s) = seal_from_id(id) {
                            meta.mark_seal(s);
                        }
                    }
                }
            }
            "seen_boss_ids" => {
                for part in val.split(',') {
                    if let Ok(id) = part.trim().parse::<u8>() {
                        if !meta.seen_boss_ids.contains(&id) {
                            meta.seen_boss_ids.push(id);
                        }
                    }
                }
            }
            _ => {}
        }
    }

    (settings, sound_enabled, meta)
}

#[cfg(target_arch = "wasm32")]
#[link(wasm_import_module = "env")]
unsafe extern "C" {
    fn mahjatro_save(ptr: *const u8, len: usize);
    fn mahjatro_load(ptr: *mut u8, max_len: usize) -> usize;
}

pub fn save_state(settings: &VisualSettings, sound_enabled: bool, meta: &MetaProgress) {
    let data = serialize(settings, sound_enabled, meta);

    #[cfg(target_arch = "wasm32")]
    unsafe {
        mahjatro_save(data.as_ptr(), data.len());
    }

    #[cfg(all(not(target_arch = "wasm32"), not(test)))]
    {
        let _ = std::fs::write(".mahjatro_save", data);
    }

    #[cfg(all(not(target_arch = "wasm32"), test))]
    {
        let _ = data;
    }
}

pub fn load_state() -> Option<(VisualSettings, bool, MetaProgress)> {
    #[cfg(target_arch = "wasm32")]
    {
        let mut buf = vec![0u8; 4096];
        let len = unsafe { mahjatro_load(buf.as_mut_ptr(), buf.len()) };
        if len == 0 {
            return None;
        }
        buf.truncate(len.min(buf.len()));
        let text = String::from_utf8(buf).ok()?;
        Some(deserialize(&text))
    }

    #[cfg(all(not(target_arch = "wasm32"), not(test)))]
    {
        let text = std::fs::read_to_string(".mahjatro_save").ok()?;
        Some(deserialize(&text))
    }

    #[cfg(all(not(target_arch = "wasm32"), test))]
    {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_save_serialization() {
        let mut settings = VisualSettings::default();
        settings.digit_size = DigitSize::ExtraLarge;
        settings.high_contrast_blocked = true;
        let mut meta = MetaProgress::default();
        meta.classic_wins = 7;
        meta.classic_preset_wins[3] = 2;
        meta.classic_preset_wins[8] = 1;
        meta.classic_preset_wins[11] = 3;
        meta.classic_preset_best_secs[3] = 185;
        meta.classic_preset_best_secs[11] = 312;
        meta.classic_journey_level = 14;
        meta.classic_journey_best_secs = 142;
        meta.classic_purist_stars = 5;
        meta.daily_last_day = 20443;
        meta.daily_streak = 4;
        meta.daily_best_secs = 128;
        meta.ascension_wins = 1;
        meta.best_act = 5;
        meta.best_combo = 7;
        meta.best_single_move = 2450;
        meta.total_joker_pairs = 6;
        meta.total_triplets = 4;
        meta.best_coins = 31;
        meta.total_speed_pairs = 9;
        meta.mark_talisman(TalismanKind::DragonEmpereur);
        meta.mark_talisman(TalismanKind::CouronneChaos);
        meta.mark_seal(RuleSealKind::Trio);
        meta.mark_seal(RuleSealKind::Alchimie);
        meta.seen_boss_ids.push(4);

        let raw = serialize(&settings, false, &meta);
        let (s2, snd2, m2) = deserialize(&raw);
        assert_eq!(s2.digit_size, DigitSize::ExtraLarge);
        assert!(s2.high_contrast_blocked);
        assert!(!snd2);
        assert_eq!(m2.classic_wins, 7);
        assert_eq!(m2.classic_preset_wins[3], 2);
        assert_eq!(m2.classic_preset_wins[8], 1);
        assert_eq!(m2.classic_preset_wins[11], 3);
        assert_eq!(m2.classic_preset_best_secs[3], 185);
        assert_eq!(m2.classic_preset_best_secs[11], 312);
        assert_eq!(m2.classic_journey_level, 14);
        assert_eq!(m2.classic_journey_best_secs, 142);
        assert_eq!(m2.classic_purist_stars, 5);
        assert_eq!(m2.daily_last_day, 20443);
        assert_eq!(m2.daily_streak, 4);
        assert_eq!(m2.daily_best_secs, 128);
        assert_eq!(m2.ascension_wins, 1);
        assert_eq!(m2.best_act, 5);
        assert_eq!(m2.best_combo, 7);
        assert_eq!(m2.best_single_move, 2450);
        assert_eq!(m2.total_joker_pairs, 6);
        assert_eq!(m2.total_triplets, 4);
        assert_eq!(m2.best_coins, 31);
        assert_eq!(m2.total_speed_pairs, 9);
        assert!(m2.seen_talismans.contains(&TalismanKind::DragonEmpereur));
        assert!(m2.seen_talismans.contains(&TalismanKind::CouronneChaos));
        assert!(m2.seen_seals.contains(&RuleSealKind::Trio));
        assert!(m2.seen_seals.contains(&RuleSealKind::Alchimie));
        assert!(m2.has_boss(4));
    }
}
