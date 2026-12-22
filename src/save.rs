use crate::tiles::{DigitSize, VisualSettings};
use crate::ui::{MetaProgress, RuleSealKind, SpellKind, TalismanKind};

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

const BOSS_KEYS: [&str; 6] = [
    "BrouillardJade",
    "VentContraire",
    "TaxeImperiale",
    "CoupureCombo",
    "OeilDeVerite",
    "SceauDuSilence",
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
         seen_talismans={tals}\n\
         seen_seals={seals}\n\
         seen_spells={spells}\n\
         seen_boss_ids={bosses}\n",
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
        meta.total_bosses_defeated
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
}
