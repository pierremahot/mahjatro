use crate::board::{AscensionStarter, BoardTile, TileBag, TilePos, TileSpec, ARCHITECT_COLS, ARCHITECT_ROWS};
use crate::tiles::{DigitSize, DragonKind, Suit, TileKind, TileMaterial, VisualSettings, WindDir};
use crate::ui::{
    BossKind, MetaProgress, RuleSealKind, RunVoucher, ShopItem, ShopOffer, SpellKind, TalismanKind,
};

#[cfg(not(target_arch = "wasm32"))]
use std::sync::Mutex;

pub const CURRENT_SAVE_VERSION: u32 = 2;

#[cfg(not(target_arch = "wasm32"))]
static NATIVE_PENDING_IMPORT: Mutex<Option<String>> = Mutex::new(None);

#[derive(Clone, Debug)]
pub struct LoadedSave {
    pub settings: VisualSettings,
    pub sound_enabled: bool,
    pub meta: MetaProgress,
    pub migrated_from: Option<u32>,
}

fn talisman_key(t: TalismanKind) -> &'static str {
    match t {
        TalismanKind::JadePur => "JadePur",
        TalismanKind::FlammeRouge => "FlammeRouge",
        TalismanKind::BoussoleOr => "BoussoleOr",
        TalismanKind::CouronneSolaire => "CouronneSolaire",
        TalismanKind::SceauCombo => "SceauCombo",
        TalismanKind::OeilSage => "OeilSage",
        TalismanKind::DragonEmpereur => "DragonEmpereur",
        TalismanKind::SablierZen => "SablierZen",
        TalismanKind::BourseJade => "BourseJade",
        TalismanKind::LotusPair => "LotusPair",
        TalismanKind::BambouMillenaire => "BambouMillenaire",
        TalismanKind::MiroirOr => "MiroirOr",
        TalismanKind::ClocheTriples => "ClocheTriples",
        TalismanKind::EclairJade => "EclairJade",
        TalismanKind::MasqueBouffon => "MasqueBouffon",
        TalismanKind::LingotImperial => "LingotImperial",
        TalismanKind::PhenixCombo => "PhenixCombo",
        TalismanKind::TroneDragon => "TroneDragon",
        TalismanKind::CouronneChaos => "CouronneChaos",
        TalismanKind::EtoileCeleste => "EtoileCeleste",
        TalismanKind::PicDuNuage => "PicDuNuage",
        TalismanKind::SagesseImpaire => "SagesseImpaire",
        TalismanKind::PrismeYinYang => "PrismeYinYang",
        TalismanKind::EncreEternelle => "EncreEternelle",
        TalismanKind::FourneauOr => "FourneauOr",
        TalismanKind::GrimoireArcane => "GrimoireArcane",
        TalismanKind::CatalyseurRunique => "CatalyseurRunique",
        TalismanKind::VideZen => "VideZen",
        TalismanKind::CoeurDeJade => "CoeurDeJade",
        TalismanKind::CopisteImperial => "CopisteImperial",
        TalismanKind::HarmonieElements => "HarmonieElements",
        TalismanKind::EclatDeCristal => "EclatDeCristal",
        TalismanKind::HorlogeCeleste => "HorlogeCeleste",
        TalismanKind::MiroirImperial => "MiroirImperial",
        TalismanKind::EclatBrise => "EclatBrise",
        TalismanKind::CiseauxMoine => "CiseauxMoine",
        TalismanKind::ChaudronAlchimique => "ChaudronAlchimique",
        TalismanKind::ElanSequence => "ElanSequence",
        TalismanKind::CoffreElargi => "CoffreElargi",
        TalismanKind::PatienceOr => "PatienceOr",
        TalismanKind::EchoTampon => "EchoTampon",
        TalismanKind::TransmutationReserve => "TransmutationReserve",
    }
}

fn talisman_from_id(id: u8) -> Option<TalismanKind> {
    TalismanKind::all().get(id as usize).copied()
}

fn talisman_from_token(tok: &str) -> Option<TalismanKind> {
    let tok = tok.trim();
    if tok.is_empty() {
        return None;
    }
    if let Ok(id) = tok.parse::<u8>() {
        return talisman_from_id(id);
    }
    TalismanKind::all()
        .into_iter()
        .find(|&t| talisman_key(t) == tok)
}

fn seal_key(s: RuleSealKind) -> &'static str {
    match s {
        RuleSealKind::Sommet => "Sommet",
        RuleSealKind::Harmonie => "Harmonie",
        RuleSealKind::Miroir => "Miroir",
        RuleSealKind::Trio => "Trio",
        RuleSealKind::Cascade => "Cascade",
        RuleSealKind::Souverain => "Souverain",
        RuleSealKind::Alchimie => "Alchimie",
        RuleSealKind::EchoJoker => "EchoJoker",
        RuleSealKind::SceauArcane => "SceauArcane",
        RuleSealKind::SceauVortex => "SceauVortex",
        RuleSealKind::SceauEternite => "SceauEternite",
        RuleSealKind::SceauForge => "SceauForge",
        RuleSealKind::SceauResonance => "SceauResonance",
        RuleSealKind::SceauAurore => "SceauAurore",
    }
}

fn seal_from_id(id: u8) -> Option<RuleSealKind> {
    RuleSealKind::all().get(id as usize).copied()
}

fn seal_from_token(tok: &str) -> Option<RuleSealKind> {
    let tok = tok.trim();
    if tok.is_empty() {
        return None;
    }
    if let Ok(id) = tok.parse::<u8>() {
        return seal_from_id(id);
    }
    RuleSealKind::all()
        .into_iter()
        .find(|&s| seal_key(s) == tok)
}

fn spell_key(sp: SpellKind) -> &'static str {
    match sp {
        SpellKind::ToucheOr => "ToucheOr",
        SpellKind::SouffleJade => "SouffleJade",
        SpellKind::MasqueArcane => "MasqueArcane",
        SpellKind::FoudreCelere => "FoudreCelere",
        SpellKind::PluiePieces => "PluiePieces",
        SpellKind::TempoInfini => "TempoInfini",
        SpellKind::EclipseRouge => "EclipseRouge",
        SpellKind::AlignementZen => "AlignementZen",
        SpellKind::BriseBoss => "BriseBoss",
        SpellKind::ForgeAstrale => "ForgeAstrale",
        SpellKind::OndeDeChoc => "OndeDeChoc",
        SpellKind::VoeuImperial => "VoeuImperial",
    }
}

fn spell_from_id(id: u8) -> Option<SpellKind> {
    SpellKind::all().get(id as usize).copied()
}

fn spell_from_token(tok: &str) -> Option<SpellKind> {
    let tok = tok.trim();
    if tok.is_empty() {
        return None;
    }
    if let Ok(id) = tok.parse::<u8>() {
        return spell_from_id(id);
    }
    SpellKind::all()
        .into_iter()
        .find(|&sp| spell_key(sp) == tok)
}

const PRESET_KEYS: [&str; 12] = [
    "PetitJardin",
    "MoyenPagode",
    "PontDragon",
    "GrandForteresse",
    "MaitreTemple",
    "AreneJade",
    "PalaisDragon",
    "Tortue144",
    "GrandeMuraille192",
    "ToursJumelles",
    "SpiraleLotus",
    "EtoileImperiale",
];

fn preset_key(idx: usize) -> &'static str {
    PRESET_KEYS.get(idx).copied().unwrap_or("PetitJardin")
}

fn preset_index_from_key(key: &str) -> Option<usize> {
    let key = key.trim();
    PRESET_KEYS.iter().position(|&k| k == key)
}

const BOSS_KEYS: [&str; 7] = [
    "BrouillardJade",
    "VentContraire",
    "TaxeImperiale",
    "CoupureCombo",
    "OeilDeVerite",
    "SceauDuSilence",
    "DevoreurFamille",
];

fn boss_key(id: u8) -> &'static str {
    BOSS_KEYS.get(id as usize).copied().unwrap_or("BrouillardJade")
}

fn boss_id_from_token(tok: &str) -> Option<u8> {
    let tok = tok.trim();
    if tok.is_empty() {
        return None;
    }
    if let Ok(id) = tok.parse::<u8>() {
        return (id < BOSS_KEYS.len() as u8).then_some(id);
    }
    BOSS_KEYS.iter().position(|&k| k == tok).map(|i| i as u8)
}

fn has_any_progress(meta: &MetaProgress) -> bool {
    meta.classic_wins > 0
        || meta.classic_journey_level > 1
        || meta.classic_purist_stars > 0
        || meta.daily_streak > 0
        || meta.ascension_wins > 0
        || meta.best_act > 1
        || meta.best_combo > 0
        || meta.best_single_move > 0
        || meta.total_joker_pairs > 0
        || meta.total_triplets > 0
        || meta.best_coins > 0
        || meta.total_speed_pairs > 0
        || meta.total_spells_cast > 0
        || meta.total_gold_pairs > 0
        || meta.best_jade_held > 0
        || meta.total_bosses_defeated > 0
        || meta.boss_defeat_counts.iter().any(|&n| n > 0)
        || !meta.seen_talismans.is_empty()
        || !meta.seen_seals.is_empty()
        || !meta.seen_spells.is_empty()
        || !meta.seen_boss_ids.is_empty()
}

pub fn serialize(settings: &VisualSettings, sound_enabled: bool, meta: &MetaProgress) -> String {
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
    let preset_wins_map = meta
        .classic_preset_wins
        .iter()
        .enumerate()
        .filter(|&(_, &n)| n > 0)
        .map(|(i, n)| format!("{}:{n}", preset_key(i)))
        .collect::<Vec<_>>()
        .join(",");
    let preset_best_map = meta
        .classic_preset_best_secs
        .iter()
        .enumerate()
        .filter(|&(_, &n)| n > 0)
        .map(|(i, n)| format!("{}:{n}", preset_key(i)))
        .collect::<Vec<_>>()
        .join(",");
    let tals = meta
        .seen_talismans
        .iter()
        .map(|&t| talisman_key(t))
        .collect::<Vec<_>>()
        .join(",");
    let seals = meta
        .seen_seals
        .iter()
        .map(|&s| seal_key(s))
        .collect::<Vec<_>>()
        .join(",");
    let spells = meta
        .seen_spells
        .iter()
        .map(|&sp| spell_key(sp))
        .collect::<Vec<_>>()
        .join(",");
    let bosses = meta
        .seen_boss_ids
        .iter()
        .map(|&b| boss_key(b))
        .collect::<Vec<_>>()
        .join(",");
    let boss_defeat_counts = meta
        .boss_defeat_counts
        .iter()
        .map(|n| n.to_string())
        .collect::<Vec<_>>()
        .join(",");
    let boss_best_scores = meta
        .boss_best_scores
        .iter()
        .map(|n| n.to_string())
        .collect::<Vec<_>>()
        .join(",");
    let boss_defeats_map = meta
        .boss_defeat_counts
        .iter()
        .enumerate()
        .filter(|&(_, &n)| n > 0)
        .map(|(i, n)| format!("{}:{n}", boss_key(i as u8)))
        .collect::<Vec<_>>()
        .join(",");
    let boss_best_scores_map = meta
        .boss_best_scores
        .iter()
        .enumerate()
        .filter(|&(_, &n)| n > 0)
        .map(|(i, n)| format!("{}:{n}", boss_key(i as u8)))
        .collect::<Vec<_>>()
        .join(",");

    format!(
        "save_version={CURRENT_SAVE_VERSION}\n\
         digit_size={digit}\n\
         large_classic_board={}\n\
         high_contrast_blocked={}\n\
         fast_scoring={}\n\
         sound_enabled={}\n\
         classic_wins={}\n\
         classic_preset_wins={preset_wins}\n\
         classic_preset_best_secs={preset_best_secs}\n\
         classic_preset_wins_map={preset_wins_map}\n\
         classic_preset_best_map={preset_best_map}\n\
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
         total_spells_cast={}\n\
         total_gold_pairs={}\n\
         best_jade_held={}\n\
         total_bosses_defeated={}\n\
         boss_defeat_counts={boss_defeat_counts}\n\
         boss_best_scores={boss_best_scores}\n\
         boss_defeats_map={boss_defeats_map}\n\
         boss_best_scores_map={boss_best_scores_map}\n\
         seen_talismans={tals}\n
         seen_seals={seals}\n\
         seen_spells={spells}\n\
         seen_boss_ids={bosses}\n\
         ascension_tutorial_done={}\n",
        u8::from(settings.large_classic_board),
        u8::from(settings.high_contrast_blocked),
        u8::from(settings.fast_scoring),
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
        meta.total_speed_pairs,
        meta.total_spells_cast,
        meta.total_gold_pairs,
        meta.best_jade_held,
        meta.total_bosses_defeated,
        u8::from(meta.ascension_tutorial_done),
    )
}

pub fn deserialize(raw: &str) -> Option<LoadedSave> {
    let mut settings = VisualSettings::default();
    let mut sound_enabled = true;
    let mut meta = MetaProgress {
        best_act: 1,
        ..Default::default()
    };
    let mut file_version: u32 = 1;
    let mut recognized_keys: usize = 0;

    for line in raw.lines() {
        let Some((key, val)) = line.split_once('=') else {
            continue;
        };
        let key = key.trim();
        let val = val.trim();
        match key {
            "save_version" => {
                recognized_keys += 1;
                if let Ok(v) = val.parse::<u32>() {
                    file_version = v.max(1);
                }
            }
            "digit_size" => {
                recognized_keys += 1;
                settings.digit_size = match val {
                    "0" => DigitSize::Normal,
                    "2" => DigitSize::ExtraLarge,
                    _ => DigitSize::Large,
                };
            }
            "large_classic_board" => {
                recognized_keys += 1;
                settings.large_classic_board = val == "1";
            }
            "high_contrast_blocked" => {
                recognized_keys += 1;
                settings.high_contrast_blocked = val == "1";
            }
            "fast_scoring" => {
                recognized_keys += 1;
                settings.fast_scoring = val == "1";
            }
            "sound_enabled" => {
                recognized_keys += 1;
                sound_enabled = val != "0";
            }
            "classic_wins" => {
                recognized_keys += 1;
                if let Ok(n) = val.parse::<usize>() {
                    meta.classic_wins = n;
                }
            }
            "classic_preset_wins" => {
                recognized_keys += 1;
                for (i, part) in val.split(',').enumerate().take(12) {
                    if let Ok(n) = part.trim().parse::<usize>() {
                        meta.classic_preset_wins[i] = meta.classic_preset_wins[i].max(n);
                    }
                }
            }
            "classic_preset_best_secs" => {
                recognized_keys += 1;
                for (i, part) in val.split(',').enumerate().take(12) {
                    if let Ok(n) = part.trim().parse::<u32>() {
                        if n > 0
                            && (meta.classic_preset_best_secs[i] == 0
                                || n < meta.classic_preset_best_secs[i])
                        {
                            meta.classic_preset_best_secs[i] = n;
                        }
                    }
                }
            }
            "classic_preset_wins_map" => {
                recognized_keys += 1;
                for entry in val.split(',') {
                    if let Some((pk, pv)) = entry.split_once(':') {
                        if let (Some(idx), Ok(n)) =
                            (preset_index_from_key(pk), pv.trim().parse::<usize>())
                        {
                            meta.classic_preset_wins[idx] = meta.classic_preset_wins[idx].max(n);
                        }
                    }
                }
            }
            "classic_preset_best_map" => {
                recognized_keys += 1;
                for entry in val.split(',') {
                    if let Some((pk, pv)) = entry.split_once(':') {
                        if let (Some(idx), Ok(n)) =
                            (preset_index_from_key(pk), pv.trim().parse::<u32>())
                        {
                            if n > 0
                                && (meta.classic_preset_best_secs[idx] == 0
                                    || n < meta.classic_preset_best_secs[idx])
                            {
                                meta.classic_preset_best_secs[idx] = n;
                            }
                        }
                    }
                }
            }
            "classic_journey_level" => {
                recognized_keys += 1;
                if let Ok(n) = val.parse::<usize>() {
                    meta.classic_journey_level = n.max(1);
                }
            }
            "classic_journey_best_secs" => {
                recognized_keys += 1;
                if let Ok(n) = val.parse::<u32>() {
                    meta.classic_journey_best_secs = n;
                }
            }
            "classic_purist_stars" => {
                recognized_keys += 1;
                if let Ok(n) = val.parse::<usize>() {
                    meta.classic_purist_stars = n;
                }
            }
            "daily_last_day" => {
                recognized_keys += 1;
                if let Ok(n) = val.parse::<u64>() {
                    meta.daily_last_day = n;
                }
            }
            "daily_streak" => {
                recognized_keys += 1;
                if let Ok(n) = val.parse::<usize>() {
                    meta.daily_streak = n;
                }
            }
            "daily_best_secs" => {
                recognized_keys += 1;
                if let Ok(n) = val.parse::<u32>() {
                    meta.daily_best_secs = n;
                }
            }
            "ascension_wins" => {
                recognized_keys += 1;
                if let Ok(n) = val.parse::<usize>() {
                    meta.ascension_wins = n;
                }
            }
            "best_act" => {
                recognized_keys += 1;
                if let Ok(n) = val.parse::<usize>() {
                    meta.best_act = n.max(1);
                }
            }
            "best_combo" => {
                recognized_keys += 1;
                if let Ok(n) = val.parse::<i32>() {
                    meta.best_combo = n;
                }
            }
            "best_single_move" => {
                recognized_keys += 1;
                if let Ok(n) = val.parse::<i64>() {
                    meta.best_single_move = n;
                }
            }
            "total_joker_pairs" => {
                recognized_keys += 1;
                if let Ok(n) = val.parse::<usize>() {
                    meta.total_joker_pairs = n;
                }
            }
            "total_triplets" => {
                recognized_keys += 1;
                if let Ok(n) = val.parse::<usize>() {
                    meta.total_triplets = n;
                }
            }
            "best_coins" => {
                recognized_keys += 1;
                if let Ok(n) = val.parse::<i32>() {
                    meta.best_coins = n;
                }
            }
            "total_speed_pairs" => {
                recognized_keys += 1;
                if let Ok(n) = val.parse::<usize>() {
                    meta.total_speed_pairs = n;
                }
            }
            "total_spells_cast" => {
                recognized_keys += 1;
                if let Ok(n) = val.parse::<usize>() {
                    meta.total_spells_cast = n;
                }
            }
            "total_gold_pairs" => {
                recognized_keys += 1;
                if let Ok(n) = val.parse::<usize>() {
                    meta.total_gold_pairs = n;
                }
            }
            "best_jade_held" => {
                recognized_keys += 1;
                if let Ok(n) = val.parse::<usize>() {
                    meta.best_jade_held = n;
                }
            }
            "total_bosses_defeated" => {
                recognized_keys += 1;
                if let Ok(n) = val.parse::<usize>() {
                    meta.total_bosses_defeated = n;
                }
            }
            "boss_defeat_counts" => {
                recognized_keys += 1;
                for (i, part) in val.split(',').enumerate().take(7) {
                    if let Ok(n) = part.trim().parse::<usize>() {
                        meta.boss_defeat_counts[i] = meta.boss_defeat_counts[i].max(n);
                        if n > 0 && !meta.seen_boss_ids.contains(&(i as u8)) {
                            meta.seen_boss_ids.push(i as u8);
                        }
                    }
                }
            }
            "boss_best_scores" => {
                recognized_keys += 1;
                for (i, part) in val.split(',').enumerate().take(7) {
                    if let Ok(n) = part.trim().parse::<i64>() {
                        meta.boss_best_scores[i] = meta.boss_best_scores[i].max(n);
                    }
                }
            }
            "boss_defeats_map" => {
                recognized_keys += 1;
                for entry in val.split(',') {
                    if let Some((bk, bv)) = entry.split_once(':') {
                        if let (Some(id), Ok(n)) = (boss_id_from_token(bk), bv.trim().parse::<usize>()) {
                            let idx = id as usize;
                            meta.boss_defeat_counts[idx] = meta.boss_defeat_counts[idx].max(n);
                            if n > 0 && !meta.seen_boss_ids.contains(&id) {
                                meta.seen_boss_ids.push(id);
                            }
                        }
                    }
                }
            }
            "boss_best_scores_map" => {
                recognized_keys += 1;
                for entry in val.split(',') {
                    if let Some((bk, bv)) = entry.split_once(':') {
                        if let (Some(id), Ok(n)) = (boss_id_from_token(bk), bv.trim().parse::<i64>()) {
                            let idx = id as usize;
                            meta.boss_best_scores[idx] = meta.boss_best_scores[idx].max(n);
                        }
                    }
                }
            }
            "seen_talismans" => {
                recognized_keys += 1;
                for part in val.split(',') {
                    if let Some(t) = talisman_from_token(part) {
                        meta.mark_talisman(t);
                    }
                }
            }
            "seen_seals" => {
                recognized_keys += 1;
                for part in val.split(',') {
                    if let Some(s) = seal_from_token(part) {
                        meta.mark_seal(s);
                    }
                }
            }
            "seen_spells" => {
                recognized_keys += 1;
                for part in val.split(',') {
                    if let Some(sp) = spell_from_token(part) {
                        meta.mark_spell(sp);
                    }
                }
            }
            "seen_boss_ids" => {
                recognized_keys += 1;
                for part in val.split(',') {
                    if let Some(id) = boss_id_from_token(part) {
                        if !meta.seen_boss_ids.contains(&id) {
                            meta.seen_boss_ids.push(id);
                        }
                    }
                }
            }
            "ascension_tutorial_done" => {
                recognized_keys += 1;
                meta.ascension_tutorial_done = val == "1";
            }
            _ => {
                // Unknown future keys are safely ignored so downgrades/upgrades never lose data.
            }
        }
    }

    if recognized_keys == 0 {
        return None;
    }

    let migrated_from = if file_version < CURRENT_SAVE_VERSION && has_any_progress(&meta) {
        Some(file_version)
    } else {
        None
    };

    Some(LoadedSave {
        settings,
        sound_enabled,
        meta,
        migrated_from,
    })
}

#[cfg(target_arch = "wasm32")]
#[link(wasm_import_module = "env")]
unsafe extern "C" {
    fn mahjatro_save(ptr: *const u8, len: usize);
    fn mahjatro_load(ptr: *mut u8, max_len: usize) -> usize;
    fn mahjatro_export_save(ptr: *const u8, len: usize);
    fn mahjatro_request_import();
    fn mahjatro_take_imported(ptr: *mut u8, max_len: usize) -> usize;
    fn mahjatro_device_info() -> u32;
    fn mahjatro_save_run(ptr: *const u8, len: usize);
    fn mahjatro_load_run(ptr: *mut u8, max_len: usize) -> usize;
    fn mahjatro_clear_run();
    fn mahjatro_online_run_start(ptr: *const u8, len: usize);
    fn mahjatro_online_run_submit(ptr: *const u8, len: usize);
    fn mahjatro_take_cloud_merge(ptr: *mut u8, max_len: usize) -> usize;
    fn mahjatro_set_online_pill_visible(visible: u32);
    fn mahjatro_open_online_modal();
}

/// Non-blocking notification to the JS bridge when a Classic/Daily run starts.
/// Silently ignored when offline or not signed in.
pub fn notify_online_run_start(mode_json: &str) {
    #[cfg(target_arch = "wasm32")]
    unsafe {
        mahjatro_online_run_start(mode_json.as_ptr(), mode_json.len());
    }

    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = mode_json;
    }
}

/// Non-blocking submission of a recorded replay JSON payload to the JS bridge.
/// Silently ignored when offline or not signed in.
pub fn notify_online_run_submit(replay_json: &str) {
    #[cfg(target_arch = "wasm32")]
    unsafe {
        mahjatro_online_run_submit(replay_json.as_ptr(), replay_json.len());
    }

    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = replay_json;
    }
}

/// Shows or hides the HTML `#online-pill` overlay so it only appears on the Main Menu
/// and never overlaps in-game HUD buttons (`Parametres`, `Menu`, `Collection`, etc.).
pub fn set_online_pill_visible(visible: bool) {
    #[cfg(target_arch = "wasm32")]
    unsafe {
        mahjatro_set_online_pill_visible(if visible { 1 } else { 0 });
    }

    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = visible;
    }
}

/// Opens the HTML Online / Account / Cloud Save / Leaderboards modal from an in-game button.
pub fn open_online_modal() {
    #[cfg(target_arch = "wasm32")]
    unsafe {
        mahjatro_open_online_modal();
    }
}

/// Polls an incoming Cloud Save payload staged by the JS Online modal for lossless monotone merge.
pub fn poll_cloud_merge_save() -> Option<MetaProgress> {
    #[cfg(target_arch = "wasm32")]
    {
        let mut buf = vec![0u8; 24_576];
        let len = unsafe { mahjatro_take_cloud_merge(buf.as_mut_ptr(), buf.len()) };
        if len == 0 {
            return None;
        }
        buf.truncate(len.min(buf.len()));
        let text = String::from_utf8(buf).ok()?;
        let loaded = deserialize(&text)?;
        Some(loaded.meta)
    }

    #[cfg(not(target_arch = "wasm32"))]
    {
        None
    }
}

fn min_nonzero(a: u32, b: u32) -> u32 {
    match (a, b) {
        (0, x) | (x, 0) => x,
        (x, y) => x.min(y),
    }
}

/// Lossless monotone CRDT-like merge of two `MetaProgress` profiles (e.g., offline Chuwi + Cloud).
/// Never loses unlocks, keeps max counters/scores and min non-zero best times.
pub fn merge_meta_progress(local: &MetaProgress, remote: &MetaProgress) -> MetaProgress {
    let mut merged = local.clone();
    merged.classic_wins = merged.classic_wins.max(remote.classic_wins);
    for i in 0..12 {
        merged.classic_preset_wins[i] = merged.classic_preset_wins[i].max(remote.classic_preset_wins[i]);
        merged.classic_preset_best_secs[i] =
            min_nonzero(merged.classic_preset_best_secs[i], remote.classic_preset_best_secs[i]);
    }
    merged.classic_journey_level = merged.classic_journey_level.max(remote.classic_journey_level);
    merged.classic_journey_best_secs =
        min_nonzero(merged.classic_journey_best_secs, remote.classic_journey_best_secs);
    merged.classic_purist_stars = merged.classic_purist_stars.max(remote.classic_purist_stars);
    merged.daily_last_day = merged.daily_last_day.max(remote.daily_last_day);
    merged.daily_streak = merged.daily_streak.max(remote.daily_streak);
    merged.daily_best_secs = min_nonzero(merged.daily_best_secs, remote.daily_best_secs);
    merged.ascension_wins = merged.ascension_wins.max(remote.ascension_wins);
    merged.best_act = merged.best_act.max(remote.best_act);
    merged.best_combo = merged.best_combo.max(remote.best_combo);
    merged.best_single_move = merged.best_single_move.max(remote.best_single_move);
    merged.total_joker_pairs = merged.total_joker_pairs.max(remote.total_joker_pairs);
    merged.total_triplets = merged.total_triplets.max(remote.total_triplets);
    merged.best_coins = merged.best_coins.max(remote.best_coins);
    merged.total_speed_pairs = merged.total_speed_pairs.max(remote.total_speed_pairs);
    merged.total_spells_cast = merged.total_spells_cast.max(remote.total_spells_cast);
    merged.total_gold_pairs = merged.total_gold_pairs.max(remote.total_gold_pairs);
    merged.best_jade_held = merged.best_jade_held.max(remote.best_jade_held);
    merged.total_bosses_defeated = merged.total_bosses_defeated.max(remote.total_bosses_defeated);
    for i in 0..7 {
        merged.boss_defeat_counts[i] = merged.boss_defeat_counts[i].max(remote.boss_defeat_counts[i]);
        merged.boss_best_scores[i] = merged.boss_best_scores[i].max(remote.boss_best_scores[i]);
    }
    for &t in &remote.seen_talismans {
        merged.mark_talisman(t);
    }
    for &s in &remote.seen_seals {
        merged.mark_seal(s);
    }
    for &sp in &remote.seen_spells {
        merged.mark_spell(sp);
    }
    for &b in &remote.seen_boss_ids {
        if !merged.seen_boss_ids.contains(&b) {
            merged.seen_boss_ids.push(b);
        }
    }
    merged.ascension_tutorial_done =
        merged.ascension_tutorial_done || remote.ascension_tutorial_done;
    merged
}

/// Browser environment flags: bit 0 = touch, bit 1 = mobile UA, bit 2 = standalone PWA.
pub fn device_info_flags() -> u32 {
    #[cfg(target_arch = "wasm32")]
    unsafe {
        mahjatro_device_info()
    }

    #[cfg(not(target_arch = "wasm32"))]
    {
        0
    }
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

pub fn load_state() -> Option<LoadedSave> {
    #[cfg(target_arch = "wasm32")]
    {
        let mut buf = vec![0u8; 16_384];
        let len = unsafe { mahjatro_load(buf.as_mut_ptr(), buf.len()) };
        if len == 0 {
            return None;
        }
        buf.truncate(len.min(buf.len()));
        let text = String::from_utf8(buf).ok()?;
        let loaded = deserialize(&text)?;
        if loaded.migrated_from.is_some() {
            save_state(&loaded.settings, loaded.sound_enabled, &loaded.meta);
        }
        Some(loaded)
    }

    #[cfg(all(not(target_arch = "wasm32"), not(test)))]
    {
        let text = std::fs::read_to_string(".mahjatro_save").ok()?;
        let loaded = deserialize(&text)?;
        if loaded.migrated_from.is_some() {
            save_state(&loaded.settings, loaded.sound_enabled, &loaded.meta);
        }
        Some(loaded)
    }

    #[cfg(all(not(target_arch = "wasm32"), test))]
    {
        None
    }
}

pub fn export_save(settings: &VisualSettings, sound_enabled: bool, meta: &MetaProgress) -> &'static str {
    let data = serialize(settings, sound_enabled, meta);

    #[cfg(target_arch = "wasm32")]
    {
        unsafe {
            mahjatro_export_save(data.as_ptr(), data.len());
        }
        "Sauvegarde exportee (.txt + presse-papiers) !"
    }

    #[cfg(not(target_arch = "wasm32"))]
    {
        if std::fs::write("mahjatro_sauvegarde.txt", data).is_ok() {
            "Exporte vers mahjatro_sauvegarde.txt !"
        } else {
            "Echec de l'export local."
        }
    }
}

pub fn request_import_save() {
    #[cfg(target_arch = "wasm32")]
    unsafe {
        mahjatro_request_import();
    }

    #[cfg(not(target_arch = "wasm32"))]
    {
        if let Ok(text) = std::fs::read_to_string("mahjatro_sauvegarde.txt") {
            if let Ok(mut slot) = NATIVE_PENDING_IMPORT.lock() {
                *slot = Some(text);
            }
        } else if let Ok(mut slot) = NATIVE_PENDING_IMPORT.lock() {
            *slot = Some(String::new());
        }
    }
}

pub fn poll_imported_save() -> Option<Result<LoadedSave, &'static str>> {
    #[cfg(target_arch = "wasm32")]
    {
        let mut buf = vec![0u8; 16_384];
        let len = unsafe { mahjatro_take_imported(buf.as_mut_ptr(), buf.len()) };
        if len == 0 {
            return None;
        }
        buf.truncate(len.min(buf.len()));
        let Ok(text) = String::from_utf8(buf) else {
            return Some(Err("Fichier de sauvegarde illisible (UTF-8)."));
        };
        if let Some(loaded) = deserialize(&text) {
            save_state(&loaded.settings, loaded.sound_enabled, &loaded.meta);
            Some(Ok(loaded))
        } else {
            Some(Err("Fichier de sauvegarde invalide !"))
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    {
        let raw = NATIVE_PENDING_IMPORT.lock().ok()?.take()?;
        if raw.is_empty() {
            return Some(Err("Fichier mahjatro_sauvegarde.txt introuvable."));
        }
        if let Some(loaded) = deserialize(&raw) {
            save_state(&loaded.settings, loaded.sound_enabled, &loaded.meta);
            Some(Ok(loaded))
        } else {
            Some(Err("Fichier de sauvegarde invalide !"))
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SavedAscensionPhase {
    Playing,
    Shop,
}

#[derive(Clone, Debug)]
pub struct SavedRunSummary {
    pub starter: AscensionStarter,
    pub act: usize,
    pub round_in_act: usize,
    pub phase: SavedAscensionPhase,
    pub coins: i32,
    pub score: i64,
    pub target: i64,
    pub endless_mode: bool,
}

#[derive(Clone, Debug)]
pub struct SavedAscensionRun {
    pub phase: SavedAscensionPhase,
    pub starter: AscensionStarter,
    pub act: usize,
    pub round_in_act: usize,
    pub endless_mode: bool,
    pub run_complete_modal: bool,
    pub boss: Option<BossKind>,
    pub upcoming_boss: BossKind,
    pub defeated_boss_ids: Vec<u8>,
    pub coins: i32,
    pub last_payout_summary: String,
    pub score: i64,
    pub target: i64,
    pub speed_timer: f32,
    pub speed_max: f32,
    pub last_suit: Option<Suit>,
    pub combo_mult: i32,
    pub last_formula: String,
    pub suit_base_bonus: [i32; 6],
    pub suit_mult_bonus: [i32; 6],
    pub digit_base_bonus: [i32; 9],
    pub digit_mult_bonus: [i32; 9],
    pub bag_purge_cost: i32,
    pub bag: TileBag,
    pub talismans: Vec<(TalismanKind, u8)>,
    pub seals: Vec<RuleSealKind>,
    pub spells: Vec<SpellKind>,
    pub eclipse_next_move: bool,
    pub align_zen_moves: u8,
    pub boss_neutralized: bool,
    pub spell_cast_this_round: bool,
    pub run_spells_cast: usize,
    pub encre_bonus_base: i64,
    pub fourneau_bonus_mult: i64,
    pub horloge_bonus_mult: i64,
    pub suits_played_mask: u8,
    pub round_pairs_played: usize,
    pub voeu_double_talismans: bool,
    pub forge_pair_counter: usize,
    pub cascade_streak: i32,
    pub boss_phase2_triggered: bool,
    pub shop_items: Vec<ShopItem>,
    pub reroll_cost: i32,
    pub level_won: bool,
    pub rollback_used_in_act: bool,
    pub vouchers: Vec<RunVoucher>,
    pub stash: Vec<TileSpec>,
    pub board_tiles: Vec<BoardTile>,
    pub architect_slots: [Option<TileSpec>; ARCHITECT_COLS * ARCHITECT_ROWS],
    pub architect_draw_pile: Vec<TileSpec>,
    pub architect_hand: Vec<TileSpec>,
}

impl SavedAscensionRun {
    pub fn summary(&self) -> SavedRunSummary {
        SavedRunSummary {
            starter: self.starter,
            act: self.act,
            round_in_act: self.round_in_act,
            phase: self.phase,
            coins: self.coins,
            score: self.score,
            target: self.target,
            endless_mode: self.endless_mode,
        }
    }
}

fn suit_key(suit: Suit) -> &'static str {
    match suit {
        Suit::Bamboo => "Bamboo",
        Suit::Circle => "Circle",
        Suit::Character => "Character",
        Suit::Wind => "Wind",
        Suit::Dragon => "Dragon",
        Suit::Season => "Season",
    }
}

fn suit_from_key(tok: &str) -> Option<Suit> {
    match tok.trim() {
        "Bamboo" | "0" => Some(Suit::Bamboo),
        "Circle" | "1" => Some(Suit::Circle),
        "Character" | "2" => Some(Suit::Character),
        "Wind" | "3" => Some(Suit::Wind),
        "Dragon" | "4" => Some(Suit::Dragon),
        "Season" | "5" => Some(Suit::Season),
        _ => None,
    }
}

fn encode_tile_kind(kind: TileKind) -> String {
    match kind {
        TileKind::Bamboo(n) => format!("B{n}"),
        TileKind::Circle(n) => format!("C{n}"),
        TileKind::Character(n) => format!("K{n}"),
        TileKind::Wind(WindDir::East) => "WE".to_string(),
        TileKind::Wind(WindDir::South) => "WS".to_string(),
        TileKind::Wind(WindDir::West) => "WW".to_string(),
        TileKind::Wind(WindDir::North) => "WN".to_string(),
        TileKind::Dragon(DragonKind::Red) => "DR".to_string(),
        TileKind::Dragon(DragonKind::Green) => "DG".to_string(),
        TileKind::Dragon(DragonKind::Blue) => "DB".to_string(),
        TileKind::Season(n) => format!("S{n}"),
    }
}

fn decode_tile_kind(tok: &str) -> Option<TileKind> {
    match tok {
        "WE" => Some(TileKind::Wind(WindDir::East)),
        "WS" => Some(TileKind::Wind(WindDir::South)),
        "WW" => Some(TileKind::Wind(WindDir::West)),
        "WN" => Some(TileKind::Wind(WindDir::North)),
        "DR" => Some(TileKind::Dragon(DragonKind::Red)),
        "DG" => Some(TileKind::Dragon(DragonKind::Green)),
        "DB" => Some(TileKind::Dragon(DragonKind::Blue)),
        _ => {
            let mut chars = tok.chars();
            let prefix = chars.next()?;
            let n = chars.as_str().parse::<u8>().ok()?;
            match prefix {
                'B' if (1..=9).contains(&n) => Some(TileKind::Bamboo(n)),
                'C' if (1..=9).contains(&n) => Some(TileKind::Circle(n)),
                'K' if (1..=9).contains(&n) => Some(TileKind::Character(n)),
                'S' if (1..=4).contains(&n) => Some(TileKind::Season(n)),
                _ => None,
            }
        }
    }
}

fn encode_material(mat: TileMaterial) -> char {
    match mat {
        TileMaterial::Normal => 'N',
        TileMaterial::Gold => 'G',
        TileMaterial::Jade => 'J',
        TileMaterial::Joker => 'K',
        TileMaterial::Stone => 'S',
        TileMaterial::Glass => 'V',
        TileMaterial::Bomb => 'B',
        TileMaterial::Prism => 'P',
    }
}

fn decode_material(ch: char) -> Option<TileMaterial> {
    match ch {
        'N' => Some(TileMaterial::Normal),
        'G' => Some(TileMaterial::Gold),
        'J' => Some(TileMaterial::Jade),
        'K' => Some(TileMaterial::Joker),
        'S' => Some(TileMaterial::Stone),
        'V' => Some(TileMaterial::Glass),
        'B' => Some(TileMaterial::Bomb),
        'P' => Some(TileMaterial::Prism),
        _ => None,
    }
}

fn encode_tile_spec(spec: TileSpec) -> String {
    format!("{}{}", encode_tile_kind(spec.kind), encode_material(spec.material))
}

fn decode_tile_spec(tok: &str) -> Option<TileSpec> {
    let tok = tok.trim();
    if tok.len() < 3 {
        return None;
    }
    let mat_ch = tok.chars().last()?;
    let kind_str = &tok[..tok.len() - mat_ch.len_utf8()];
    Some(TileSpec {
        kind: decode_tile_kind(kind_str)?,
        material: decode_material(mat_ch)?,
    })
}

fn encode_boss(boss: BossKind) -> String {
    match boss {
        BossKind::BrouillardJade => "BrouillardJade".to_string(),
        BossKind::VentContraire(suit) => format!("VentContraire:{}", suit_key(suit)),
        BossKind::TaxeImperiale => "TaxeImperiale".to_string(),
        BossKind::CoupureCombo => "CoupureCombo".to_string(),
        BossKind::OeilDeVerite => "OeilDeVerite".to_string(),
        BossKind::SceauDuSilence => "SceauDuSilence".to_string(),
        BossKind::DevoreurFamille => "DevoreurFamille".to_string(),
    }
}

fn decode_boss(tok: &str) -> Option<BossKind> {
    let tok = tok.trim();
    if let Some((kind, arg)) = tok.split_once(':') {
        if kind == "VentContraire" {
            return Some(BossKind::VentContraire(suit_from_key(arg)?));
        }
        return None;
    }
    match tok {
        "BrouillardJade" => Some(BossKind::BrouillardJade),
        "TaxeImperiale" => Some(BossKind::TaxeImperiale),
        "CoupureCombo" => Some(BossKind::CoupureCombo),
        "OeilDeVerite" => Some(BossKind::OeilDeVerite),
        "SceauDuSilence" => Some(BossKind::SceauDuSilence),
        "DevoreurFamille" => Some(BossKind::DevoreurFamille),
        _ => None,
    }
}

fn encode_shop_item(item: &ShopItem) -> String {
    let offer = match item.offer {
        ShopOffer::SuitBoost { suit, add_base, add_mult } => {
            format!("SuitBoost:{}:{add_base}:{add_mult}", suit_key(suit))
        }
        ShopOffer::DigitBoost { digit, add_base, add_mult } => {
            format!("DigitBoost:{digit}:{add_base}:{add_mult}")
        }
        ShopOffer::Talisman(t, lv) => format!("Talisman:{}:{lv}", talisman_key(t)),
        ShopOffer::RuleSeal(s) => format!("RuleSeal:{}", seal_key(s)),
        ShopOffer::Spell(sp) => format!("Spell:{}", spell_key(sp)),
        ShopOffer::Voucher(v) => format!("Voucher:{}", v.key()),
        ShopOffer::UpgradeBagGold => "UpgradeBagGold".to_string(),
        ShopOffer::UpgradeBagJade => "UpgradeBagJade".to_string(),
        ShopOffer::UpgradeBagGlass => "UpgradeBagGlass".to_string(),
        ShopOffer::UpgradeBagBomb => "UpgradeBagBomb".to_string(),
        ShopOffer::UpgradeBagPrism => "UpgradeBagPrism".to_string(),
        ShopOffer::AddJokerPair => "AddJokerPair".to_string(),
        ShopOffer::PruneBag { remove, focus } => {
            format!("PruneBag:{}:{}", suit_key(remove), suit_key(focus))
        }
        ShopOffer::SwitchDigit { remove, focus } => format!("SwitchDigit:{remove}:{focus}"),
        ShopOffer::PurgeDigit { digit } => format!("PurgeDigit:{digit}"),
    };
    format!("{}|{}|{}", offer, item.price, u8::from(item.sold))
}

fn decode_shop_item(tok: &str) -> Option<ShopItem> {
    let mut parts = tok.trim().split('|');
    let offer_s = parts.next()?;
    let price = parts.next()?.parse::<i32>().ok()?;
    let sold = parts.next()? == "1";
    let segs: Vec<&str> = offer_s.split(':').collect();
    let offer = match segs.as_slice() {
        ["SuitBoost", s, b, m] => ShopOffer::SuitBoost {
            suit: suit_from_key(s)?,
            add_base: b.parse().ok()?,
            add_mult: m.parse().ok()?,
        },
        ["DigitBoost", d, b, m] => ShopOffer::DigitBoost {
            digit: d.parse::<u8>().ok()?.clamp(1, 9),
            add_base: b.parse().ok()?,
            add_mult: m.parse().ok()?,
        },
        ["Talisman", t, lv] => {
            ShopOffer::Talisman(talisman_from_token(t)?, lv.parse::<u8>().ok()?.clamp(1, 3))
        }
        ["RuleSeal", s] => ShopOffer::RuleSeal(seal_from_token(s)?),
        ["Spell", sp] => ShopOffer::Spell(spell_from_token(sp)?),
        ["Voucher", v] => ShopOffer::Voucher(RunVoucher::from_key(v)?),
        ["UpgradeBagGold"] => ShopOffer::UpgradeBagGold,
        ["UpgradeBagJade"] => ShopOffer::UpgradeBagJade,
        ["UpgradeBagGlass"] => ShopOffer::UpgradeBagGlass,
        ["UpgradeBagBomb"] => ShopOffer::UpgradeBagBomb,
        ["UpgradeBagPrism"] => ShopOffer::UpgradeBagPrism,
        ["AddJokerPair"] => ShopOffer::AddJokerPair,
        ["PruneBag", r, f] => ShopOffer::PruneBag {
            remove: suit_from_key(r)?,
            focus: suit_from_key(f)?,
        },
        ["SwitchDigit", r, f] => ShopOffer::SwitchDigit {
            remove: r.parse::<u8>().ok()?.clamp(1, 9),
            focus: f.parse::<u8>().ok()?.clamp(1, 9),
        },
        ["PurgeDigit", d] => ShopOffer::PurgeDigit {
            digit: d.parse::<u8>().ok()?.clamp(1, 9),
        },
        _ => return None,
    };
    Some(ShopItem { offer, price, sold })
}

fn sanitize_single_line(s: &str) -> String {
    s.replace(['\n', '\r'], " ")
}

pub fn serialize_run(run: &SavedAscensionRun) -> String {
    let phase = match run.phase {
        SavedAscensionPhase::Playing => "Playing",
        SavedAscensionPhase::Shop => "Shop",
    };
    let boss = run.boss.map_or_else(String::new, encode_boss);
    let defeated = run
        .defeated_boss_ids
        .iter()
        .map(|id| id.to_string())
        .collect::<Vec<_>>()
        .join(",");
    let last_suit = run.last_suit.map_or_else(String::new, |s| suit_key(s).to_string());
    let join_i32 = |arr: &[i32]| -> String {
        arr.iter().map(|n| n.to_string()).collect::<Vec<_>>().join(",")
    };
    let bag_pairs = run
        .bag
        .pairs
        .iter()
        .map(|&(a, b)| format!("{}-{}", encode_tile_spec(a), encode_tile_spec(b)))
        .collect::<Vec<_>>()
        .join(",");
    let talismans = run
        .talismans
        .iter()
        .map(|&(t, lv)| format!("{}:{lv}", talisman_key(t)))
        .collect::<Vec<_>>()
        .join(",");
    let seals = run
        .seals
        .iter()
        .map(|&s| seal_key(s))
        .collect::<Vec<_>>()
        .join(",");
    let spells = run
        .spells
        .iter()
        .map(|&sp| spell_key(sp))
        .collect::<Vec<_>>()
        .join(",");
    let vouchers_s = run
        .vouchers
        .iter()
        .map(|v| v.key())
        .collect::<Vec<_>>()
        .join(",");
    let stash_s = run
        .stash
        .iter()
        .map(|&s| encode_tile_spec(s))
        .collect::<Vec<_>>()
        .join(",");
    let shop_items = run
        .shop_items
        .iter()
        .map(encode_shop_item)
        .collect::<Vec<_>>()
        .join(";");
    let board_tiles = run
        .board_tiles
        .iter()
        .map(|t| {
            format!(
                "{},{},{},{},{}",
                t.pos.x,
                t.pos.y,
                t.pos.z,
                encode_tile_spec(t.spec()),
                u8::from(t.active)
            )
        })
        .collect::<Vec<_>>()
        .join(";");
    let arch_slots = run
        .architect_slots
        .iter()
        .map(|opt| opt.map_or_else(|| "-".to_string(), encode_tile_spec))
        .collect::<Vec<_>>()
        .join(",");
    let arch_draw = run
        .architect_draw_pile
        .iter()
        .map(|&s| encode_tile_spec(s))
        .collect::<Vec<_>>()
        .join(",");
    let arch_hand = run
        .architect_hand
        .iter()
        .map(|&s| encode_tile_spec(s))
        .collect::<Vec<_>>()
        .join(",");

    format!(
        "run_save_version=1\n\
         phase={phase}\n\
         starter={}\n\
         act={}\n\
         round_in_act={}\n\
         endless_mode={}\n\
         run_complete_modal={}\n\
         boss={boss}\n\
         upcoming_boss={}\n\
         defeated_boss_ids={defeated}\n\
         coins={}\n\
         last_payout_summary={}\n\
         score={}\n\
         target={}\n\
         speed_timer={}\n\
         speed_max={}\n\
         last_suit={last_suit}\n\
         combo_mult={}\n\
         last_formula={}\n\
         suit_base_bonus={}\n\
         suit_mult_bonus={}\n\
         digit_base_bonus={}\n\
         digit_mult_bonus={}\n\
         bag_purge_cost={}\n\
         bag_pairs={bag_pairs}\n\
         talismans={talismans}\n\
         seals={seals}\n\
         spells={spells}\n\
         eclipse_next_move={}\n\
         align_zen_moves={}\n\
         boss_neutralized={}\n\
         spell_cast_this_round={}\n\
         run_spells_cast={}\n\
         encre_bonus_base={}\n\
         fourneau_bonus_mult={}\n\
         horloge_bonus_mult={}\n\
         suits_played_mask={}\n\
         round_pairs_played={}\n\
         voeu_double_talismans={}\n\
         forge_pair_counter={}\n\
         cascade_streak={}\n\
         boss_phase2_triggered={}\n\
         shop_items={shop_items}\n\
         reroll_cost={}\n\
         level_won={}\n\
         rollback_used_in_act={}\n\
         vouchers={vouchers_s}\n\
         stash={stash_s}\n\
         board_tiles={board_tiles}\n\
         architect_slots={arch_slots}\n\
         architect_draw_pile={arch_draw}\n\
         architect_hand={arch_hand}\n",
        run.starter.key(),
        run.act,
        run.round_in_act,
        u8::from(run.endless_mode),
        u8::from(run.run_complete_modal),
        encode_boss(run.upcoming_boss),
        run.coins,
        sanitize_single_line(&run.last_payout_summary),
        run.score,
        run.target,
        run.speed_timer,
        run.speed_max,
        run.combo_mult,
        sanitize_single_line(&run.last_formula),
        join_i32(&run.suit_base_bonus),
        join_i32(&run.suit_mult_bonus),
        join_i32(&run.digit_base_bonus),
        join_i32(&run.digit_mult_bonus),
        run.bag_purge_cost,
        u8::from(run.eclipse_next_move),
        run.align_zen_moves,
        u8::from(run.boss_neutralized),
        u8::from(run.spell_cast_this_round),
        run.run_spells_cast,
        run.encre_bonus_base,
        run.fourneau_bonus_mult,
        run.horloge_bonus_mult,
        run.suits_played_mask,
        run.round_pairs_played,
        u8::from(run.voeu_double_talismans),
        run.forge_pair_counter,
        run.cascade_streak,
        u8::from(run.boss_phase2_triggered),
        run.reroll_cost,
        u8::from(run.level_won),
        u8::from(run.rollback_used_in_act),
    )
}

pub fn deserialize_run(raw: &str) -> Option<SavedAscensionRun> {
    let mut version: Option<u32> = None;
    let mut phase = SavedAscensionPhase::Playing;
    let mut starter: Option<AscensionStarter> = None;
    let mut act = 1usize;
    let mut round_in_act = 1usize;
    let mut endless_mode = false;
    let mut run_complete_modal = false;
    let mut boss: Option<BossKind> = None;
    let mut upcoming_boss = BossKind::BrouillardJade;
    let mut defeated_boss_ids = Vec::new();
    let mut coins = 5i32;
    let mut last_payout_summary = String::new();
    let mut score = 0i64;
    let mut target = 300i64;
    let mut speed_timer = 4.0f32;
    let mut speed_max = 4.0f32;
    let mut last_suit: Option<Suit> = None;
    let mut combo_mult = 1i32;
    let mut last_formula = String::from("0 x 1 = 0");
    let mut suit_base_bonus = [0i32; 6];
    let mut suit_mult_bonus = [0i32; 6];
    let mut digit_base_bonus = [0i32; 9];
    let mut digit_mult_bonus = [0i32; 9];
    let mut bag_purge_cost = 4i32;
    let mut bag_pairs = Vec::new();
    let mut talismans = Vec::new();
    let mut seals = Vec::new();
    let mut spells = Vec::new();
    let mut eclipse_next_move = false;
    let mut align_zen_moves = 0u8;
    let mut boss_neutralized = false;
    let mut spell_cast_this_round = false;
    let mut run_spells_cast = 0usize;
    let mut encre_bonus_base = 0i64;
    let mut fourneau_bonus_mult = 0i64;
    let mut horloge_bonus_mult = 0i64;
    let mut suits_played_mask = 0u8;
    let mut round_pairs_played = 0usize;
    let mut voeu_double_talismans = false;
    let mut forge_pair_counter = 0usize;
    let mut cascade_streak = 0i32;
    let mut boss_phase2_triggered = false;
    let mut rollback_used_in_act = false;
    let mut vouchers: Vec<RunVoucher> = Vec::new();
    let mut stash: Vec<TileSpec> = Vec::new();
    let mut shop_items = Vec::new();
    let mut reroll_cost = 2i32;
    let mut level_won = false;
    let mut board_tiles = Vec::new();
    let mut architect_slots = [None; ARCHITECT_COLS * ARCHITECT_ROWS];
    let mut architect_draw_pile = Vec::new();
    let mut architect_hand = Vec::new();

    for line in raw.lines() {
        let Some((key, val)) = line.split_once('=') else {
            continue;
        };
        let key = key.trim();
        let val = val.trim();
        match key {
            "run_save_version" => version = val.parse().ok(),
            "phase" => {
                phase = match val {
                    "Shop" => SavedAscensionPhase::Shop,
                    "Playing" => SavedAscensionPhase::Playing,
                    _ => return None,
                };
            }
            "starter" => starter = AscensionStarter::from_key(val),
            "act" => act = val.parse::<usize>().ok()?.max(1),
            "round_in_act" => round_in_act = val.parse::<usize>().ok()?.clamp(1, 3),
            "endless_mode" => endless_mode = val == "1",
            "run_complete_modal" => run_complete_modal = val == "1",
            "boss" => {
                boss = if val.is_empty() { None } else { Some(decode_boss(val)?) };
            }
            "upcoming_boss" => {
                if !val.is_empty() {
                    upcoming_boss = decode_boss(val)?;
                }
            }
            "defeated_boss_ids" => {
                for p in val.split(',') {
                    if let Ok(id) = p.trim().parse::<u8>() {
                        if id < 6 && !defeated_boss_ids.contains(&id) {
                            defeated_boss_ids.push(id);
                        }
                    }
                }
            }
            "coins" => coins = val.parse().ok()?,
            "last_payout_summary" => last_payout_summary = val.to_string(),
            "score" => score = val.parse().ok()?,
            "target" => target = val.parse::<i64>().ok()?.max(1),
            "speed_timer" => speed_timer = val.parse::<f32>().ok()?.max(0.0),
            "speed_max" => speed_max = val.parse::<f32>().ok()?.max(0.1),
            "last_suit" => {
                last_suit = if val.is_empty() { None } else { suit_from_key(val) };
            }
            "combo_mult" => combo_mult = val.parse::<i32>().ok()?.max(1),
            "last_formula" => last_formula = val.to_string(),
            "suit_base_bonus" => {
                for (i, p) in val.split(',').enumerate().take(6) {
                    if let Ok(n) = p.trim().parse() {
                        suit_base_bonus[i] = n;
                    }
                }
            }
            "suit_mult_bonus" => {
                for (i, p) in val.split(',').enumerate().take(6) {
                    if let Ok(n) = p.trim().parse() {
                        suit_mult_bonus[i] = n;
                    }
                }
            }
            "digit_base_bonus" => {
                for (i, p) in val.split(',').enumerate().take(9) {
                    if let Ok(n) = p.trim().parse() {
                        digit_base_bonus[i] = n;
                    }
                }
            }
            "digit_mult_bonus" => {
                for (i, p) in val.split(',').enumerate().take(9) {
                    if let Ok(n) = p.trim().parse() {
                        digit_mult_bonus[i] = n;
                    }
                }
            }
            "bag_purge_cost" => bag_purge_cost = val.parse::<i32>().ok()?.max(1),
            "bag_pairs" => {
                if !val.is_empty() {
                    for part in val.split(',') {
                        let (a, b) = part.split_once('-')?;
                        bag_pairs.push((decode_tile_spec(a)?, decode_tile_spec(b)?));
                    }
                }
            }
            "talismans" => {
                if !val.is_empty() {
                    for part in val.split(',') {
                        if let Some((tk, lv)) = part.split_once(':') {
                            if let (Some(t), Ok(lv_n)) = (talisman_from_token(tk), lv.trim().parse::<u8>()) {
                                talismans.push((t, lv_n.clamp(1, 3)));
                            }
                        }
                    }
                }
            }
            "seals" => {
                if !val.is_empty() {
                    for part in val.split(',') {
                        if let Some(s) = seal_from_token(part) {
                            seals.push(s);
                        }
                    }
                }
            }
            "spells" => {
                if !val.is_empty() {
                    for part in val.split(',') {
                        if let Some(sp) = spell_from_token(part) {
                            spells.push(sp);
                        }
                    }
                }
            }
            "eclipse_next_move" => eclipse_next_move = val == "1",
            "align_zen_moves" => align_zen_moves = val.parse().unwrap_or(0),
            "boss_neutralized" => boss_neutralized = val == "1",
            "spell_cast_this_round" => spell_cast_this_round = val == "1",
            "run_spells_cast" => run_spells_cast = val.parse().unwrap_or(0),
            "encre_bonus_base" => encre_bonus_base = val.parse().unwrap_or(0),
            "fourneau_bonus_mult" => fourneau_bonus_mult = val.parse().unwrap_or(0),
            "horloge_bonus_mult" => horloge_bonus_mult = val.parse().unwrap_or(0),
            "suits_played_mask" => suits_played_mask = val.parse().unwrap_or(0),
            "round_pairs_played" => round_pairs_played = val.parse().unwrap_or(0),
            "voeu_double_talismans" => voeu_double_talismans = val == "1",
            "forge_pair_counter" => forge_pair_counter = val.parse().unwrap_or(0),
            "cascade_streak" => cascade_streak = val.parse().unwrap_or(0),
            "boss_phase2_triggered" => boss_phase2_triggered = val == "1",
            "shop_items" => {
                if !val.is_empty() {
                    for part in val.split(';') {
                        if let Some(it) = decode_shop_item(part) {
                            shop_items.push(it);
                        }
                    }
                }
            }
            "reroll_cost" => reroll_cost = val.parse::<i32>().ok()?.max(1),
            "level_won" => level_won = val == "1",
            "board_tiles" => {
                if !val.is_empty() {
                    for part in val.split(';') {
                        let fields: Vec<&str> = part.split(',').collect();
                        if fields.len() != 5 {
                            return None;
                        }
                        let spec = decode_tile_spec(fields[3])?;
                        board_tiles.push(BoardTile {
                            pos: TilePos {
                                x: fields[0].parse().ok()?,
                                y: fields[1].parse().ok()?,
                                z: fields[2].parse().ok()?,
                            },
                            kind: spec.kind,
                            material: spec.material,
                            active: fields[4] == "1",
                        });
                    }
                }
            }
            "architect_slots" => {
                if !val.is_empty() {
                    for (i, part) in val.split(',').enumerate().take(ARCHITECT_COLS * ARCHITECT_ROWS) {
                        let p = part.trim();
                        architect_slots[i] = if p == "-" || p.is_empty() {
                            None
                        } else {
                            Some(decode_tile_spec(p)?)
                        };
                    }
                }
            }
            "architect_draw_pile" => {
                if !val.is_empty() {
                    for part in val.split(',') {
                        architect_draw_pile.push(decode_tile_spec(part)?);
                    }
                }
            }
            "architect_hand" => {
                if !val.is_empty() {
                    for part in val.split(',') {
                        architect_hand.push(decode_tile_spec(part)?);
                    }
                }
            }
            "rollback_used_in_act" => {
                rollback_used_in_act = val == "1";
            }
            "vouchers" => {
                if !val.is_empty() {
                    for part in val.split(',') {
                        if let Some(v) = RunVoucher::from_key(part) {
                            if !vouchers.contains(&v) {
                                vouchers.push(v);
                            }
                        }
                    }
                }
            }
            "stash" => {
                if !val.is_empty() {
                    for part in val.split(',') {
                        if let Some(sp) = decode_tile_spec(part) {
                            stash.push(sp);
                        }
                    }
                }
            }
            _ => {}
        }
    }

    if version != Some(1) {
        return None;
    }
    let starter = starter?;
    if bag_pairs.is_empty() {
        return None;
    }
    if phase == SavedAscensionPhase::Playing && starter != AscensionStarter::Architecte && board_tiles.is_empty() {
        return None;
    }

    Some(SavedAscensionRun {
        phase,
        starter,
        act,
        round_in_act,
        endless_mode,
        run_complete_modal,
        boss,
        upcoming_boss,
        defeated_boss_ids,
        coins,
        last_payout_summary,
        score,
        target,
        speed_timer,
        speed_max,
        last_suit,
        combo_mult,
        last_formula,
        suit_base_bonus,
        suit_mult_bonus,
        digit_base_bonus,
        digit_mult_bonus,
        bag_purge_cost,
        bag: TileBag { pairs: bag_pairs },
        talismans,
        seals,
        spells,
        eclipse_next_move,
        align_zen_moves,
        boss_neutralized,
        spell_cast_this_round,
        run_spells_cast,
        encre_bonus_base,
        fourneau_bonus_mult,
        horloge_bonus_mult,
        suits_played_mask,
        round_pairs_played,
        voeu_double_talismans,
        forge_pair_counter,
        cascade_streak,
        boss_phase2_triggered,
        shop_items,
        reroll_cost,
        level_won,
        rollback_used_in_act,
        vouchers,
        stash,
        board_tiles,
        architect_slots,
        architect_draw_pile,
        architect_hand,
    })
}

pub fn save_active_run(run: &SavedAscensionRun) {
    let data = serialize_run(run);

    #[cfg(target_arch = "wasm32")]
    unsafe {
        mahjatro_save_run(data.as_ptr(), data.len());
    }

    #[cfg(all(not(target_arch = "wasm32"), not(test)))]
    {
        let _ = std::fs::write(".mahjatro_run", data);
    }

    #[cfg(all(not(target_arch = "wasm32"), test))]
    {
        let _ = data;
    }
}

pub fn load_active_run() -> Option<SavedAscensionRun> {
    #[cfg(target_arch = "wasm32")]
    {
        let mut buf = vec![0u8; 65_536];
        let len = unsafe { mahjatro_load_run(buf.as_mut_ptr(), buf.len()) };
        if len == 0 {
            return None;
        }
        buf.truncate(len.min(buf.len()));
        let text = String::from_utf8(buf).ok()?;
        deserialize_run(&text)
    }

    #[cfg(all(not(target_arch = "wasm32"), not(test)))]
    {
        let text = std::fs::read_to_string(".mahjatro_run").ok()?;
        deserialize_run(&text)
    }

    #[cfg(all(not(target_arch = "wasm32"), test))]
    {
        None
    }
}

pub fn clear_active_run() {
    #[cfg(target_arch = "wasm32")]
    unsafe {
        mahjatro_clear_run();
    }

    #[cfg(all(not(target_arch = "wasm32"), not(test)))]
    {
        let _ = std::fs::remove_file(".mahjatro_run");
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
        settings.fast_scoring = true;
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
        meta.total_spells_cast = 11;
        meta.total_gold_pairs = 14;
        meta.best_jade_held = 5;
        meta.total_bosses_defeated = 4;
        meta.boss_defeat_counts[0] = 2;
        meta.boss_best_scores[0] = 1_450;
        meta.boss_defeat_counts[4] = 1;
        meta.boss_best_scores[4] = 12_800;
        meta.mark_talisman(TalismanKind::DragonEmpereur);
        meta.mark_talisman(TalismanKind::CouronneChaos);
        meta.mark_talisman(TalismanKind::CopisteImperial);
        meta.mark_talisman(TalismanKind::MiroirImperial);
        meta.mark_seal(RuleSealKind::SceauResonance);
        meta.mark_spell(SpellKind::VoeuImperial);
        meta.mark_seal(RuleSealKind::Trio);
        meta.mark_seal(RuleSealKind::SceauVortex);
        meta.mark_spell(SpellKind::EclipseRouge);
        meta.mark_spell(SpellKind::BriseBoss);
        meta.seen_boss_ids.push(4);

        let raw = serialize(&settings, false, &meta);
        assert!(raw.starts_with("save_version=2\n"));
        assert!(raw.contains("CopisteImperial"));
        assert!(raw.contains("MiroirImperial"));
        assert!(raw.contains("SceauResonance"));
        assert!(raw.contains("VoeuImperial"));
        assert!(raw.contains("fast_scoring=1"));
        assert!(raw.contains("SceauVortex"));
        assert!(raw.contains("EclipseRouge"));
        assert!(raw.contains("classic_preset_wins_map="));

        let loaded = deserialize(&raw).expect("valid v2 save");
        assert_eq!(loaded.migrated_from, None);
        let (s2, snd2, m2) = (loaded.settings, loaded.sound_enabled, loaded.meta);
        assert_eq!(s2.digit_size, DigitSize::ExtraLarge);
        assert!(s2.high_contrast_blocked);
        assert!(s2.fast_scoring);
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
        assert_eq!(m2.total_spells_cast, 11);
        assert_eq!(m2.total_gold_pairs, 14);
        assert_eq!(m2.best_jade_held, 5);
        assert_eq!(m2.total_bosses_defeated, 4);
        assert_eq!(m2.boss_defeat_counts[0], 2);
        assert_eq!(m2.boss_best_scores[0], 1_450);
        assert_eq!(m2.boss_defeat_counts[4], 1);
        assert_eq!(m2.boss_best_scores[4], 12_800);
        assert!(m2.has_boss(0));
        assert!(m2.seen_talismans.contains(&TalismanKind::DragonEmpereur));
        assert!(m2.seen_talismans.contains(&TalismanKind::CouronneChaos));
        assert!(m2.seen_talismans.contains(&TalismanKind::CopisteImperial));
        assert!(m2.seen_talismans.contains(&TalismanKind::MiroirImperial));
        assert!(m2.seen_seals.contains(&RuleSealKind::SceauResonance));
        assert!(m2.seen_spells.contains(&SpellKind::VoeuImperial));
        assert!(m2.seen_seals.contains(&RuleSealKind::Trio));
        assert!(m2.seen_seals.contains(&RuleSealKind::SceauVortex));
        assert!(m2.seen_spells.contains(&SpellKind::EclipseRouge));
        assert!(m2.seen_spells.contains(&SpellKind::BriseBoss));
        assert!(m2.has_boss(4));
    }

    #[test]
    fn migrates_legacy_v1_numeric_save_losslessly() {
        let legacy = "\
digit_size=1
sound_enabled=1
classic_wins=4
classic_preset_wins=1,2,0,1
classic_journey_level=6
best_act=3
best_combo=8
seen_talismans=0,6,18
seen_seals=2,3
seen_boss_ids=0,4
";
        let loaded = deserialize(legacy).expect("legacy v1 should migrate cleanly");
        assert_eq!(loaded.migrated_from, Some(1));
        assert_eq!(loaded.meta.classic_wins, 4);
        assert_eq!(loaded.meta.classic_preset_wins[0], 1);
        assert_eq!(loaded.meta.classic_preset_wins[1], 2);
        assert_eq!(loaded.meta.classic_preset_wins[3], 1);
        assert_eq!(loaded.meta.classic_journey_level, 6);
        assert_eq!(loaded.meta.best_act, 3);
        assert_eq!(loaded.meta.best_combo, 8);
        assert!(loaded.meta.seen_talismans.contains(&TalismanKind::JadePur));
        assert!(loaded.meta.seen_talismans.contains(&TalismanKind::DragonEmpereur));
        assert!(loaded.meta.seen_talismans.contains(&TalismanKind::CouronneChaos));
        assert!(loaded.meta.seen_seals.contains(&RuleSealKind::Miroir));
        assert!(loaded.meta.seen_seals.contains(&RuleSealKind::Trio));
        assert!(loaded.meta.has_boss(0));
        assert!(loaded.meta.has_boss(4));
    }

    #[test]
    fn ignores_unknown_future_tokens_and_rejects_garbage() {
        let future_save = "\
save_version=2
future_feature_flag=999
classic_wins=3
seen_talismans=JadePur,TalismanDuFuturXYZ,CopisteImperial
seen_seals=SceauVortex,SceauImaginaire
seen_spells=EclipseRouge,SortInconnu
";
        let loaded = deserialize(future_save).expect("future tokens should be ignored safely");
        assert_eq!(loaded.migrated_from, None);
        assert_eq!(loaded.meta.classic_wins, 3);
        assert_eq!(loaded.meta.seen_talismans.len(), 2);
        assert_eq!(loaded.meta.seen_seals.len(), 1);
        assert_eq!(loaded.meta.seen_spells.len(), 1);

        assert!(deserialize("bonjour ceci n'est pas une sauvegarde").is_none());
    }

    #[test]
    fn roundtrip_active_run_serialization() {
        let mut bag_pairs = Vec::new();
        bag_pairs.push((
            TileSpec { kind: TileKind::Bamboo(5), material: TileMaterial::Gold },
            TileSpec { kind: TileKind::Bamboo(5), material: TileMaterial::Gold },
        ));
        bag_pairs.push((
            TileSpec { kind: TileKind::Dragon(DragonKind::Red), material: TileMaterial::Joker },
            TileSpec { kind: TileKind::Season(2), material: TileMaterial::Jade },
        ));
        let tiles = vec![
            BoardTile {
                pos: TilePos { x: 0, y: 0, z: 0 },
                kind: TileKind::Bamboo(5),
                material: TileMaterial::Gold,
                active: true,
            },
            BoardTile {
                pos: TilePos { x: 2, y: 0, z: 1 },
                kind: TileKind::Wind(WindDir::West),
                material: TileMaterial::Normal,
                active: false,
            },
        ];
        let shop_items = vec![
            ShopItem { offer: ShopOffer::SuitBoost { suit: Suit::Bamboo, add_base: 15, add_mult: 1 }, price: 4, sold: false },
            ShopItem { offer: ShopOffer::DigitBoost { digit: 7, add_base: 20, add_mult: 2 }, price: 5, sold: true },
            ShopItem { offer: ShopOffer::Talisman(TalismanKind::CopisteImperial, 2), price: 11, sold: false },
            ShopItem { offer: ShopOffer::RuleSeal(RuleSealKind::SceauVortex), price: 9, sold: false },
            ShopItem { offer: ShopOffer::Spell(SpellKind::EclipseRouge), price: 6, sold: false },
            ShopItem { offer: ShopOffer::UpgradeBagGold, price: 5, sold: false },
            ShopItem { offer: ShopOffer::UpgradeBagJade, price: 5, sold: false },
            ShopItem { offer: ShopOffer::AddJokerPair, price: 7, sold: false },
            ShopItem { offer: ShopOffer::PruneBag { remove: Suit::Circle, focus: Suit::Bamboo }, price: 4, sold: false },
            ShopItem { offer: ShopOffer::SwitchDigit { remove: 2, focus: 9 }, price: 4, sold: false },
            ShopItem { offer: ShopOffer::PurgeDigit { digit: 3 }, price: 5, sold: false },
        ];
        let mut run = SavedAscensionRun {
            phase: SavedAscensionPhase::Playing,
            starter: AscensionStarter::SablierVent,
            act: 2,
            round_in_act: 3,
            endless_mode: false,
            run_complete_modal: false,
            boss: Some(BossKind::VentContraire(Suit::Bamboo)),
            upcoming_boss: BossKind::OeilDeVerite,
            defeated_boss_ids: vec![0, 2],
            coins: 14,
            last_payout_summary: "+10 Pieces (8 base)".to_string(),
            score: 1234,
            target: 3000,
            speed_timer: 2.5,
            speed_max: 4.0,
            last_suit: Some(Suit::Dragon),
            combo_mult: 4,
            last_formula: "120 x 4 = 480".to_string(),
            suit_base_bonus: [10, 0, 5, 0, 20, 0],
            suit_mult_bonus: [1, 0, 0, 0, 2, 0],
            digit_base_bonus: [0, 0, 0, 0, 15, 0, 0, 0, 0],
            digit_mult_bonus: [0, 0, 0, 0, 1, 0, 0, 0, 0],
            bag_purge_cost: 6,
            bag: TileBag { pairs: bag_pairs.clone() },
            talismans: vec![(TalismanKind::JadePur, 2), (TalismanKind::DragonEmpereur, 1)],
            seals: vec![RuleSealKind::Miroir],
            spells: vec![SpellKind::MasqueArcane, SpellKind::BriseBoss],
            eclipse_next_move: true,
            align_zen_moves: 2,
            boss_neutralized: false,
            spell_cast_this_round: true,
            run_spells_cast: 5,
            encre_bonus_base: 16,
            fourneau_bonus_mult: 3,
            horloge_bonus_mult: 2,
            suits_played_mask: 0b10101,
            round_pairs_played: 7,
            voeu_double_talismans: true,
            forge_pair_counter: 1,
            cascade_streak: 3,
            boss_phase2_triggered: true,
            shop_items,
            reroll_cost: 3,
            level_won: false,
            rollback_used_in_act: false,
            vouchers: vec![RunVoucher::EtalageRoyal],
            stash: Vec::new(),
            board_tiles: tiles,
            architect_slots: [None; ARCHITECT_COLS * ARCHITECT_ROWS],
            architect_draw_pile: Vec::new(),
            architect_hand: Vec::new(),
        };

        let raw = serialize_run(&run);
        let decoded = deserialize_run(&raw).expect("valid playing run should decode");
        assert_eq!(decoded.phase, SavedAscensionPhase::Playing);
        assert_eq!(decoded.starter, AscensionStarter::SablierVent);
        assert_eq!(decoded.act, 2);
        assert_eq!(decoded.round_in_act, 3);
        assert_eq!(decoded.boss, Some(BossKind::VentContraire(Suit::Bamboo)));
        assert_eq!(decoded.upcoming_boss, BossKind::OeilDeVerite);
        assert_eq!(decoded.defeated_boss_ids, vec![0, 2]);
        assert_eq!(decoded.coins, 14);
        assert_eq!(decoded.score, 1234);
        assert_eq!(decoded.last_suit, Some(Suit::Dragon));
        assert_eq!(decoded.bag.pairs.len(), 2);
        assert_eq!(decoded.talismans.len(), 2);
        assert_eq!(decoded.seals, vec![RuleSealKind::Miroir]);
        assert_eq!(decoded.spells, vec![SpellKind::MasqueArcane, SpellKind::BriseBoss]);
        assert_eq!(decoded.shop_items.len(), 11);
        assert!(decoded.shop_items[1].sold);
        assert_eq!(decoded.board_tiles.len(), 2);
        assert!(decoded.board_tiles[0].active);
        assert!(!decoded.board_tiles[1].active);
        assert!(decoded.eclipse_next_move && decoded.voeu_double_talismans && decoded.boss_phase2_triggered);

        // Architecte + Shop round-trip
        run.phase = SavedAscensionPhase::Shop;
        run.starter = AscensionStarter::Architecte;
        run.board_tiles.clear();
        run.architect_slots[3] = Some(TileSpec::normal(TileKind::Character(9)));
        run.architect_draw_pile = vec![TileSpec::normal(TileKind::Circle(4))];
        run.architect_hand = vec![TileSpec::normal(TileKind::Season(1))];
        let arch_raw = serialize_run(&run);
        let arch_dec = deserialize_run(&arch_raw).expect("valid architect shop run");
        assert_eq!(arch_dec.phase, SavedAscensionPhase::Shop);
        assert_eq!(arch_dec.starter, AscensionStarter::Architecte);
        assert_eq!(arch_dec.architect_slots[3], Some(TileSpec::normal(TileKind::Character(9))));
        assert_eq!(arch_dec.architect_draw_pile.len(), 1);
        assert_eq!(arch_dec.architect_hand.len(), 1);

        // Reject corrupt input
        assert!(deserialize_run("not a valid run save").is_none());
        assert!(deserialize_run("run_save_version=1\nphase=Playing\nstarter=Equilibre\n").is_none());
    }

    #[test]
    fn merge_meta_progress_preserves_best_of_both_devices() {
        let mut local = MetaProgress::default();
        local.classic_wins = 5;
        local.classic_preset_best_secs[0] = 140;
        local.classic_preset_best_secs[1] = 0;
        local.mark_talisman(TalismanKind::JadePur);
        local.best_single_move = 900;

        let mut remote = MetaProgress::default();
        remote.classic_wins = 8;
        remote.classic_preset_best_secs[0] = 180;
        remote.classic_preset_best_secs[1] = 95;
        remote.mark_talisman(TalismanKind::DragonEmpereur);
        remote.best_single_move = 600;

        let merged = merge_meta_progress(&local, &remote);
        assert_eq!(merged.classic_wins, 8);
        assert_eq!(merged.classic_preset_best_secs[0], 140);
        assert_eq!(merged.classic_preset_best_secs[1], 95);
        assert_eq!(merged.best_single_move, 900);
        assert!(merged.seen_talismans.contains(&TalismanKind::JadePur));
        assert!(merged.seen_talismans.contains(&TalismanKind::DragonEmpereur));
    }
}
