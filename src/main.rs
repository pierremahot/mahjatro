mod audio;
mod board;
mod save;
mod tiles;
mod ui;

use macroquad::prelude::*;
use std::collections::VecDeque;

use audio::SoundBank;
use board::{
    ascension_layout, classic_journey_config, ArchitectBoard, AscensionStarter, Board,
    ClassicBoardPreset, RemovedMove, Rng, TileBag, ARCHITECT_COLS, ARCHITECT_ROWS,
};
use tiles::{
    draw_power_tile_25d, draw_tile_25d, Suit, TileAssets, TileMaterial, TileMetrics, VisualSettings,
};
use ui::{
    draw_centered_wrapped_text, draw_collection_modal, draw_info_modal, draw_settings_modal,
    draw_tooltip, draw_top_bar_bg, draw_wrapped_text, format_duration, BossKind, Button,
    CollectionItem, CollectionTab, FloatingText, FlyingToken, MetaProgress, Particle,
    RuleSealKind, Shockwave, ShopItem, ShopOffer, TalismanCategory, TalismanKind, UnlockCondition,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TriggerSource {
    Talisman(usize),
    Seal(usize),
    Triplet,
}

#[derive(Clone, Debug)]
struct ScoreTriggerStep {
    source: TriggerSource,
    badge: String,
    color: Color,
    running_base: i64,
    running_mult: i64,
    is_mult_x: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ClassicSelectTab {
    Journey,
    Daily,
    Presets,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum GameState {
    Menu,
    ClassicSelect,
    Classic,
    AscensionSelect,
    Ascension,
    Shop,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ActiveModal {
    None,
    Settings,
    Info,
    Collection,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ClassicModeKind {
    Journey(usize),
    Daily(u64),
    Preset(ClassicBoardPreset),
}

struct AscensionRun {
    starter: AscensionStarter,
    act: usize,
    round_in_act: usize, // 1, 2, or 3 (Boss)
    endless_mode: bool,
    run_complete_modal: bool,
    boss: Option<BossKind>,
    upcoming_boss: BossKind,
    defeated_boss_ids: Vec<u8>,
    coins: i32,
    last_payout_summary: String,
    score: i64,
    displayed_score: f64,
    tally_start_score: f64,
    tally_elapsed: f32,
    tally_duration: f32,
    tick_cooldown: f32,
    tick_step: usize,
    last_move_total: i64,
    pending_big_score_fanfare: bool,
    pending_win_celebration: bool,
    score_spark_cooldown: f32,
    speed_timer: f32,
    speed_max: f32,
    target: i64,
    last_suit: Option<Suit>,
    combo_mult: i32,
    last_formula: String,
    formula_pop: f32,
    suit_base_bonus: [i32; 6],
    suit_mult_bonus: [i32; 6],
    bag: TileBag,
    /// `(kind, level)` where `level` is `1..=3`.
    talismans: Vec<(TalismanKind, u8)>,
    talisman_pops: [f32; 4],
    seals: Vec<RuleSealKind>,
    seal_pops: [f32; 2],
    trigger_queue: VecDeque<ScoreTriggerStep>,
    trigger_timer: f32,
    trigger_step_idx: usize,
    active_trigger_badges: Vec<(TriggerSource, String, Color, f32)>,
    pending_tally_score: Option<i64>,
    pending_was_triplet: bool,
    cascade_streak: i32,
    boss_taunt: String,
    boss_flash: f32,
    boss_hurt_flash: f32,
    shop_items: Vec<ShopItem>,
    reroll_cost: i32,
    level_won: bool,
    run_lost: bool,
}

impl AscensionRun {
    fn new(starter: AscensionStarter, rng: &mut Rng, meta: &MetaProgress) -> Self {
        let defeated_boss_ids = Vec::new();
        let upcoming_boss = Self::roll_boss(rng, 1, &defeated_boss_ids);
        let bag = TileBag::new_for_starter(starter, rng);
        let mut seals = Vec::new();
        if starter == AscensionStarter::TrioOr {
            seals.push(RuleSealKind::Trio);
        }
        let mut run = Self {
            starter,
            act: 1,
            round_in_act: 1,
            endless_mode: false,
            run_complete_modal: false,
            boss: None,
            upcoming_boss,
            defeated_boss_ids,
            coins: 4,
            last_payout_summary: String::new(),
            score: 0,
            displayed_score: 0.0,
            tally_start_score: 0.0,
            tally_elapsed: 0.0,
            tally_duration: 0.0,
            tick_cooldown: 0.0,
            tick_step: 0,
            last_move_total: 0,
            pending_big_score_fanfare: false,
            pending_win_celebration: false,
            score_spark_cooldown: 0.0,
            speed_timer: 4.0,
            speed_max: 4.0,
            target: Self::target_for_round(1, 1),
            last_suit: None,
            combo_mult: 1,
            last_formula: String::from("0 x 1 = 0"),
            formula_pop: 0.0,
            suit_base_bonus: [0; 6],
            suit_mult_bonus: [0; 6],
            bag,
            talismans: Vec::new(),
            talisman_pops: [0.0; 4],
            seals,
            seal_pops: [0.0; 2],
            trigger_queue: VecDeque::new(),
            trigger_timer: 0.0,
            trigger_step_idx: 0,
            active_trigger_badges: Vec::new(),
            pending_tally_score: None,
            pending_was_triplet: false,
            cascade_streak: 0,
            boss_taunt: String::new(),
            boss_flash: 0.0,
            boss_hurt_flash: 0.0,
            shop_items: Vec::new(),
            reroll_cost: 2,
            level_won: false,
            run_lost: false,
        };
        run.refresh_shop_items(rng, meta);
        run
    }

    fn all_boss_candidates(rng: &mut Rng, act: usize) -> Vec<BossKind> {
        let main_suits = [Suit::Bamboo, Suit::Circle, Suit::Character];
        let cursed = main_suits[rng.gen_range(main_suits.len())];
        let mut pool = vec![
            BossKind::BrouillardJade,
            BossKind::VentContraire(cursed),
            BossKind::TaxeImperiale,
            BossKind::CoupureCombo,
        ];
        if act >= 2 {
            pool.push(BossKind::OeilDeVerite);
            pool.push(BossKind::SceauDuSilence);
        }
        pool
    }

    fn roll_boss(rng: &mut Rng, act: usize, defeated: &[u8]) -> BossKind {
        let pool = Self::all_boss_candidates(rng, act);
        let available: Vec<BossKind> = pool
            .iter()
            .copied()
            .filter(|&b| !defeated.contains(&MetaProgress::boss_id(b)))
            .collect();
        let choice_pool = if available.is_empty() { pool } else { available };
        choice_pool[rng.gen_range(choice_pool.len())]
    }

    fn target_for_round(act: usize, round: usize) -> i64 {
        match (act, round) {
            (1, 1) => 300,
            (1, 2) => 550,
            (1, 3) => 900,
            (2, 1) => 1_400,
            (2, 2) => 2_100,
            (2, 3) => 3_200,
            (3, 1) => 5_000,
            (3, 2) => 7_500,
            (3, 3) => 11_500,
            (4, 1) => 18_000,
            (4, 2) => 28_000,
            (4, 3) => 45_000,
            (a, r) => {
                let base = 45_000.0 * 2.25_f64.powi((a as i32) - 4);
                let mult = match r {
                    1 => 1.0,
                    2 => 1.5,
                    _ => 2.2,
                };
                (base * mult).round() as i64
            }
        }
    }

    fn suit_idx(suit: Suit) -> usize {
        match suit {
            Suit::Bamboo => 0,
            Suit::Circle => 1,
            Suit::Character => 2,
            Suit::Wind => 3,
            Suit::Dragon => 4,
            Suit::Season => 5,
        }
    }

    fn has_talisman(&self, kind: TalismanKind) -> bool {
        self.talismans.iter().any(|&(k, _)| k == kind)
    }

    fn talisman_level(&self, kind: TalismanKind) -> u8 {
        self.talismans
            .iter()
            .find(|&&(k, _)| k == kind)
            .map_or(0, |&(_, lv)| lv)
    }

    fn has_seal(&self, kind: RuleSealKind) -> bool {
        self.seals.contains(&kind)
    }

    fn talismans_silenced(&self) -> bool {
        matches!(self.boss, Some(BossKind::SceauDuSilence))
    }

    fn uses_speed_timer(&self) -> bool {
        self.starter == AscensionStarter::SablierVent
            || (!self.talismans_silenced()
                && (self.has_talisman(TalismanKind::SablierZen)
                    || self.has_talisman(TalismanKind::EclairJade)))
    }

    fn pop_talisman(&mut self, kind: TalismanKind) {
        if let Some(pos) = self.talismans.iter().position(|&(t, _)| t == kind) {
            if pos < self.talisman_pops.len() {
                self.talisman_pops[pos] = 1.0;
            }
        }
    }

    fn pop_seal(&mut self, kind: RuleSealKind) {
        if let Some(pos) = self.seals.iter().position(|&s| s == kind) {
            if pos < self.seal_pops.len() {
                self.seal_pops[pos] = 1.0;
            }
        }
    }

    fn starting_combo(&self) -> i32 {
        if !self.talismans_silenced() {
            match self.talisman_level(TalismanKind::SceauCombo) {
                1 => 2,
                2 => 3,
                3 => 4,
                _ => 1,
            }
        } else {
            1
        }
    }

    fn effective_combo_suit(&self, suit: Suit) -> Suit {
        if self.has_seal(RuleSealKind::Harmonie) && matches!(suit, Suit::Wind | Suit::Dragon) {
            Suit::Dragon
        } else {
            suit
        }
    }

    fn record_shop_discoveries(&self, meta: &mut MetaProgress) {
        meta.mark_boss(self.upcoming_boss);
        for item in &self.shop_items {
            match item.offer {
                ShopOffer::Talisman(t, _) => meta.mark_talisman(t),
                ShopOffer::RuleSeal(s) => meta.mark_seal(s),
                _ => {}
            }
        }
        for &s in &self.seals {
            meta.mark_seal(s);
        }
    }

    /// Immediately finishes any pending sequential trigger animation so fast clicks never drop feedback.
    fn flush_trigger_queue(&mut self) {
        if !self.trigger_queue.is_empty() || self.pending_tally_score.is_some() {
            self.trigger_queue.clear();
            if let Some(total) = self.pending_tally_score.take() {
                self.last_move_total = total;
                self.last_formula = if self.pending_was_triplet {
                    format!("TRIO +{total}")
                } else {
                    format!("+{total}")
                };
                self.tally_start_score = self.displayed_score;
                self.tally_elapsed = 0.0;
                self.tally_duration = (0.38 + (total as f32 / 850.0)).clamp(0.38, 1.25);
                self.tick_cooldown = 0.0;
                self.tick_step = 0;
                if total >= 400 {
                    self.pending_big_score_fanfare = true;
                }
            }
        }
    }

    /// Scores a removed pair/triplet/fusion strictly LEFT-TO-RIGHT (Balatro ordering meta!)
    /// and queues animated sequential activation steps for each triggered power tile.
    fn score_move(
        &mut self,
        mv: &RemovedMove,
        active_jade_remaining: i32,
        extra_mult: i64,
        bag_joker_count: usize,
    ) -> (i64, i64, i64, i32, i64, bool) {
        self.flush_trigger_queue();
        let was_won = self.level_won;
        let prev_ratio = (self.score as f64 / self.target.max(1) as f64).clamp(0.0, 1.0);
        let jokers_disabled = matches!(self.boss, Some(BossKind::OeilDeVerite));
        let silenced = self.talismans_silenced();
        let raw_has_joker = mv.specs.iter().any(|s| s.material == TileMaterial::Joker);
        let has_joker = !jokers_disabled && raw_has_joker;
        if jokers_disabled && raw_has_joker {
            if let Some(boss) = self.boss {
                self.boss_taunt = boss.taunt_trigger().to_string();
                self.boss_flash = 1.0;
            }
        }
        let non_joker_suit = mv
            .specs
            .iter()
            .find(|s| jokers_disabled || s.material != TileMaterial::Joker)
            .map(|s| s.kind.suit())
            .unwrap_or(mv.specs[0].kind.suit());

        let s_idx = Self::suit_idx(non_joker_suit);
        let eff_suit = self.effective_combo_suit(non_joker_suit);
        let mut penalty: i64 = 0;

        if has_joker {
            self.combo_mult += 1;
            if !silenced {
                let chaos_lv = self.talisman_level(TalismanKind::CouronneChaos);
                if chaos_lv > 0 {
                    self.combo_mult += chaos_lv as i32;
                }
            }
        } else if self.last_suit == Some(eff_suit) {
            self.combo_mult += 1;
            if self.has_seal(RuleSealKind::Harmonie)
                && matches!(non_joker_suit, Suit::Wind | Suit::Dragon)
            {
                self.pop_seal(RuleSealKind::Harmonie);
            }
        } else {
            if self.last_suit.is_some() && matches!(self.boss, Some(BossKind::CoupureCombo)) {
                penalty = 40;
                self.score = (self.score - penalty).max(0);
                self.displayed_score = self.displayed_score.min(self.score as f64);
                if let Some(boss) = self.boss {
                    self.boss_taunt = boss.taunt_trigger().to_string();
                    self.boss_flash = 1.0;
                }
            }
            self.last_suit = Some(eff_suit);
            self.combo_mult = self.starting_combo();
            if !silenced && self.has_talisman(TalismanKind::SceauCombo) {
                self.pop_talisman(TalismanKind::SceauCombo);
            }
        }

        self.cascade_streak += 1;

        let mut base: i64 = match self.boss {
            Some(BossKind::VentContraire(blocked_suit)) if non_joker_suit == blocked_suit => {
                if let Some(boss) = self.boss {
                    self.boss_taunt = boss.taunt_trigger().to_string();
                    self.boss_flash = 1.0;
                }
                0
            }
            _ => {
                mv.specs
                    .iter()
                    .map(|s| s.kind.base_points() as i64)
                    .sum::<i64>()
                    + self.suit_base_bonus[s_idx] as i64
            }
        };

        let gold_count = mv
            .specs
            .iter()
            .filter(|s| s.material == TileMaterial::Gold)
            .count() as i32;
        let jade_in_move = mv
            .specs
            .iter()
            .any(|s| s.material == TileMaterial::Jade);
        let mut coins_gained = gold_count * 2;
        if gold_count > 0 {
            base *= 2;
            self.coins += gold_count * 2;
        }

        let mut mult: i64 = (self.combo_mult + self.suit_mult_bonus[s_idx]) as i64 + extra_mult;

        if active_jade_remaining > 0 {
            mult += active_jade_remaining as i64;
        }

        let is_triplet_move = mv.is_triplet || mv.specs.len() >= 3;
        let elapsed_since_last = self.speed_max - self.speed_timer;
        let mut speed_bonus = false;

        if self.starter == AscensionStarter::SablierVent && self.speed_timer > 0.0 {
            mult += 2;
            speed_bonus = true;
        }
        self.speed_timer = self.speed_max;

        let initial_base = base;
        let initial_mult = mult;
        let col_base = Color::from_rgba(104, 212, 255, 255);
        let col_mult = Color::from_rgba(255, 134, 98, 255);
        let col_xmult = Color::from_rgba(255, 96, 232, 255);
        let col_coin = Color::from_rgba(255, 218, 72, 255);

        let mut steps: VecDeque<ScoreTriggerStep> = VecDeque::new();

        // STRICT LEFT -> RIGHT Talisman evaluation: place +Base/+Mult before xMult!
        if !silenced {
            for slot_idx in 0..self.talismans.len() {
                let (tal, lv) = self.talismans[slot_idx];
                let mut triggered: Option<(String, Color, bool)> = None;
                match tal {
                    TalismanKind::JadePur => {
                        if matches!(non_joker_suit, Suit::Bamboo | Suit::Circle) {
                            let add = [0, 25, 45, 75][lv as usize];
                            base += add;
                            triggered = Some((format!("+{add} B"), col_base, false));
                        }
                    }
                    TalismanKind::FlammeRouge => {
                        if non_joker_suit == Suit::Character {
                            let add_b = [0, 30, 50, 80][lv as usize];
                            base += add_b;
                            mult += lv as i64;
                            triggered = Some((format!("+{add_b}B +{lv}M"), col_mult, false));
                        }
                    }
                    TalismanKind::BoussoleOr => {
                        if matches!(non_joker_suit, Suit::Wind | Suit::Dragon) {
                            let add_m = [0, 2, 4, 7][lv as usize];
                            mult += add_m;
                            triggered = Some((format!("+{add_m} M"), col_mult, false));
                        }
                    }
                    TalismanKind::CouronneSolaire => {
                        if non_joker_suit == Suit::Season {
                            let add_b = [0, 60, 100, 150][lv as usize];
                            let add_m = [0, 2, 4, 6][lv as usize];
                            base += add_b;
                            mult += add_m;
                            triggered = Some((format!("+{add_b}B +{add_m}M"), col_mult, false));
                        }
                    }
                    TalismanKind::OeilSage => {
                        let add_b = [0, 20, 40, 70][lv as usize];
                        base += add_b;
                        triggered = Some((format!("+{add_b} B"), col_base, false));
                    }
                    TalismanKind::BourseJade => {
                        if matches!(non_joker_suit, Suit::Bamboo | Suit::Circle) || self.combo_mult >= 4 {
                            let c_add = lv as i32;
                            self.coins += c_add;
                            coins_gained += c_add;
                            triggered = Some((format!("+{c_add} P"), col_coin, false));
                        }
                    }
                    TalismanKind::LotusPair => {
                        if mv
                            .specs
                            .iter()
                            .any(|s| matches!(s.kind.number_value(), Some(2 | 4 | 6 | 8)))
                        {
                            let add_b = [0, 30, 55, 90][lv as usize];
                            base += add_b;
                            mult += lv as i64;
                            triggered = Some((format!("+{add_b}B +{lv}M"), col_mult, false));
                        }
                    }
                    TalismanKind::BambouMillenaire => {
                        if non_joker_suit == Suit::Bamboo {
                            let add_b = [0, 40, 70, 110][lv as usize];
                            let add_m = [0, 2, 3, 5][lv as usize];
                            base += add_b;
                            mult += add_m;
                            triggered = Some((format!("+{add_b}B +{add_m}M"), col_mult, false));
                        }
                    }
                    TalismanKind::MiroirOr => {
                        if gold_count > 0 {
                            let factor = [1.0f64, 1.5, 2.0, 2.5][lv as usize];
                            base = ((base as f64) * factor).round() as i64;
                            self.coins += lv as i32;
                            coins_gained += lv as i32;
                            triggered = Some((format!("x{factor:.1}B +{lv}P"), col_coin, true));
                        }
                    }
                    TalismanKind::ClocheTriples => {
                        if is_triplet_move {
                            let add_b = [0, 60, 110, 180][lv as usize];
                            let add_m = [0, 3, 5, 8][lv as usize];
                            base += add_b;
                            mult += add_m;
                            triggered = Some((format!("+{add_b}B +{add_m}M"), col_mult, false));
                        }
                    }
                    TalismanKind::EclairJade => {
                        if elapsed_since_last < 3.0 {
                            let add_b = [0, 35, 65, 105][lv as usize];
                            let add_m = [0, 2, 4, 6][lv as usize];
                            base += add_b;
                            mult += add_m;
                            speed_bonus = true;
                            triggered = Some((format!("+{add_b}B +{add_m}M"), col_mult, false));
                        }
                    }
                    TalismanKind::MasqueBouffon => {
                        if bag_joker_count > 0 {
                            let add_m = [0i64, 3, 5, 8][lv as usize] * bag_joker_count as i64;
                            mult += add_m;
                            triggered = Some((format!("+{add_m} M"), col_mult, false));
                        }
                    }
                    TalismanKind::LingotImperial => {
                        if self.coins > 0 {
                            let add_b = [0i64, 2, 4, 6][lv as usize] * self.coins as i64;
                            base += add_b;
                            triggered = Some((format!("+{add_b} B"), col_base, false));
                        }
                    }
                    TalismanKind::SablierZen => {
                        if elapsed_since_last < 3.5 {
                            let factor = [1.0f64, 1.5, 2.0, 2.5][lv as usize];
                            mult = ((mult as f64) * factor).round() as i64;
                            speed_bonus = true;
                            triggered = Some((format!("x{factor:.1} M!"), col_xmult, true));
                        }
                    }
                    TalismanKind::PhenixCombo => {
                        if self.combo_mult >= 5 {
                            let factor = [1.0f64, 2.0, 2.5, 3.5][lv as usize];
                            mult = ((mult as f64) * factor).round() as i64;
                            triggered = Some((format!("x{factor:.1} M!"), col_xmult, true));
                        }
                    }
                    TalismanKind::DragonEmpereur => {
                        if matches!(non_joker_suit, Suit::Dragon | Suit::Season) {
                            let f = (lv + 1) as i64;
                            mult *= f;
                            triggered = Some((format!("x{f} M!"), col_xmult, true));
                        }
                    }
                    TalismanKind::TroneDragon => {
                        if matches!(non_joker_suit, Suit::Dragon | Suit::Season) || is_triplet_move {
                            let factor = [1.0f64, 2.5, 3.5, 5.0][lv as usize];
                            mult = ((mult as f64) * factor).round() as i64;
                            triggered = Some((format!("x{factor:.1} M!"), col_xmult, true));
                        }
                    }
                    TalismanKind::CouronneChaos => {
                        if has_joker {
                            let factor = [1.0f64, 2.0, 2.5, 3.0][lv as usize];
                            mult = ((mult as f64) * factor).round() as i64;
                            triggered = Some((format!("x{factor:.1} M!"), col_xmult, true));
                        }
                    }
                    TalismanKind::EtoileCeleste => {
                        if self.talismans.len() >= 3 {
                            let f = (lv + 1) as i64;
                            mult *= f;
                            triggered = Some((format!("x{f} M!"), col_xmult, true));
                        }
                    }
                    TalismanKind::SceauCombo => {}
                }
                if let Some((badge, color, is_mult_x)) = triggered {
                    steps.push_back(ScoreTriggerStep {
                        source: TriggerSource::Talisman(slot_idx),
                        badge,
                        color,
                        running_base: base,
                        running_mult: mult,
                        is_mult_x,
                    });
                }
            }
        } else if !self.talismans.is_empty() {
            if let Some(boss) = self.boss {
                self.boss_taunt = boss.taunt_trigger().to_string();
                self.boss_flash = 0.7;
            }
        }

        // STRICT LEFT -> RIGHT Rule Seal evaluation
        for slot_idx in 0..self.seals.len() {
            let seal = self.seals[slot_idx];
            let mut triggered: Option<(String, Color, bool)> = None;
            match seal {
                RuleSealKind::Sommet => {
                    if mv.positions.iter().any(|p| p.z >= 2) {
                        mult += 2;
                        triggered = Some(("+2 M".to_string(), col_mult, false));
                    }
                }
                RuleSealKind::Cascade => {
                    let add = self.cascade_streak.min(10) as i64;
                    mult += add;
                    triggered = Some((format!("+{add} M"), col_mult, false));
                }
                RuleSealKind::Souverain => {
                    if mv
                        .specs
                        .iter()
                        .any(|s| matches!(s.kind.number_value(), Some(1 | 9)))
                    {
                        base += 45;
                        mult += 2;
                        triggered = Some(("+45B +2M".to_string(), col_mult, false));
                    }
                }
                RuleSealKind::Alchimie => {
                    if gold_count > 0 || jade_in_move {
                        self.coins += 2;
                        coins_gained += 2;
                        mult = ((mult as f64) * 1.5).round() as i64;
                        triggered = Some(("x1.5M +2P".to_string(), col_xmult, true));
                    }
                }
                RuleSealKind::EchoJoker => {
                    if has_joker {
                        base += 40;
                        mult = ((mult as f64) * 1.5).round() as i64;
                        triggered = Some(("+40B x1.5!".to_string(), col_xmult, true));
                    }
                }
                _ => {}
            }
            if let Some((badge, color, is_mult_x)) = triggered {
                steps.push_back(ScoreTriggerStep {
                    source: TriggerSource::Seal(slot_idx),
                    badge,
                    color,
                    running_base: base,
                    running_mult: mult,
                    is_mult_x,
                });
            }
        }

        if is_triplet_move {
            mult *= 3;
            steps.push_back(ScoreTriggerStep {
                source: TriggerSource::Triplet,
                badge: "TRIO x3!".to_string(),
                color: col_xmult,
                running_base: base,
                running_mult: mult,
                is_mult_x: true,
            });
        }

        let total = base * mult;
        self.score += total;
        let new_ratio = (self.score as f64 / self.target.max(1) as f64).clamp(0.0, 1.0);
        if let Some(boss) = self.boss {
            if total >= 300
                || (prev_ratio < 0.50 && new_ratio >= 0.50)
                || (prev_ratio < 0.85 && new_ratio >= 0.85)
            {
                self.boss_taunt = boss.taunt_hurt().to_string();
                self.boss_hurt_flash = 1.0;
            }
        }

        self.last_move_total = total;
        self.formula_pop = 1.0;
        self.trigger_step_idx = 0;

        if !steps.is_empty() && total > 0 {
            self.last_formula = format!("{initial_base} x {initial_mult}");
            self.trigger_queue = steps;
            self.trigger_timer = 0.05;
            self.pending_tally_score = Some(total);
            self.pending_was_triplet = is_triplet_move;
        } else {
            self.last_formula = if is_triplet_move {
                format!("TRIO {base} x {mult} = {total}")
            } else {
                format!("{base} x {mult} = {total}")
            };
            if total > 0 {
                self.tally_start_score = self.displayed_score;
                self.tally_elapsed = 0.0;
                self.tally_duration = (0.45 + (total as f32 / 700.0)).clamp(0.45, 1.45);
                self.tick_cooldown = 0.0;
                self.tick_step = 0;
                if total >= 400 {
                    self.pending_big_score_fanfare = true;
                }
            }
        }

        if self.score >= self.target && !was_won {
            self.pending_win_celebration = true;
        }
        (base, mult, total, coins_gained, penalty, speed_bonus)
    }

    fn is_tallying(&self) -> bool {
        self.displayed_score < self.score as f64 - 0.5
    }

    fn grant_round_payout(&mut self, remaining_tiles: usize) -> i32 {
        let base = if self.boss.is_some() { 8 } else { 5 };
        let speed_bonus = (remaining_tiles / 6) as i32;
        let interest = (self.coins / 5).min(5);
        let total = base + speed_bonus + interest;
        self.coins += total;
        self.last_payout_summary = format!(
            "+{total} Pieces ({base} base + {speed_bonus} vitesse + {interest} interet)"
        );
        total
    }

    fn update_animations(
        &mut self,
        dt: f32,
        sounds: &SoundBank,
        particles: &mut Vec<Particle>,
    ) -> (bool, bool) {
        let mut fire_win_celebration = false;
        let mut fire_big_score = false;

        if self.uses_speed_timer()
            && !self.level_won
            && !self.pending_win_celebration
            && !self.run_lost
            && !self.run_complete_modal
        {
            self.speed_timer = (self.speed_timer - dt).max(0.0);
            if self.starter == AscensionStarter::SablierVent
                && self.speed_timer <= 0.0
                && self.combo_mult > 1
            {
                self.combo_mult = 1;
                self.last_suit = None;
            }
        }

        // Decay floating activation badges
        self.active_trigger_badges.retain_mut(|b| {
            b.3 -= dt;
            b.3 > 0.0
        });

        // Sequential Balatro-style left-to-right power tile activation queue
        if !self.trigger_queue.is_empty() {
            self.trigger_timer -= dt;
            if self.trigger_timer <= 0.0 {
                if let Some(step) = self.trigger_queue.pop_front() {
                    self.trigger_timer = 0.17;
                    match step.source {
                        TriggerSource::Talisman(idx) => {
                            if idx < self.talisman_pops.len() {
                                self.talisman_pops[idx] = 1.0;
                            }
                        }
                        TriggerSource::Seal(idx) => {
                            if idx < self.seal_pops.len() {
                                self.seal_pops[idx] = 1.0;
                            }
                        }
                        TriggerSource::Triplet => {}
                    }
                    self.active_trigger_badges
                        .push((step.source, step.badge, step.color, 0.72));
                    self.last_formula = format!("{} x {}", step.running_base, step.running_mult);
                    self.formula_pop = 1.0;
                    sounds.play_score_tick(self.trigger_step_idx);
                    self.trigger_step_idx += if step.is_mult_x { 2 } else { 1 };
                }
            }
        } else if let Some(total) = self.pending_tally_score.take() {
            self.last_formula = if self.pending_was_triplet {
                format!("TRIO {} = {total}", self.last_formula)
            } else {
                format!("{} = {total}", self.last_formula)
            };
            self.tally_start_score = self.displayed_score;
            self.tally_elapsed = 0.0;
            self.tally_duration = (0.42 + (total as f32 / 750.0)).clamp(0.42, 1.35);
            self.tick_cooldown = 0.0;
            self.tick_step = 0;
            if total >= 400 {
                self.pending_big_score_fanfare = true;
            }
        }

        if !self.trigger_queue.is_empty() {
            // Pause numeric tally roll until all power tiles finish firing one-by-one!
        } else if self.is_tallying() {
            self.tally_elapsed += dt;
            let dur = self.tally_duration.max(0.2);
            let t = (self.tally_elapsed / dur).clamp(0.0, 1.0);
            let eased = if t < 0.5 {
                2.0 * t * t
            } else {
                1.0 - (-2.0 * t + 2.0).powi(2) * 0.5
            };
            self.displayed_score = self.tally_start_score
                + (self.score as f64 - self.tally_start_score) * eased as f64;

            self.tick_cooldown -= dt;
            if self.tick_cooldown <= 0.0 {
                sounds.play_score_tick(self.tick_step);
                self.tick_step += 1;
                self.tick_cooldown = if self.last_move_total >= 400 {
                    (0.085 - self.tick_step as f32 * 0.0055).max(0.022)
                } else {
                    (0.095 - self.tick_step as f32 * 0.006).max(0.030)
                };
            }

            if self.last_move_total >= 400 {
                self.score_spark_cooldown -= dt;
                if self.score_spark_cooldown <= 0.0 {
                    self.score_spark_cooldown = 0.055;
                    Particle::spawn_burst(
                        particles,
                        330.0,
                        54.0,
                        6,
                        Color::from_rgba(255, 138, 62, 255),
                        0.75,
                    );
                }
            }

            if t >= 1.0 {
                self.displayed_score = self.score as f64;
                if self.pending_big_score_fanfare {
                    self.pending_big_score_fanfare = false;
                    fire_big_score = true;
                }
            }
        } else {
            self.displayed_score = self.score as f64;
            if self.pending_big_score_fanfare {
                self.pending_big_score_fanfare = false;
                fire_big_score = true;
            }
        }

        if self.pending_win_celebration && self.displayed_score >= self.target as f64 {
            self.pending_win_celebration = false;
            self.level_won = true;
            fire_win_celebration = true;
        }

        if self.formula_pop > 0.0 {
            self.formula_pop = (self.formula_pop - dt * 2.2).max(0.0);
        }
        for p in &mut self.talisman_pops {
            if *p > 0.0 {
                *p = (*p - dt * 2.2).max(0.0);
            }
        }
        for p in &mut self.seal_pops {
            if *p > 0.0 {
                *p = (*p - dt * 2.2).max(0.0);
            }
        }
        if self.boss_flash > 0.0 {
            self.boss_flash = (self.boss_flash - dt * 2.0).max(0.0);
        }
        if self.boss_hurt_flash > 0.0 {
            self.boss_hurt_flash = (self.boss_hurt_flash - dt * 2.4).max(0.0);
        }

        (fire_win_celebration, fire_big_score)
    }

    fn refresh_shop_items(&mut self, rng: &mut Rng, meta: &MetaProgress) {
        let mut items = Vec::with_capacity(4);
        let suits = Suit::all();

        let available_talismans: Vec<TalismanKind> = TalismanKind::all()
            .into_iter()
            .filter(|t| t.is_unlocked(meta) && !self.has_talisman(*t))
            .collect();
        let upgradable_talismans: Vec<(TalismanKind, u8)> = self
            .talismans
            .iter()
            .copied()
            .filter(|&(_, lv)| lv < 3)
            .collect();

        let available_seals: Vec<RuleSealKind> = RuleSealKind::all()
            .into_iter()
            .filter(|s| s.is_unlocked(meta) && !self.has_seal(*s))
            .collect();

        let s1 = suits[rng.gen_range(suits.len())];
        let act_surcharge = (self.act as i32 - 1).clamp(0, 3);
        items.push(ShopItem {
            offer: ShopOffer::SuitBoost {
                suit: s1,
                add_base: 15 + (self.act as i32) * 10,
                add_mult: if rng.gen_range(2) == 0 { 1 } else { 0 },
            },
            price: 4 + act_surcharge,
            sold: false,
        });

        // Slot 2: Either Upgrade an owned Talisman (Lv 2/3) OR offer a rarity-weighted new unlocked Talisman
        let prefer_upgrade = !upgradable_talismans.is_empty()
            && (self.talismans.len() >= 4 || rng.gen_range(100) < 35);
        if prefer_upgrade {
            let (t, cur_lv) = upgradable_talismans[rng.gen_range(upgradable_talismans.len())];
            let target_lv = (cur_lv + 1).min(3);
            let price = t.rarity().base_price() + ((target_lv as i32) - 1) * 3;
            items.push(ShopItem {
                offer: ShopOffer::Talisman(t, target_lv),
                price,
                sold: false,
            });
        } else if !available_talismans.is_empty() && self.talismans.len() < 4 {
            // Rarity-weighted draw (Epic & Legendary odds improve with Act)
            let weights: Vec<usize> = available_talismans
                .iter()
                .map(|t| match t.rarity() {
                    ui::CardRarity::Commun => 45,
                    ui::CardRarity::Rare => 32,
                    ui::CardRarity::Epique => 16 + self.act * 2,
                    ui::CardRarity::Legendaire => 7 + self.act * 2,
                })
                .collect();
            let total_w: usize = weights.iter().sum();
            let mut roll = rng.gen_range(total_w.max(1));
            let mut chosen = available_talismans[0];
            for (&t, &w) in available_talismans.iter().zip(weights.iter()) {
                if roll < w {
                    chosen = t;
                    break;
                }
                roll -= w;
            }
            items.push(ShopItem {
                offer: ShopOffer::Talisman(chosen, 1),
                price: chosen.rarity().base_price(),
                sold: false,
            });
        } else {
            let s2 = suits[rng.gen_range(suits.len())];
            items.push(ShopItem {
                offer: ShopOffer::SuitBoost {
                    suit: s2,
                    add_base: 25 + (self.act as i32) * 8,
                    add_mult: 1,
                },
                price: 5 + act_surcharge,
                sold: false,
            });
        }

        let can_add_joker = self.bag.joker_count() < 4;
        let joker_price = 7 + self.bag.joker_count() as i32;
        if !available_seals.is_empty() && self.seals.len() < 2 && rng.gen_range(3) != 0 {
            let seal = available_seals[rng.gen_range(available_seals.len())];
            items.push(ShopItem {
                offer: ShopOffer::RuleSeal(seal),
                price: seal.rarity().base_price() + 1,
                sold: false,
            });
        } else if can_add_joker {
            items.push(ShopItem {
                offer: ShopOffer::AddJokerPair,
                price: joker_price,
                sold: false,
            });
        } else {
            items.push(ShopItem {
                offer: ShopOffer::UpgradeBagGold,
                price: 5,
                sold: false,
            });
        }

        let bag_offer = match rng.gen_range(4) {
            0 => (ShopOffer::UpgradeBagGold, 5),
            1 => (ShopOffer::UpgradeBagJade, 5),
            2 if can_add_joker => (ShopOffer::AddJokerPair, joker_price),
            _ => {
                let main = [Suit::Bamboo, Suit::Circle, Suit::Character];
                let rm = main[rng.gen_range(main.len())];
                let mut fc = main[rng.gen_range(main.len())];
                while fc == rm {
                    fc = main[rng.gen_range(main.len())];
                }
                (
                    ShopOffer::PruneBag {
                        remove: rm,
                        focus: fc,
                    },
                    4,
                )
            }
        };
        items.push(ShopItem {
            offer: bag_offer.0,
            price: bag_offer.1,
            sold: false,
        });

        self.shop_items = items;
    }

    fn purchase_shop_item(&mut self, index: usize, rng: &mut Rng) -> bool {
        let Some(item) = self.shop_items.get(index).copied() else {
            return false;
        };
        if item.sold || self.coins < item.price {
            return false;
        }
        match item.offer {
            ShopOffer::Talisman(t, target_lvl) => {
                if !self.has_talisman(t) && self.talismans.len() >= 4 {
                    return false;
                }
                if target_lvl >= 2 && !self.has_talisman(t) {
                    return false;
                }
            }
            ShopOffer::RuleSeal(_) if self.seals.len() >= 2 => return false,
            ShopOffer::AddJokerPair if self.bag.joker_count() >= 4 => return false,
            _ => {}
        }

        self.coins -= item.price;
        self.shop_items[index].sold = true;

        match item.offer {
            ShopOffer::SuitBoost {
                suit,
                add_base,
                add_mult,
            } => {
                let idx = Self::suit_idx(suit);
                self.suit_base_bonus[idx] += add_base;
                self.suit_mult_bonus[idx] += add_mult;
            }
            ShopOffer::Talisman(t, target_lvl) => {
                if let Some(pos) = self.talismans.iter().position(|&(k, _)| k == t) {
                    self.talismans[pos].1 = target_lvl.clamp(1, 3);
                } else if self.talismans.len() < 4 {
                    self.talismans.push((t, 1));
                }
            }
            ShopOffer::RuleSeal(s) => {
                if self.seals.len() < 2 && !self.has_seal(s) {
                    self.seals.push(s);
                }
            }
            ShopOffer::UpgradeBagGold => {
                self.bag.upgrade_normal_pairs(TileMaterial::Gold, 2, rng);
            }
            ShopOffer::UpgradeBagJade => {
                self.bag.upgrade_normal_pairs(TileMaterial::Jade, 1, rng);
            }
            ShopOffer::AddJokerPair => {
                self.bag.add_joker_pair(rng);
            }
            ShopOffer::PruneBag { remove, focus } => {
                self.bag.prune_and_focus(remove, focus, 2, rng);
            }
        }
        true
    }

    fn advance_round(&mut self, rng: &mut Rng, meta: &mut MetaProgress) {
        if let Some(b) = self.boss {
            let bid = MetaProgress::boss_id(b);
            if !self.defeated_boss_ids.contains(&bid) {
                self.defeated_boss_ids.push(bid);
            }
            if self.defeated_boss_ids.len() >= 6 {
                self.defeated_boss_ids.clear();
            }
        }

        if self.round_in_act < 3 {
            self.round_in_act += 1;
        } else {
            self.act += 1;
            self.round_in_act = 1;
            self.upcoming_boss = Self::roll_boss(rng, self.act, &self.defeated_boss_ids);
        }

        if self.act > meta.best_act {
            meta.best_act = self.act;
        }

        self.boss = if self.round_in_act == 3 {
            meta.mark_boss(self.upcoming_boss);
            Some(self.upcoming_boss)
        } else {
            None
        };
        self.boss_taunt = self
            .boss
            .map_or_else(String::new, |b| b.taunt_intro().to_string());
        self.boss_flash = 0.0;
        self.boss_hurt_flash = 0.0;
        self.cascade_streak = 0;

        self.score = 0;
        self.displayed_score = 0.0;
        self.tally_start_score = 0.0;
        self.tally_elapsed = 0.0;
        self.tally_duration = 0.0;
        self.tick_cooldown = 0.0;
        self.tick_step = 0;
        self.last_move_total = 0;
        self.pending_big_score_fanfare = false;
        self.pending_win_celebration = false;
        self.speed_timer = self.speed_max;
        self.target = Self::target_for_round(self.act, self.round_in_act);
        self.last_suit = None;
        self.combo_mult = self.starting_combo();
        self.last_formula = format!("0 x {} = 0", self.combo_mult);
        self.formula_pop = 0.0;
        self.talisman_pops = [0.0; 4];
        self.seal_pops = [0.0; 2];
        self.trigger_queue.clear();
        self.trigger_timer = 0.0;
        self.trigger_step_idx = 0;
        self.active_trigger_badges.clear();
        self.pending_tally_score = None;
        self.pending_was_triplet = false;
        self.level_won = false;
        self.run_complete_modal = false;
        self.run_lost = false;
        self.reroll_cost = 2;
        self.refresh_shop_items(rng, meta);
        self.record_shop_discoveries(meta);
    }
}

fn today_day_index() -> u64 {
    (macroquad::miniquad::date::now() / 86_400.0).floor().max(1.0) as u64
}

fn new_classic_board_for_mode(mode: ClassicModeKind, seed: u64) -> (Board, String) {
    match mode {
        ClassicModeKind::Preset(preset) => (
            Board::new(&preset.layout(), seed),
            preset.title().to_string(),
        ),
        ClassicModeKind::Journey(level) => {
            let (playable, stones, trials, shape_name) = classic_journey_config(level);
            let board = Board::new_with_stones_and_difficulty(&playable, &stones, seed, trials);
            (board, format!("Parcours Niv. {level} - {shape_name}"))
        }
        ClassicModeKind::Daily(day) => {
            let lv = 18 + (day % 24) as usize;
            let (playable, stones, trials, shape_name) = classic_journey_config(lv);
            let day_seed = day.wrapping_mul(0xBF58_476D_1CE4_E5B9) ^ 0xD1B5_4A32_D192_ED03;
            let board =
                Board::new_with_stones_and_difficulty(&playable, &stones, day_seed, trials.max(6));
            (board, format!("Defi du Jour - {shape_name}"))
        }
    }
}

fn new_ascension_board(run: &AscensionRun, rng: &mut Rng) -> Board {
    Board::new_from_pairs(&ascension_layout(), &run.bag.pairs, rng.next_u64())
}

fn compute_board_metrics(
    board: &Board,
    left_margin: f32,
    top_margin: f32,
    bottom_margin: f32,
    shake_x: f32,
    shake_y: f32,
    zoom: f32,
    pan: Vec2,
) -> TileMetrics {
    let sw = screen_width();
    let sh = screen_height();

    let mut min_x = i32::MAX;
    let mut max_x = i32::MIN;
    let mut min_y = i32::MAX;
    let mut max_y = i32::MIN;
    for t in &board.tiles {
        min_x = min_x.min(t.pos.x);
        max_x = max_x.max(t.pos.x + 2);
        min_y = min_y.min(t.pos.y);
        max_y = max_y.max(t.pos.y + 2);
    }

    let grid_w_tiles = ((max_x - min_x) as f32) * 0.5;
    let grid_h_tiles = ((max_y - min_y) as f32) * 0.5;

    let avail_w = (sw - left_margin - 56.0).max(320.0);
    let avail_h = (sh - top_margin - bottom_margin - 26.0).max(200.0);

    let max_tw_by_w = avail_w / (grid_w_tiles + 0.55);
    let max_tw_by_h = (avail_h / (grid_h_tiles + 0.55)) * 0.76;
    let base_tile_w = max_tw_by_w.min(max_tw_by_h).clamp(24.0, 108.0);
    let tile_w = (base_tile_w * zoom).clamp(18.0, 150.0);
    let tile_h = tile_w * 1.30;

    let total_w = grid_w_tiles * tile_w;
    let total_h = grid_h_tiles * tile_h;

    let origin_x = left_margin
        + (sw - left_margin - total_w) * 0.5
        - (min_x as f32) * (tile_w * 0.5)
        + shake_x
        + pan.x;
    let origin_y = top_margin + (sh - top_margin - bottom_margin - total_h) * 0.5
        - (min_y as f32) * (tile_h * 0.5)
        + shake_y
        + pan.y;

    TileMetrics {
        origin_x,
        origin_y,
        tile_w,
        tile_h,
        z_dx: tile_w * 0.13,
        z_dy: tile_h * 0.10,
        bevel: (tile_w * 0.13).clamp(3.0, 13.0),
    }
}

/// Checks for newly unlocked combination milestones and spawns celebratory floating notifications.
fn check_and_notify_unlocks(
    before: [bool; 10],
    meta: &MetaProgress,
    floating_texts: &mut Vec<FloatingText>,
    sw: f32,
    sh: f32,
) -> bool {
    let mut any_new = false;
    for (i, cond) in UnlockCondition::all().into_iter().enumerate() {
        if !before[i] && cond.is_unlocked(meta) {
            any_new = true;
            floating_texts.push(FloatingText::new(
                format!("DEBLOQUE : {} !", cond.reward_text()),
                sw * 0.5,
                sh * 0.24 + (i % 3) as f32 * 30.0,
                Color::from_rgba(255, 224, 96, 255),
                24.0,
            ));
        }
    }
    any_new
}

fn snapshot_unlocks(meta: &MetaProgress) -> [bool; 10] {
    let mut out = [false; 10];
    for (i, cond) in UnlockCondition::all().into_iter().enumerate() {
        out[i] = cond.is_unlocked(meta);
    }
    out
}

/// Draws subtle per-Boss ambient effects behind the tiles during Boss fights.
fn draw_boss_ambient_vfx(boss: BossKind, sw: f32, sh: f32, top_h: f32, bottom_h: f32, t: f32) {
    let area_h = (sh - top_h - bottom_h).max(100.0);
    let ac = boss.aura_color();
    match boss {
        BossKind::BrouillardJade => {
            for i in 0..5 {
                let fy = top_h + area_h * (0.12 + i as f32 * 0.19);
                let drift = ((t * (18.0 + i as f32 * 6.0) + i as f32 * 240.0) % (sw + 380.0)) - 190.0;
                draw_ellipse(
                    drift,
                    fy + (t * 0.6 + i as f32).sin() * 14.0,
                    220.0,
                    44.0,
                    0.0,
                    Color::new(ac.r, ac.g, ac.b, 0.08),
                );
            }
        }
        BossKind::VentContraire(_) => {
            for i in 0..10 {
                let x = ((t * 280.0 + i as f32 * 165.0) % (sw + 260.0)) - 130.0;
                let y = top_h + ((i as f32 * 83.0) % area_h);
                draw_line(
                    x,
                    y,
                    x + 110.0,
                    y - 18.0,
                    2.0,
                    Color::new(ac.r, ac.g, ac.b, 0.14),
                );
            }
        }
        BossKind::TaxeImperiale => {
            for i in 0..12 {
                let px = ((i as f32 * 137.0 + t * 24.0) % sw).max(0.0);
                let py = top_h + ((i as f32 * 97.0 + t * 34.0) % area_h);
                let pulse = (t * 3.0 + i as f32).sin() * 0.5 + 0.5;
                draw_circle(px, py, 3.0 + pulse * 3.0, Color::new(ac.r, ac.g, ac.b, 0.16));
            }
        }
        BossKind::CoupureCombo => {
            for i in 0..6 {
                let cx = sw * (0.20 + i as f32 * 0.14);
                let cy = top_h + area_h * (0.25 + ((i * 3) % 5) as f32 * 0.12);
                let pulse = ((t * 4.5 + i as f32 * 1.4).sin()).max(0.0);
                if pulse > 0.3 {
                    draw_line(cx - 22.0, cy - 14.0, cx + 22.0, cy + 14.0, 2.0, Color::new(ac.r, ac.g, ac.b, pulse * 0.24));
                }
            }
        }
        BossKind::OeilDeVerite => {
            let pulse = (t * 1.8).sin() * 0.5 + 0.5;
            draw_circle_lines(sw * 0.58, top_h + area_h * 0.5, 160.0 + pulse * 90.0, 2.0, Color::new(ac.r, ac.g, ac.b, 0.12));
            draw_circle_lines(sw * 0.58, top_h + area_h * 0.5, 240.0 + pulse * 60.0, 1.5, Color::new(ac.r, ac.g, ac.b, 0.08));
        }
        BossKind::SceauDuSilence => {
            let pulse = (t * 1.2).sin() * 0.5 + 0.5;
            for r in [120.0, 195.0, 270.0] {
                draw_circle_lines(sw * 0.58, top_h + area_h * 0.5, r + pulse * 14.0, 2.0, Color::new(ac.r, ac.g, ac.b, 0.12));
            }
        }
    }
}

/// Draws the illustrated 4-Talisman + 2-Seal Mahjong Power Tile tray with:
/// - Left-to-right drag-and-drop reordering (order impacts +Mult vs xMult!),
/// - Sequential floating activation badges during Ascension scoring,
/// - Optional Sell/Replace buttons when inside the Shop.
#[allow(clippy::too_many_arguments)]
fn draw_power_tray(
    assets: &TileAssets,
    ascension: &mut AscensionRun,
    sounds: &SoundBank,
    start_x: f32,
    start_y: f32,
    tile_w: f32,
    tile_h: f32,
    gap: f32,
    interactive: bool,
    allow_sell: bool,
    silenced: bool,
    drag_talisman: &mut Option<usize>,
    drag_seal: &mut Option<usize>,
    flying_tokens: &mut Vec<FlyingToken>,
) -> (Option<(f32, f32, String, String, String, Color)>, bool) {
    let (mx, my) = mouse_position();
    let mp = Vec2::new(mx, my);
    let mut tooltip: Option<(f32, f32, String, String, String, Color)> = None;
    let mut sold_any = false;
    let left_down = is_mouse_button_down(MouseButton::Left);
    let left_pressed = is_mouse_button_pressed(MouseButton::Left);

    if !left_down {
        *drag_talisman = None;
        *drag_seal = None;
    }

    // Subtle ordering caption
    let cap = if silenced {
        "Talismans BLOQUES (Boss)"
    } else if allow_sell {
        "Glissez pour reordonner (gauche -> droite)  |  Vendez pour faire de la place"
    } else {
        "Ordre gauche -> droite (glisser pour reordonner)"
    };
    draw_text(
        cap,
        start_x,
        start_y - 7.0,
        13.0,
        if silenced {
            Color::from_rgba(255, 118, 108, 240)
        } else {
            Color::from_rgba(196, 224, 206, 215)
        },
    );

    // 4 Talisman slots
    let mut sell_talisman_idx: Option<usize> = None;
    let mut tal_rects = [Rect::default(); 4];
    for slot in 0..4 {
        let x = start_x + slot as f32 * (tile_w + gap);
        let rect = Rect::new(x, start_y, tile_w, tile_h);
        tal_rects[slot] = rect;
        let pop = ascension.talisman_pops[slot];
        if let Some(&(tal, lvl)) = ascension.talismans.get(slot) {
            let hov = interactive && rect.contains(mp);
            let is_drag = *drag_talisman == Some(slot);
            if hov && left_pressed && drag_talisman.is_none() && drag_seal.is_none() {
                *drag_talisman = Some(slot);
                sounds.play_select();
            }
            draw_power_tile_25d(
                assets,
                rect,
                tal.rarity().color(),
                false,
                tal.index(),
                lvl,
                &tal.effect_badge(lvl),
                if is_drag { 0.45 } else { pop },
                hov || is_drag,
                silenced,
            );
            if hov && !left_down {
                let body = if silenced {
                    "DESACTIVE par le Boss Sceau du Silence !".to_string()
                } else {
                    format!(
                        "{}  |  {}  (Revente: {} P)  {}",
                        tal.description_for_level(lvl),
                        tal.scaling_summary(),
                        tal.sell_value(lvl),
                        tal.detailed_tip()
                    )
                };
                tooltip = Some((
                    x + tile_w * 0.5,
                    start_y + tile_h,
                    format!("{} (Niv.{lvl})", tal.title()),
                    format!("{} - {}", tal.rarity().label(), tal.category().label()),
                    body,
                    tal.rarity().color(),
                ));
            }
            if allow_sell {
                let s_val = tal.sell_value(lvl);
                let sb = Rect::new(x, start_y + tile_h + 4.0, tile_w, 20.0);
                let shov = interactive && sb.contains(mp);
                draw_rectangle(
                    sb.x,
                    sb.y,
                    sb.w,
                    sb.h,
                    if shov {
                        Color::from_rgba(182, 58, 52, 255)
                    } else {
                        Color::from_rgba(128, 44, 40, 238)
                    },
                );
                draw_rectangle_lines(sb.x, sb.y, sb.w, sb.h, 1.0, Color::from_rgba(255, 206, 128, 220));
                let sl = format!("+{s_val}P");
                let sd = measure_text(&sl, None, 13, 1.0);
                draw_text(&sl, sb.x + (sb.w - sd.width) * 0.5, sb.y + 14.0, 13.0, WHITE);
                if shov && left_pressed {
                    sell_talisman_idx = Some(slot);
                }
            }
        } else {
            draw_rectangle(x, start_y, tile_w, tile_h, Color::from_rgba(20, 34, 28, 210));
            draw_rectangle_lines(
                x,
                start_y,
                tile_w,
                tile_h,
                1.5,
                Color::from_rgba(88, 114, 98, 175),
            );
            draw_text(
                &format!("{}", slot + 1),
                x + tile_w * 0.5 - 4.0,
                start_y + tile_h * 0.5 + 5.0,
                16.0,
                Color::from_rgba(92, 118, 102, 150),
            );
        }
    }

    // Handle live drag swap across Talisman slots
    if let Some(from) = *drag_talisman {
        if left_down && interactive {
            for (to, rect) in tal_rects.iter().enumerate() {
                if to != from && to < ascension.talismans.len() && rect.contains(mp) {
                    ascension.talismans.swap(from, to);
                    ascension.talisman_pops.swap(from, to);
                    *drag_talisman = Some(to);
                    sounds.play_select();
                    break;
                }
            }
        }
    }

    // Divider between Talismans and Rule Seals
    let div_x = start_x + 4.0 * (tile_w + gap) + 3.0;
    draw_line(div_x, start_y + 4.0, div_x, start_y + tile_h - 4.0, 2.0, Color::from_rgba(164, 150, 118, 140));

    // 2 Rule Seal slots
    let seal_x0 = div_x + 11.0;
    let mut sell_seal_idx: Option<usize> = None;
    let mut seal_rects = [Rect::default(); 2];
    for slot in 0..2 {
        let x = seal_x0 + slot as f32 * (tile_w + gap);
        let rect = Rect::new(x, start_y, tile_w, tile_h);
        seal_rects[slot] = rect;
        let pop = ascension.seal_pops[slot];
        if let Some(&seal) = ascension.seals.get(slot) {
            let hov = interactive && rect.contains(mp);
            let is_drag = *drag_seal == Some(slot);
            if hov && left_pressed && drag_talisman.is_none() && drag_seal.is_none() {
                *drag_seal = Some(slot);
                sounds.play_select();
            }
            draw_power_tile_25d(
                assets,
                rect,
                seal.rarity().color(),
                true,
                seal.index(),
                1,
                seal.effect_badge(),
                if is_drag { 0.45 } else { pop },
                hov || is_drag,
                false,
            );
            if hov && !left_down {
                tooltip = Some((
                    x + tile_w * 0.5,
                    start_y + tile_h,
                    seal.title().to_string(),
                    format!("Sceau {} (Revente: {} P)", seal.rarity().label(), seal.sell_value()),
                    format!("{}  {}", seal.description(), seal.detailed_tip()),
                    seal.accent(),
                ));
            }
            if allow_sell {
                let s_val = seal.sell_value();
                let sb = Rect::new(x, start_y + tile_h + 4.0, tile_w, 20.0);
                let shov = interactive && sb.contains(mp);
                draw_rectangle(
                    sb.x,
                    sb.y,
                    sb.w,
                    sb.h,
                    if shov {
                        Color::from_rgba(182, 58, 52, 255)
                    } else {
                        Color::from_rgba(128, 44, 40, 238)
                    },
                );
                draw_rectangle_lines(sb.x, sb.y, sb.w, sb.h, 1.0, Color::from_rgba(255, 206, 128, 220));
                let sl = format!("+{s_val}P");
                let sd = measure_text(&sl, None, 13, 1.0);
                draw_text(&sl, sb.x + (sb.w - sd.width) * 0.5, sb.y + 14.0, 13.0, WHITE);
                if shov && left_pressed {
                    sell_seal_idx = Some(slot);
                }
            }
        } else {
            draw_rectangle(x, start_y, tile_w, tile_h, Color::from_rgba(32, 22, 36, 210));
            draw_rectangle_lines(
                x,
                start_y,
                tile_w,
                tile_h,
                1.5,
                Color::from_rgba(148, 108, 158, 175),
            );
            draw_text(
                "S",
                x + tile_w * 0.5 - 5.0,
                start_y + tile_h * 0.5 + 5.0,
                16.0,
                Color::from_rgba(156, 122, 166, 155),
            );
        }
    }

    // Handle live drag swap across Rule Seal slots
    if let Some(from) = *drag_seal {
        if left_down && interactive {
            for (to, rect) in seal_rects.iter().enumerate() {
                if to != from && to < ascension.seals.len() && rect.contains(mp) {
                    ascension.seals.swap(from, to);
                    ascension.seal_pops.swap(from, to);
                    *drag_seal = Some(to);
                    sounds.play_select();
                    break;
                }
            }
        }
    }

    // Draw floating Balatro-style activation badges right underneath triggered tiles!
    for &(source, ref badge, col, life) in &ascension.active_trigger_badges {
        let alpha = (life / 0.35).clamp(0.0, 1.0);
        let float_y = (0.72 - life) * 26.0;
        let anchor_rect = match source {
            TriggerSource::Talisman(i) if i < 4 => tal_rects[i],
            TriggerSource::Seal(i) if i < 2 => seal_rects[i],
            TriggerSource::Triplet => Rect::new(seal_x0 + tile_w * 0.5, start_y + tile_h * 0.4, tile_w, 24.0),
            _ => continue,
        };
        let bd = measure_text(badge, None, 15, 1.0);
        let bw = bd.width + 12.0;
        let bx = anchor_rect.x + (anchor_rect.w - bw) * 0.5;
        let by = anchor_rect.y + anchor_rect.h + 4.0 + float_y;
        draw_rectangle(bx, by, bw, 22.0, Color::new(0.06, 0.08, 0.07, 0.92 * alpha));
        draw_rectangle_lines(bx, by, bw, 22.0, 1.8, Color::new(col.r, col.g, col.b, alpha));
        draw_text(badge, bx + 6.0, by + 16.0, 15.0, Color::new(col.r, col.g, col.b, alpha));
    }

    if let Some(idx) = sell_talisman_idx {
        let (tal, lvl) = ascension.talismans.remove(idx);
        let gain = tal.sell_value(lvl);
        ascension.coins += gain;
        sounds.play_shop_buy();
        FlyingToken::spawn_coins(
            flying_tokens,
            tal_rects[idx].x + tile_w * 0.5,
            tal_rects[idx].y + tile_h * 0.5,
            150.0,
            44.0,
            (gain as usize).min(6),
        );
        sold_any = true;
    } else if let Some(idx) = sell_seal_idx {
        let seal = ascension.seals.remove(idx);
        let gain = seal.sell_value();
        ascension.coins += gain;
        sounds.play_shop_buy();
        FlyingToken::spawn_coins(
            flying_tokens,
            seal_rects[idx].x + tile_w * 0.5,
            seal_rects[idx].y + tile_h * 0.5,
            150.0,
            44.0,
            (gain as usize).min(6),
        );
        sold_any = true;
    }

    (tooltip, sold_any)
}

/// Draws the personified Boss portrait panel on the left flank during Boss fights.
fn draw_boss_side_panel(
    assets: &TileAssets,
    boss: BossKind,
    ascension: &AscensionRun,
    top_h: f32,
    bottom_h: f32,
    t_now: f32,
) {
    let sh = screen_height();
    let px = 14.0;
    let py = top_h + 10.0;
    let pw = 186.0;
    let ph = (sh - top_h - bottom_h - 20.0).max(320.0);
    let ac = boss.aura_color();
    let hurt_shake = (t_now * 52.0).sin() * ascension.boss_hurt_flash * 6.0;

    draw_rectangle(px, py, pw, ph, Color::from_rgba(24, 14, 16, 238));
    draw_rectangle(px, py, pw, 7.0, ac);
    let border_col = if ascension.boss_flash > 0.1 {
        Color::from_rgba(255, 86, 72, 255)
    } else if ascension.boss_hurt_flash > 0.1 {
        Color::from_rgba(255, 236, 128, 255)
    } else {
        ac
    };
    draw_rectangle_lines(
        px,
        py,
        pw,
        ph,
        if ascension.boss_flash > 0.1 || ascension.boss_hurt_flash > 0.1 {
            3.5
        } else {
            2.2
        },
        border_col,
    );

    // Floating medallion
    let bob = (t_now * 2.2).sin() * 4.5;
    let em_sz = 104.0;
    let ex = px + (pw - em_sz) * 0.5 + hurt_shake;
    let ey = py + 20.0 + bob;
    draw_circle(
        ex + em_sz * 0.5,
        ey + em_sz * 0.5,
        em_sz * 0.54,
        Color::new(ac.r, ac.g, ac.b, 0.22 + (t_now * 3.0).sin().abs() * 0.14),
    );
    let tint = if ascension.boss_hurt_flash > 0.15 {
        Color::from_rgba(255, 200, 190, 255)
    } else {
        WHITE
    };
    assets.draw_boss_emblem(MetaProgress::boss_id(boss), Rect::new(ex, ey, em_sz, em_sz), tint);

    draw_centered_wrapped_text(
        boss.persona_name(),
        px + pw * 0.5,
        py + 148.0,
        pw - 18.0,
        20.0,
        22.0,
        Color::from_rgba(255, 230, 152, 255),
    );
    draw_centered_wrapped_text(
        boss.persona_role(),
        px + pw * 0.5,
        py + 170.0,
        pw - 18.0,
        13.0,
        16.0,
        Color::from_rgba(232, 186, 174, 230),
    );

    // Boss HP bar (drains as score approaches target)
    let hp_ratio = (1.0 - ascension.displayed_score as f32 / ascension.target.max(1) as f32).clamp(0.0, 1.0);
    let hp_y = py + 190.0;
    let hp_w = pw - 26.0;
    let hp_x = px + 13.0;
    draw_text("PV du Boss", hp_x, hp_y, 13.0, Color::from_rgba(242, 214, 208, 225));
    draw_rectangle(hp_x, hp_y + 6.0, hp_w, 14.0, Color::from_rgba(48, 20, 20, 255));
    draw_rectangle(
        hp_x + 2.0,
        hp_y + 8.0,
        (hp_w - 4.0) * hp_ratio,
        10.0,
        Color::from_rgba(224, 68, 56, 255),
    );
    draw_rectangle_lines(hp_x, hp_y + 6.0, hp_w, 14.0, 1.5, Color::from_rgba(224, 172, 108, 225));
    let hp_left = (ascension.target - ascension.displayed_score.round() as i64).max(0);
    let hp_lbl = format!("{hp_left} restants");
    let hd = measure_text(&hp_lbl, None, 13, 1.0);
    draw_text(&hp_lbl, px + (pw - hd.width) * 0.5, hp_y + 34.0, 13.0, Color::from_rgba(255, 206, 142, 240));

    // Rule summary box
    let ry = hp_y + 46.0;
    draw_rectangle(px + 10.0, ry, pw - 20.0, 72.0, Color::from_rgba(40, 18, 20, 225));
    draw_rectangle_lines(px + 10.0, ry, pw - 20.0, 72.0, 1.2, Color::new(ac.r, ac.g, ac.b, 0.7));
    draw_centered_wrapped_text(
        &boss.description(),
        px + pw * 0.5,
        ry + 24.0,
        pw - 32.0,
        14.0,
        18.0,
        Color::from_rgba(255, 228, 212, 245),
    );

    // Reactive taunt bubble
    let by = ry + 84.0;
    let bh = (py + ph - by - 14.0).clamp(72.0, 150.0);
    if bh >= 64.0 {
        draw_rectangle(px + 10.0, by, pw - 20.0, bh, Color::from_rgba(16, 26, 24, 236));
        draw_rectangle_lines(px + 10.0, by, pw - 20.0, bh, 1.5, border_col);
        let taunt = if ascension.boss_taunt.is_empty() {
            boss.taunt_intro()
        } else {
            ascension.boss_taunt.as_str()
        };
        draw_centered_wrapped_text(
            taunt,
            px + pw * 0.5,
            by + 28.0,
            pw - 34.0,
            13.0,
            17.0,
            Color::from_rgba(246, 240, 212, 245),
        );
    }
}

fn draw_zoom_controls(x: f32, y: f32, zoom: &mut f32, pan: &mut Vec2, enabled: bool) {
    let mut b_out = Button::new(Rect::new(x, y, 34.0, 34.0), "-", Color::from_rgba(44, 68, 58, 255));
    let pct_lbl = format!("{}%", (*zoom * 100.0).round() as i32);
    let mut b_rst = Button::new(Rect::new(x + 38.0, y, 62.0, 34.0), pct_lbl, Color::from_rgba(38, 58, 50, 255));
    let mut b_in = Button::new(Rect::new(x + 104.0, y, 34.0, 34.0), "+", Color::from_rgba(44, 68, 58, 255));
    b_out.enabled = enabled;
    b_rst.enabled = enabled;
    b_in.enabled = enabled;
    if b_out.draw_and_check() {
        *zoom = (*zoom - 0.15).clamp(0.45, 2.40);
    }
    if b_rst.draw_and_check() {
        *zoom = 1.0;
        *pan = Vec2::ZERO;
    }
    if b_in.draw_and_check() {
        *zoom = (*zoom + 0.15).clamp(0.45, 2.40);
    }
}

fn draw_felt_background(assets: &TileAssets) {
    clear_background(Color::from_rgba(17, 46, 33, 255));
    let sw = screen_width();
    let sh = screen_height();
    draw_texture_ex(
        &assets.bg_table,
        0.0,
        0.0,
        WHITE,
        DrawTextureParams {
            dest_size: Some(vec2(sw, sh)),
            ..Default::default()
        },
    );
}

fn draw_radio_button(rect: Rect, sounds: &mut SoundBank, enabled: bool) {
    let mut b = Button::new(
        rect,
        format!("Radio: {}", sounds.radio.label()),
        Color::from_rgba(52, 74, 96, 255),
    );
    b.enabled = enabled;
    if b.draw_and_check() {
        let next = sounds.radio.next();
        sounds.set_radio(next);
        sounds.play_ui_click();
    }
}

fn window_conf() -> Conf {
    Conf {
        window_title: "Mahjatro".to_owned(),
        window_width: 1280,
        window_height: 720,
        window_resizable: true,
        high_dpi: true,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let assets = TileAssets::load();
    let mut sounds = SoundBank::init().await;
    let (mut settings, saved_sound, mut meta) = save::load_state()
        .unwrap_or_else(|| (VisualSettings::default(), true, MetaProgress::default()));
    sounds.set_enabled(saved_sound);

    let seed = (macroquad::miniquad::date::now() * 1000.0) as u64 ^ 0x517C_C1B7_2722_0A95;
    let mut ui_rng = Rng::new(seed);

    let mut state = GameState::Menu;
    let mut modal = ActiveModal::None;
    let mut selected_info_suit: Option<Suit> = None;
    let mut selected_collection_item: Option<CollectionItem> = None;
    let mut collection_tab = CollectionTab::Talismans;
    let mut talisman_filter: Option<TalismanCategory> = None;
    let mut classic_select_tab = ClassicSelectTab::Journey;
    let mut classic_presets_page: usize = 0;
    let mut selected_classic_mode = ClassicModeKind::Preset(ClassicBoardPreset::MoyenPagode);
    let mut classic_board_seed: u64 = ui_rng.next_u64();
    let mut classic_win_recorded = false;
    let mut classic_shuffles_left: usize = 2;
    let mut classic_used_shuffle_or_hint = false;
    let mut classic_got_purist_star = false;
    let mut classic_elapsed_secs: f32 = 0.0;
    let mut classic_new_record = false;
    let mut drag_talisman: Option<usize> = None;
    let mut drag_seal: Option<usize> = None;

    let mut view_zoom: f32 = 1.0;
    let mut view_pan: Vec2 = Vec2::ZERO;
    let mut pan_drag_prev: Option<Vec2> = None;
    let mut modal_grace: f32 = 0.0;

    let (mut board, mut classic_title) =
        new_classic_board_for_mode(selected_classic_mode, classic_board_seed);
    let mut ascension = AscensionRun::new(AscensionStarter::Equilibre, &mut ui_rng, &meta);
    let mut architect_board = ArchitectBoard::new(&ascension.bag, ui_rng.next_u64());
    let mut selected: Option<usize> = None;
    let mut selected_hand: Option<usize> = None;
    let mut hint_pair: Option<(usize, usize)> = None;
    let mut floating_texts: Vec<FloatingText> = Vec::new();
    let mut flying_tokens: Vec<FlyingToken> = Vec::new();
    let mut particles: Vec<Particle> = Vec::new();
    let mut shockwaves: Vec<Shockwave> = Vec::new();
    let mut screen_shake: f32 = 0.0;

    loop {
        let dt = get_frame_time().min(0.05);
        let sw = screen_width();
        let sh = screen_height();

        if modal_grace > 0.0 {
            modal_grace = (modal_grace - dt).max(0.0);
        }

        // Camera Zoom & Pan active during board play (when no modal is open)
        if modal == ActiveModal::None && matches!(state, GameState::Classic | GameState::Ascension) {
            let (_wx, wy) = mouse_wheel();
            if wy.abs() > 0.01 {
                let old_zoom = view_zoom;
                let factor = if wy > 0.0 { 1.12 } else { 1.0 / 1.12 };
                let new_zoom = (old_zoom * factor).clamp(0.45, 2.40);
                let ratio = new_zoom / old_zoom;
                let anchor = vec2(sw * 0.5, sh * 0.5);
                let mouse = Vec2::from(mouse_position());
                view_pan = (mouse - anchor) - (mouse - anchor - view_pan) * ratio;
                view_zoom = new_zoom;
            }
            if is_mouse_button_down(MouseButton::Middle) {
                let mp = Vec2::from(mouse_position());
                if let Some(prev) = pan_drag_prev {
                    view_pan += mp - prev;
                }
                pan_drag_prev = Some(mp);
            } else {
                pan_drag_prev = None;
            }
            let pan_spd = 360.0 * dt;
            if is_key_down(KeyCode::Left) {
                view_pan.x += pan_spd;
            }
            if is_key_down(KeyCode::Right) {
                view_pan.x -= pan_spd;
            }
            if is_key_down(KeyCode::Up) {
                view_pan.y += pan_spd;
            }
            if is_key_down(KeyCode::Down) {
                view_pan.y -= pan_spd;
            }
            let max_pan_x = 680.0 * view_zoom.max(1.0);
            let max_pan_y = 480.0 * view_zoom.max(1.0);
            view_pan.x = view_pan.x.clamp(-max_pan_x, max_pan_x);
            view_pan.y = view_pan.y.clamp(-max_pan_y, max_pan_y);
        } else {
            pan_drag_prev = None;
        }

        if screen_shake > 0.0 {
            screen_shake = (screen_shake - dt * 3.8).max(0.0);
        }
        let shake_mag = screen_shake * screen_shake * 9.0;
        let t_now = get_time() as f32;
        let shake_x = (t_now * 62.0).sin() * shake_mag;
        let shake_y = (t_now * 78.0).cos() * shake_mag;

        if state == GameState::Ascension {
            let (fire_win, fire_big) = ascension.update_animations(dt, &sounds, &mut particles);
            if fire_big && !fire_win {
                sounds.play_big_score();
                screen_shake = 0.85;
                shockwaves.push(Shockwave::new(
                    sw * 0.5,
                    sh * 0.45,
                    sw * 0.36,
                    Color::from_rgba(255, 132, 224, 255),
                ));
                floating_texts.push(FloatingText::new(
                    "GROS COUP !",
                    sw * 0.5,
                    sh * 0.36,
                    Color::from_rgba(255, 178, 255, 255),
                    36.0,
                ));
            }
            if fire_win {
                let rem = if ascension.starter == AscensionStarter::Architecte {
                    architect_board.remaining_to_place()
                } else {
                    board.remaining_count()
                };
                let payout = ascension.grant_round_payout(rem);
                FlyingToken::spawn_coins(
                    &mut flying_tokens,
                    sw * 0.5,
                    sh * 0.46,
                    80.0,
                    74.0,
                    (payout as usize).min(10),
                );
                if ascension.act == 4 && ascension.round_in_act == 3 && !ascension.endless_mode {
                    ascension.run_complete_modal = true;
                    let before_u = snapshot_unlocks(&meta);
                    meta.ascension_wins += 1;
                    check_and_notify_unlocks(before_u, &meta, &mut floating_texts, sw, sh);
                    save::save_state(&settings, sounds.enabled, &meta);
                }
                modal_grace = 0.75;
                sounds.play_gong();
                screen_shake = 1.0;
                shockwaves.push(Shockwave::new(
                    sw * 0.5,
                    sh * 0.5,
                    sw * 0.52,
                    Color::from_rgba(255, 214, 82, 255),
                ));
                Particle::spawn_burst(
                    &mut particles,
                    sw * 0.5,
                    sh * 0.48,
                    56,
                    Color::from_rgba(255, 212, 82, 255),
                    1.75,
                );
                floating_texts.push(FloatingText::new(
                    if ascension.run_complete_modal {
                        "VICTOIRE FINALE !"
                    } else if ascension.boss.is_some() {
                        "BOSS VAINCU !"
                    } else {
                        "MANCHE REUSSIE !"
                    },
                    sw * 0.5,
                    sh * 0.42,
                    Color::from_rgba(255, 232, 118, 255),
                    42.0,
                ));
            }
        }

        draw_felt_background(&assets);

        let input_blocked = modal != ActiveModal::None;
        let mut pending_tooltip: Option<(f32, f32, String, String, String, Color)> = None;

        match state {
            GameState::Menu => {
                // Clean, crisp hero banner with side-by-side Mode cards and unified bottom utility bar
                let hero_y = sh * 0.17;
                let title = "MAHJATRO";
                let title_fs = (sh * 0.125).clamp(54.0, 96.0);
                let t_dims = measure_text(title, None, title_fs as u16, 1.0);
                let tx = (sw - t_dims.width) * 0.5;
                draw_text(
                    title,
                    tx + 4.0,
                    hero_y + 5.0,
                    title_fs,
                    Color::from_rgba(4, 14, 10, 200),
                );
                draw_text(
                    title,
                    tx,
                    hero_y,
                    title_fs,
                    Color::from_rgba(255, 218, 98, 255),
                );

                let sub = "Mahjong Solitaire 2.5D Zen  -  Edition Roguelite";
                let s_dims = measure_text(sub, None, 22, 1.0);
                draw_text(
                    sub,
                    (sw - s_dims.width) * 0.5,
                    hero_y + 34.0,
                    22.0,
                    Color::from_rgba(218, 236, 224, 235),
                );

                // Two large side-by-side Mode Cards
                let card_gap = 28.0;
                let card_w = (sw * 0.34).clamp(320.0, 440.0);
                let card_h = (sh * 0.35).clamp(220.0, 268.0);
                let total_cw = card_w * 2.0 + card_gap;
                let cx1 = (sw - total_cw) * 0.5;
                let cx2 = cx1 + card_w + card_gap;
                let card_y = (hero_y + 68.0).min(sh * 0.33);
                let (mx, my) = mouse_position();

                let c1 = Rect::new(cx1, card_y, card_w, card_h);
                let c2 = Rect::new(cx2, card_y, card_w, card_h);
                let hov1 = !input_blocked && c1.contains(Vec2::new(mx, my));
                let hov2 = !input_blocked && c2.contains(Vec2::new(mx, my));

                // Classic Card
                draw_rectangle(c1.x + 6.0, c1.y + 7.0, c1.w, c1.h, Color::from_rgba(4, 12, 8, 155));
                draw_rectangle(c1.x, c1.y, c1.w, c1.h, if hov1 { Color::from_rgba(32, 74, 54, 252) } else { Color::from_rgba(22, 52, 38, 245) });
                draw_rectangle(c1.x, c1.y, c1.w, 10.0, Color::from_rgba(78, 218, 132, 255));
                draw_rectangle_lines(c1.x, c1.y, c1.w, c1.h, if hov1 { 3.5 } else { 2.0 }, if hov1 { Color::from_rgba(255, 224, 106, 255) } else { Color::from_rgba(148, 206, 168, 200) });
                draw_centered_wrapped_text("ZEN & PROGRESSION", c1.x + c1.w * 0.5, c1.y + 38.0, c1.w - 30.0, 14.0, 18.0, Color::from_rgba(154, 236, 186, 235));
                draw_centered_wrapped_text("Mode Classique", c1.x + c1.w * 0.5, c1.y + 74.0, c1.w - 30.0, 30.0, 34.0, Color::from_rgba(255, 242, 196, 255));
                draw_centered_wrapped_text(
                    "Parcours infini, Defi du Jour et 12 formes solvables avec chronometre et records.",
                    c1.x + c1.w * 0.5,
                    c1.y + 114.0,
                    c1.w - 42.0,
                    16.0,
                    21.0,
                    Color::from_rgba(218, 236, 224, 235),
                );
                draw_rectangle(c1.x + 20.0, c1.y + c1.h - 62.0, c1.w - 40.0, 42.0, Color::from_rgba(14, 34, 26, 210));
                draw_centered_wrapped_text(
                    &format!(
                        "Niv. {}  |  {} vict.  |  {} * Puriste",
                        meta.classic_journey_level, meta.classic_wins, meta.classic_purist_stars
                    ),
                    c1.x + c1.w * 0.5,
                    c1.y + c1.h - 35.0,
                    c1.w - 50.0,
                    15.0,
                    18.0,
                    Color::from_rgba(132, 238, 174, 245),
                );

                // Ascension Card
                draw_rectangle(c2.x + 6.0, c2.y + 7.0, c2.w, c2.h, Color::from_rgba(4, 12, 8, 155));
                draw_rectangle(c2.x, c2.y, c2.w, c2.h, if hov2 { Color::from_rgba(88, 36, 36, 252) } else { Color::from_rgba(58, 26, 26, 245) });
                draw_rectangle(c2.x, c2.y, c2.w, 10.0, Color::from_rgba(238, 128, 72, 255));
                draw_rectangle_lines(c2.x, c2.y, c2.w, c2.h, if hov2 { 3.5 } else { 2.0 }, if hov2 { Color::from_rgba(255, 224, 106, 255) } else { Color::from_rgba(224, 158, 134, 200) });
                draw_centered_wrapped_text("ROGUELITE & COMBOS", c2.x + c2.w * 0.5, c2.y + 38.0, c2.w - 30.0, 14.0, 18.0, Color::from_rgba(255, 198, 156, 235));
                draw_centered_wrapped_text("Mode Ascension", c2.x + c2.w * 0.5, c2.y + 74.0, c2.w - 30.0, 30.0, 34.0, Color::from_rgba(255, 242, 196, 255));
                draw_centered_wrapped_text(
                    "5 starters, 20 Talismans evolutifs (Niv.1-3), 8 Sceaux, Jokers et 6 Boss incarnes.",
                    c2.x + c2.w * 0.5,
                    c2.y + 114.0,
                    c2.w - 42.0,
                    16.0,
                    21.0,
                    Color::from_rgba(242, 226, 220, 235),
                );
                draw_rectangle(c2.x + 20.0, c2.y + c2.h - 62.0, c2.w - 40.0, 42.0, Color::from_rgba(34, 14, 16, 210));
                draw_centered_wrapped_text(
                    &format!(
                        "Acte max {}  |  {} vict.  |  Codex {}/{}",
                        meta.best_act,
                        meta.ascension_wins,
                        meta.total_codex_seen(),
                        MetaProgress::total_codex_count()
                    ),
                    c2.x + c2.w * 0.5,
                    c2.y + c2.h - 35.0,
                    c2.w - 50.0,
                    15.0,
                    18.0,
                    Color::from_rgba(255, 208, 118, 245),
                );

                if !input_blocked && is_mouse_button_pressed(MouseButton::Left) {
                    if hov1 {
                        sounds.play_ui_click();
                        state = GameState::ClassicSelect;
                    } else if hov2 {
                        sounds.play_ui_click();
                        state = GameState::AscensionSelect;
                    }
                }

                // Clean 4-button utility bar below Mode Cards
                let util_gap = 14.0;
                let util_w = ((total_cw - util_gap * 3.0) / 4.0).clamp(155.0, 220.0);
                let total_uw = util_w * 4.0 + util_gap * 3.0;
                let ux = (sw - total_uw) * 0.5;
                let uy = card_y + card_h + 28.0;

                let info_btn = Button::new(
                    Rect::new(ux, uy, util_w, 50.0),
                    "Familles",
                    Color::from_rgba(44, 86, 108, 255),
                );
                let coll_btn = Button::new(
                    Rect::new(ux + util_w + util_gap, uy, util_w, 50.0),
                    format!("Codex ({}/{})", meta.total_codex_seen(), MetaProgress::total_codex_count()),
                    Color::from_rgba(112, 62, 134, 255),
                );
                let set_btn = Button::new(
                    Rect::new(ux + (util_w + util_gap) * 2.0, uy, util_w, 50.0),
                    "Parametres",
                    Color::from_rgba(88, 78, 54, 255),
                );

                if !input_blocked {
                    if info_btn.draw_and_check() {
                        sounds.play_ui_click();
                        selected_info_suit = None;
                        modal = ActiveModal::Info;
                    }
                    if coll_btn.draw_and_check() {
                        sounds.play_ui_click();
                        selected_collection_item = None;
                        modal = ActiveModal::Collection;
                    }
                    if set_btn.draw_and_check() {
                        sounds.play_ui_click();
                        modal = ActiveModal::Settings;
                    }
                } else {
                    let _ = info_btn.draw_and_check();
                    let _ = coll_btn.draw_and_check();
                    let _ = set_btn.draw_and_check();
                }

                draw_radio_button(
                    Rect::new(ux + (util_w + util_gap) * 3.0, uy, util_w, 50.0),
                    &mut sounds,
                    !input_blocked,
                );

                draw_centered_wrapped_text(
                    "Progression et records sauvegardes automatiquement en local  |  Defis Unlock : 10 paliers a debloquer",
                    sw * 0.5,
                    sh - 26.0,
                    sw - 60.0,
                    15.0,
                    18.0,
                    Color::from_rgba(196, 218, 202, 205),
                );
            }

            GameState::ClassicSelect => {
                let top_h = 74.0;
                draw_top_bar_bg(sw, top_h);
                draw_text(
                    "Mode Classique - Choisissez votre chemin",
                    24.0,
                    34.0,
                    26.0,
                    Color::from_rgba(255, 222, 108, 255),
                );
                draw_text(
                    &format!(
                        "Victoires : {}   |   Etoiles Puriste : {} *   |   Serie Jour : {} j   |   Plateaux debloques : {} / 12",
                        meta.classic_wins,
                        meta.classic_purist_stars,
                        meta.daily_streak,
                        ClassicBoardPreset::all()
                            .iter()
                            .filter(|p| meta.classic_wins >= p.required_wins())
                            .count()
                    ),
                    24.0,
                    60.0,
                    16.0,
                    Color::from_rgba(214, 236, 220, 240),
                );

                // Top-right progress bar up to 15 wins
                let mb_x = sw - 280.0;
                let mb_y = 20.0;
                let mb_w = 252.0;
                let mb_h = 18.0;
                draw_rectangle(mb_x, mb_y, mb_w, mb_h, Color::from_rgba(26, 42, 36, 255));
                let pct = (meta.classic_wins as f32 / 15.0).clamp(0.0, 1.0);
                draw_rectangle(
                    mb_x + 2.0,
                    mb_y + 2.0,
                    (mb_w - 4.0) * pct,
                    mb_h - 4.0,
                    Color::from_rgba(72, 214, 128, 255),
                );
                draw_rectangle_lines(mb_x, mb_y, mb_w, mb_h, 2.0, Color::from_rgba(218, 188, 96, 225));
                draw_text(
                    &format!("Palier Ultime : {} / 15 vict.", meta.classic_wins.min(15)),
                    mb_x + 34.0,
                    mb_y + 38.0,
                    15.0,
                    Color::from_rgba(255, 226, 124, 240),
                );

                // 3 unmistakable Path Tabs
                let tab_y = top_h + 14.0;
                let tab_h = 52.0;
                let tab_gap = 16.0;
                let tab_w = (sw - 96.0 - tab_gap * 2.0) / 3.0;
                let tabs_info = [
                    (ClassicSelectTab::Journey, "1. Parcours Infini", Color::from_rgba(44, 134, 82, 255)),
                    (ClassicSelectTab::Daily, "2. Defi du Jour", Color::from_rgba(122, 66, 158, 255)),
                    (ClassicSelectTab::Presets, "3. Plateaux Libres (12)", Color::from_rgba(54, 102, 136, 255)),
                ];
                let (mx, my) = mouse_position();
                for (i, (t_kind, t_lbl, t_col)) in tabs_info.iter().enumerate() {
                    let rect = Rect::new(48.0 + i as f32 * (tab_w + tab_gap), tab_y, tab_w, tab_h);
                    let active = classic_select_tab == *t_kind;
                    let hov = !input_blocked && rect.contains(Vec2::new(mx, my));
                    draw_rectangle(
                        rect.x,
                        rect.y,
                        rect.w,
                        rect.h,
                        if active {
                            *t_col
                        } else if hov {
                            Color::from_rgba(42, 64, 54, 245)
                        } else {
                            Color::from_rgba(24, 42, 34, 236)
                        },
                    );
                    draw_rectangle_lines(
                        rect.x,
                        rect.y,
                        rect.w,
                        rect.h,
                        if active { 3.2 } else { 1.6 },
                        if active { Color::from_rgba(255, 224, 106, 255) } else { Color::from_rgba(136, 158, 142, 180) },
                    );
                    let ld = measure_text(t_lbl, None, 21, 1.0);
                    draw_text(
                        t_lbl,
                        rect.x + (rect.w - ld.width) * 0.5,
                        rect.y + 33.0,
                        21.0,
                        if active { WHITE } else { Color::from_rgba(208, 226, 214, 230) },
                    );
                    if hov && is_mouse_button_pressed(MouseButton::Left) {
                        sounds.play_ui_click();
                        classic_select_tab = *t_kind;
                    }
                }

                let body_top = tab_y + tab_h + 18.0;
                let body_h = (sh - body_top - 78.0).max(260.0);

                match classic_select_tab {
                    ClassicSelectTab::Journey => {
                        let (j_play, j_stones, _jt, j_name) =
                            classic_journey_config(meta.classic_journey_level);
                        // Main Journey hero box
                        let card_h = 152.0;
                        draw_rectangle(48.0, body_top, sw - 96.0, card_h, Color::from_rgba(20, 52, 40, 246));
                        draw_rectangle(48.0, body_top, 10.0, card_h, Color::from_rgba(88, 226, 138, 255));
                        draw_rectangle_lines(48.0, body_top, sw - 96.0, card_h, 2.2, Color::from_rgba(222, 198, 106, 235));
                        draw_text(
                            &format!("ETAPE ACTUELLE : NIVEAU {}  -  {}", meta.classic_journey_level, j_name),
                            74.0,
                            body_top + 40.0,
                            27.0,
                            Color::from_rgba(255, 228, 118, 255),
                        );
                        draw_text(
                            &format!(
                                "{} tuiles jouables  |  {} bloc(s) de beton  |  2 melanges max (100% solvable sans melange)",
                                j_play.len(),
                                j_stones.len()
                            ),
                            74.0,
                            body_top + 76.0,
                            18.0,
                            Color::from_rgba(222, 240, 228, 240),
                        );
                        draw_text(
                            &format!(
                                "Record Parcours : {}   |   0 melange + 0 indice = Etoile Puriste *",
                                format_duration(meta.classic_journey_best_secs)
                            ),
                            74.0,
                            body_top + 112.0,
                            17.0,
                            Color::from_rgba(154, 240, 192, 235),
                        );
                        let mut b_journey = Button::new(
                            Rect::new(sw - 294.0, body_top + 44.0, 220.0, 64.0),
                            format!("Jouer Niveau {}", meta.classic_journey_level),
                            Color::from_rgba(36, 134, 82, 255),
                        );
                        b_journey.enabled = !input_blocked;
                        if b_journey.draw_and_check() {
                            sounds.play_shuffle();
                            let lv = meta.classic_journey_level;
                            selected_classic_mode = ClassicModeKind::Journey(lv);
                            classic_board_seed = (lv as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
                                ^ 0x243F_6A88_85A3_08D3;
                            let (nb, nt) = new_classic_board_for_mode(selected_classic_mode, classic_board_seed);
                            board = nb;
                            classic_title = nt;
                            classic_win_recorded = false;
                            classic_shuffles_left = 2;
                            classic_used_shuffle_or_hint = false;
                            classic_got_purist_star = false;
                            classic_elapsed_secs = 0.0;
                            classic_new_record = false;
                            view_zoom = 1.0;
                            view_pan = Vec2::ZERO;
                            selected = None;
                            hint_pair = None;
                            floating_texts.clear();
                            flying_tokens.clear();
                            particles.clear();
                            shockwaves.clear();
                            state = GameState::Classic;
                        }

                        // Visual 10-node horizontal Roadmap below
                        let map_y = body_top + card_h + 26.0;
                        let map_h = (body_h - card_h - 26.0).max(160.0);
                        draw_rectangle(48.0, map_y, sw - 96.0, map_h, Color::from_rgba(14, 30, 24, 232));
                        draw_rectangle_lines(48.0, map_y, sw - 96.0, map_h, 1.8, Color::from_rgba(132, 162, 144, 175));
                        draw_text(
                            "Feuille de route du Parcours (cliquez une etape debloquee pour la jouer)",
                            70.0,
                            map_y + 30.0,
                            18.0,
                            Color::from_rgba(255, 224, 128, 245),
                        );

                        let start_lv = meta.classic_journey_level.saturating_sub(3).max(1);
                        let node_count = 10usize;
                        let path_left = 86.0;
                        let path_right = sw - 86.0;
                        let path_cy = map_y + map_h * 0.56;
                        let step_x = (path_right - path_left) / (node_count - 1) as f32;
                        draw_line(path_left, path_cy, path_right, path_cy, 4.0, Color::from_rgba(88, 122, 102, 220));

                        for i in 0..node_count {
                            let lv = start_lv + i;
                            let nx = path_left + i as f32 * step_x;
                            let done = lv < meta.classic_journey_level;
                            let current = lv == meta.classic_journey_level;
                            let is_milestone = lv.is_multiple_of(5);
                            let radius = if current { 29.0 } else if is_milestone { 26.0 } else { 22.0 };
                            let (_, stones, _, lname) = classic_journey_config(lv);
                            let hov = !input_blocked
                                && lv <= meta.classic_journey_level
                                && Vec2::new(mx, my).distance(Vec2::new(nx, path_cy)) <= radius + 6.0;

                            let fill = if done {
                                Color::from_rgba(44, 152, 92, 255)
                            } else if current {
                                Color::from_rgba(232, 186, 52, 255)
                            } else if is_milestone {
                                Color::from_rgba(128, 68, 52, 240)
                            } else {
                                Color::from_rgba(38, 48, 44, 240)
                            };
                            draw_circle(nx, path_cy, radius, fill);
                            draw_circle_lines(
                                nx,
                                path_cy,
                                radius,
                                if hov || current { 3.5 } else { 2.0 },
                                if hov || current { WHITE } else { Color::from_rgba(180, 198, 184, 200) },
                            );
                            let num = format!("{lv}");
                            let nd = measure_text(&num, None, 19, 1.0);
                            draw_text(
                                &num,
                                nx - nd.width * 0.5,
                                path_cy + 6.0,
                                19.0,
                                if current { Color::from_rgba(20, 22, 16, 255) } else { WHITE },
                            );
                            // Label above/below alternating for crisp readability
                            let ly = if i % 2 == 0 { path_cy - radius - 14.0 } else { path_cy + radius + 20.0 };
                            let short_lbl = if !stones.is_empty() {
                                format!("{lname} ({}p)", stones.len())
                            } else {
                                lname.to_string()
                            };
                            draw_centered_wrapped_text(&short_lbl, nx, ly, 118.0, 12.0, 14.0, if lv <= meta.classic_journey_level { WHITE } else { GRAY });

                            if hov && is_mouse_button_pressed(MouseButton::Left) {
                                sounds.play_shuffle();
                                selected_classic_mode = ClassicModeKind::Journey(lv);
                                classic_board_seed = (lv as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
                                    ^ 0x243F_6A88_85A3_08D3;
                                let (nb, nt) = new_classic_board_for_mode(selected_classic_mode, classic_board_seed);
                                board = nb;
                                classic_title = nt;
                                classic_win_recorded = false;
                                classic_shuffles_left = 2;
                                classic_used_shuffle_or_hint = false;
                                classic_got_purist_star = false;
                                classic_elapsed_secs = 0.0;
                                classic_new_record = false;
                                view_zoom = 1.0;
                                view_pan = Vec2::ZERO;
                                selected = None;
                                hint_pair = None;
                                floating_texts.clear();
                                flying_tokens.clear();
                                particles.clear();
                                shockwaves.clear();
                                state = GameState::Classic;
                            }
                        }
                    }
                    ClassicSelectTab::Daily => {
                        let today = today_day_index();
                        let daily_done = meta.daily_last_day == today;
                        let dw = (sw * 0.72).clamp(580.0, 860.0);
                        let dh = (body_h * 0.80).clamp(260.0, 360.0);
                        let dx = (sw - dw) * 0.5;
                        let dy = body_top + (body_h - dh) * 0.5;
                        draw_rectangle(dx, dy, dw, dh, Color::from_rgba(42, 28, 54, 248));
                        draw_rectangle(dx, dy, dw, 10.0, Color::from_rgba(218, 152, 255, 255));
                        draw_rectangle_lines(dx, dy, dw, dh, 2.8, Color::from_rgba(226, 188, 252, 240));
                        draw_centered_wrapped_text("DEFI DU JOUR", dx + dw * 0.5, dy + 56.0, dw - 60.0, 34.0, 38.0, Color::from_rgba(244, 206, 255, 255));
                        draw_centered_wrapped_text(
                            "Une grille unique identique pour tous les joueurs aujourd'hui.",
                            dx + dw * 0.5,
                            dy + 98.0,
                            dw - 60.0,
                            18.0,
                            22.0,
                            Color::from_rgba(232, 224, 242, 235),
                        );
                        draw_centered_wrapped_text(
                            &format!(
                                "Serie actuelle : {} jour(s)   |   Record Defi du Jour : {}",
                                meta.daily_streak,
                                format_duration(meta.daily_best_secs)
                            ),
                            dx + dw * 0.5,
                            dy + 144.0,
                            dw - 60.0,
                            21.0,
                            24.0,
                            Color::from_rgba(255, 224, 118, 255),
                        );
                        draw_centered_wrapped_text(
                            if daily_done {
                                "Bravo ! Defi deja complete aujourd'hui. Vous pouvez le rejouer pour battre votre temps record !"
                            } else {
                                "Terminez cette grille avec au plus 2 melanges pour prolonger votre serie quotidienne."
                            },
                            dx + dw * 0.5,
                            dy + 188.0,
                            dw - 80.0,
                            17.0,
                            22.0,
                            if daily_done { Color::from_rgba(148, 242, 188, 245) } else { Color::from_rgba(236, 228, 242, 235) },
                        );
                        let mut b_daily = Button::new(
                            Rect::new(dx + (dw - 260.0) * 0.5, dy + dh - 82.0, 260.0, 56.0),
                            if daily_done { "Rejouer le Defi" } else { "Lancer le Defi du Jour" },
                            Color::from_rgba(128, 66, 168, 255),
                        );
                        b_daily.enabled = !input_blocked;
                        if b_daily.draw_and_check() {
                            sounds.play_shuffle();
                            selected_classic_mode = ClassicModeKind::Daily(today);
                            classic_board_seed = today;
                            let (nb, nt) = new_classic_board_for_mode(selected_classic_mode, classic_board_seed);
                            board = nb;
                            classic_title = nt;
                            classic_win_recorded = false;
                            classic_shuffles_left = 2;
                            classic_used_shuffle_or_hint = false;
                            classic_got_purist_star = false;
                            classic_elapsed_secs = 0.0;
                            classic_new_record = false;
                            view_zoom = 1.0;
                            view_pan = Vec2::ZERO;
                            selected = None;
                            hint_pair = None;
                            floating_texts.clear();
                            flying_tokens.clear();
                            particles.clear();
                            shockwaves.clear();
                            state = GameState::Classic;
                        }
                    }
                    ClassicSelectTab::Presets => {
                        let ordered = ClassicBoardPreset::all_in_progression_order();
                        let page = classic_presets_page.min(1);
                        let start_idx = page * 6;
                        let slice = &ordered[start_idx..start_idx + 6];
                        let gap = 16.0;
                        let cols = 3usize;
                        let rows = 2usize;
                        let card_w = (sw - 96.0 - gap * (cols - 1) as f32) / cols as f32;
                        let card_h = ((body_h - 56.0 - gap) / rows as f32).clamp(130.0, 180.0);
                        let start_x = 48.0;

                        for (i, &preset) in slice.iter().enumerate() {
                            let r = i / cols;
                            let c = i % cols;
                            let unlocked = meta.classic_wins >= preset.required_wins();
                            let rect = Rect::new(
                                start_x + c as f32 * (card_w + gap),
                                body_top + r as f32 * (card_h + gap),
                                card_w,
                                card_h,
                            );
                            let hov = !input_blocked && unlocked && rect.contains(Vec2::new(mx, my));

                            draw_rectangle(
                                rect.x,
                                rect.y,
                                rect.w,
                                rect.h,
                                if !unlocked {
                                    Color::from_rgba(24, 28, 28, 228)
                                } else if hov {
                                    Color::from_rgba(40, 72, 56, 252)
                                } else {
                                    Color::from_rgba(22, 46, 36, 244)
                                },
                            );
                            let accent = if !unlocked {
                                Color::from_rgba(84, 88, 86, 255)
                            } else {
                                match preset {
                                    ClassicBoardPreset::PetitJardin => Color::from_rgba(58, 168, 104, 255),
                                    ClassicBoardPreset::MoyenPagode => Color::from_rgba(218, 174, 52, 255),
                                    ClassicBoardPreset::PontDragon => Color::from_rgba(58, 132, 206, 255),
                                    ClassicBoardPreset::GrandForteresse => Color::from_rgba(196, 86, 62, 255),
                                    ClassicBoardPreset::MaitreTemple => Color::from_rgba(156, 78, 206, 255),
                                    ClassicBoardPreset::AreneJade => Color::from_rgba(44, 192, 154, 255),
                                    ClassicBoardPreset::PalaisDragon => Color::from_rgba(222, 118, 42, 255),
                                    ClassicBoardPreset::Tortue144 => Color::from_rgba(248, 206, 62, 255),
                                    ClassicBoardPreset::GrandeMuraille192 => Color::from_rgba(228, 68, 92, 255),
                                    ClassicBoardPreset::ToursJumelles => Color::from_rgba(72, 192, 226, 255),
                                    ClassicBoardPreset::SpiraleLotus => Color::from_rgba(232, 128, 178, 255),
                                    ClassicBoardPreset::EtoileImperiale => Color::from_rgba(255, 206, 78, 255),
                                }
                            };
                            draw_rectangle(rect.x, rect.y, 9.0, rect.h, accent);
                            draw_rectangle_lines(
                                rect.x,
                                rect.y,
                                rect.w,
                                rect.h,
                                if hov { 3.2 } else { 1.6 },
                                if hov {
                                    Color::from_rgba(255, 218, 92, 255)
                                } else if unlocked {
                                    Color::from_rgba(176, 166, 132, 195)
                                } else {
                                    Color::from_rgba(90, 94, 92, 175)
                                },
                            );

                            if unlocked {
                                let wins = meta.classic_preset_wins[preset.index()];
                                let best_s = meta.classic_preset_best_secs[preset.index()];
                                draw_text(
                                    &format!("{} ({})", preset.title(), preset.tile_count()),
                                    rect.x + 20.0,
                                    rect.y + 34.0,
                                    21.0,
                                    Color::from_rgba(255, 244, 214, 255),
                                );
                                draw_text(
                                    preset.size_tag(),
                                    rect.x + 20.0,
                                    rect.y + 58.0,
                                    15.0,
                                    accent,
                                );
                                draw_wrapped_text(
                                    preset.description(),
                                    rect.x + 20.0,
                                    rect.y + 84.0,
                                    rect.w - 36.0,
                                    15.0,
                                    19.0,
                                    Color::from_rgba(218, 232, 222, 230),
                                );
                                draw_rectangle(rect.x + 18.0, rect.y + rect.h - 38.0, rect.w - 34.0, 26.0, Color::from_rgba(12, 28, 22, 200));
                                draw_text(
                                    &format!("Vict.: {wins}   |   Record : {}", format_duration(best_s)),
                                    rect.x + 26.0,
                                    rect.y + rect.h - 20.0,
                                    14.0,
                                    Color::from_rgba(255, 224, 118, 245),
                                );
                                if hov && is_mouse_button_pressed(MouseButton::Left) {
                                    sounds.play_shuffle();
                                    selected_classic_mode = ClassicModeKind::Preset(preset);
                                    settings.large_classic_board = preset == ClassicBoardPreset::PetitJardin;
                                    classic_board_seed = ui_rng.next_u64();
                                    let (nb, nt) = new_classic_board_for_mode(selected_classic_mode, classic_board_seed);
                                    board = nb;
                                    classic_title = nt;
                                    classic_win_recorded = false;
                                    classic_shuffles_left = 2;
                                    classic_used_shuffle_or_hint = false;
                                    classic_got_purist_star = false;
                                    classic_elapsed_secs = 0.0;
                                    classic_new_record = false;
                                    view_zoom = 1.0;
                                    view_pan = Vec2::ZERO;
                                    selected = None;
                                    hint_pair = None;
                                    floating_texts.clear();
                                    flying_tokens.clear();
                                    particles.clear();
                                    shockwaves.clear();
                                    state = GameState::Classic;
                                }
                            } else {
                                draw_text(
                                    &format!("???  ({} tuiles)", preset.tile_count()),
                                    rect.x + 20.0,
                                    rect.y + 42.0,
                                    21.0,
                                    Color::from_rgba(136, 144, 140, 225),
                                );
                                draw_text(
                                    preset.size_tag(),
                                    rect.x + 20.0,
                                    rect.y + 68.0,
                                    15.0,
                                    Color::from_rgba(154, 162, 158, 210),
                                );
                                draw_text(
                                    &format!("Requis : {} victoire(s) Classique", preset.required_wins()),
                                    rect.x + 20.0,
                                    rect.y + 104.0,
                                    16.0,
                                    Color::from_rgba(232, 168, 114, 240),
                                );
                            }
                        }

                        // Page switcher
                        let py_ctl = body_top + rows as f32 * (card_h + gap) + 4.0;
                        let mut b_prev = Button::new(
                            Rect::new(sw * 0.5 - 190.0, py_ctl, 130.0, 38.0),
                            "< Page 1",
                            Color::from_rgba(44, 82, 98, 255),
                        );
                        let mut b_next = Button::new(
                            Rect::new(sw * 0.5 + 60.0, py_ctl, 130.0, 38.0),
                            "Page 2 >",
                            Color::from_rgba(44, 82, 98, 255),
                        );
                        b_prev.enabled = !input_blocked && page > 0;
                        b_next.enabled = !input_blocked && page < 1;
                        if b_prev.draw_and_check() {
                            sounds.play_ui_click();
                            classic_presets_page = 0;
                        }
                        if b_next.draw_and_check() {
                            sounds.play_ui_click();
                            classic_presets_page = 1;
                        }
                        let pg_lbl = format!("{} / 2", page + 1);
                        let pd = measure_text(&pg_lbl, None, 19, 1.0);
                        draw_text(&pg_lbl, sw * 0.5 - pd.width * 0.5, py_ctl + 25.0, 19.0, Color::from_rgba(255, 224, 128, 245));
                    }
                }

                let back_btn = Button::new(
                    Rect::new(sw * 0.5 - 140.0, sh - 62.0, 280.0, 46.0),
                    "Retour au Menu",
                    Color::from_rgba(104, 52, 52, 255),
                );
                if back_btn.draw_and_check() && !input_blocked {
                    sounds.play_ui_click();
                    state = GameState::Menu;
                }
            }

            GameState::AscensionSelect => {
                let top_h = 84.0;
                draw_top_bar_bg(sw, top_h);
                draw_text(
                    "Mode Ascension - 5 Sets de depart",
                    24.0,
                    42.0,
                    29.0,
                    Color::from_rgba(255, 220, 108, 255),
                );
                let prog_txt = format!(
                    "Objectif: Vaincre le Boss Final (Acte 4) puis Mode Infini  |  Meilleur Acte: {}  |  Victoires: {}",
                    meta.best_act, meta.ascension_wins
                );
                draw_text(
                    &prog_txt,
                    24.0,
                    69.0,
                    18.0,
                    Color::from_rgba(214, 236, 220, 240),
                );
                let b_asc_coll = Button::new(
                    Rect::new(sw - 216.0, 20.0, 192.0, 44.0),
                    format!("Codex ({}/{})", meta.total_codex_seen(), MetaProgress::total_codex_count()),
                    Color::from_rgba(112, 62, 134, 255),
                );
                if b_asc_coll.draw_and_check() && !input_blocked {
                    sounds.play_ui_click();
                    selected_collection_item = None;
                    modal = ActiveModal::Collection;
                }

                let starters = AscensionStarter::all();
                let gap = 16.0;
                let card_w = ((sw - 64.0 - gap * 4.0) / 5.0).clamp(180.0, 240.0);
                let card_h = (sh * 0.48).clamp(260.0, 340.0);
                let total_w = card_w * 5.0 + gap * 4.0;
                let start_x = (sw - total_w) * 0.5;
                let card_y = top_h + 74.0;
                let (mx, my) = mouse_position();

                for (i, &starter) in starters.iter().enumerate() {
                    let unlocked = starter.is_unlocked(meta.best_act, meta.ascension_wins);
                    let rect = Rect::new(
                        start_x + i as f32 * (card_w + gap),
                        card_y,
                        card_w,
                        card_h,
                    );
                    let hov = !input_blocked && unlocked && rect.contains(Vec2::new(mx, my));

                    draw_rectangle(
                        rect.x + 5.0,
                        rect.y + 6.0,
                        rect.w,
                        rect.h,
                        Color::from_rgba(4, 10, 8, 150),
                    );
                    draw_rectangle(
                        rect.x,
                        rect.y,
                        rect.w,
                        rect.h,
                        if !unlocked {
                            Color::from_rgba(28, 32, 30, 230)
                        } else if hov {
                            Color::from_rgba(46, 62, 52, 252)
                        } else {
                            Color::from_rgba(28, 44, 36, 245)
                        },
                    );
                    let accent = if !unlocked {
                        Color::from_rgba(84, 88, 86, 255)
                    } else {
                        match starter {
                            AscensionStarter::Equilibre => Color::from_rgba(218, 186, 98, 255),
                            AscensionStarter::Architecte => Color::from_rgba(168, 92, 224, 255),
                            AscensionStarter::ForetJade => Color::from_rgba(38, 174, 96, 255),
                            AscensionStarter::SablierVent => Color::from_rgba(48, 186, 206, 255),
                            AscensionStarter::TrioOr => Color::from_rgba(218, 72, 92, 255),
                        }
                    };
                    draw_rectangle(rect.x, rect.y, rect.w, 12.0, accent);
                    draw_rectangle_lines(
                        rect.x,
                        rect.y,
                        rect.w,
                        rect.h,
                        if hov { 3.5 } else { 2.0 },
                        if hov {
                            Color::from_rgba(255, 218, 92, 255)
                        } else if unlocked {
                            Color::from_rgba(182, 172, 138, 200)
                        } else {
                            Color::from_rgba(92, 96, 94, 180)
                        },
                    );

                    if unlocked {
                        draw_centered_wrapped_text(
                            starter.subtitle(),
                            rect.x + rect.w * 0.5,
                            rect.y + 40.0,
                            rect.w - 18.0,
                            15.0,
                            18.0,
                            Color::from_rgba(196, 224, 210, 230),
                        );
                        draw_centered_wrapped_text(
                            starter.title(),
                            rect.x + rect.w * 0.5,
                            rect.y + 74.0,
                            rect.w - 18.0,
                            21.0,
                            24.0,
                            Color::from_rgba(255, 246, 220, 255),
                        );
                        draw_rectangle(
                            rect.x + 12.0,
                            rect.y + 112.0,
                            rect.w - 24.0,
                            rect.h - 172.0,
                            Color::from_rgba(14, 26, 20, 205),
                        );
                        draw_centered_wrapped_text(
                            starter.description(),
                            rect.x + rect.w * 0.5,
                            rect.y + 142.0,
                            rect.w - 34.0,
                            15.0,
                            20.0,
                            Color::from_rgba(242, 232, 198, 245),
                        );
                        draw_centered_wrapped_text(
                            if hov { "Lancer !" } else { "Disponible" },
                            rect.x + rect.w * 0.5,
                            rect.y + rect.h - 22.0,
                            rect.w - 18.0,
                            18.0,
                            20.0,
                            Color::from_rgba(148, 238, 188, 245),
                        );

                        if hov && is_mouse_button_pressed(MouseButton::Left) {
                            sounds.play_shuffle();
                            ascension = AscensionRun::new(starter, &mut ui_rng, &meta);
                            ascension.record_shop_discoveries(&mut meta);
                            save::save_state(&settings, sounds.enabled, &meta);
                            if starter == AscensionStarter::Architecte {
                                architect_board =
                                    ArchitectBoard::new(&ascension.bag, ui_rng.next_u64());
                                selected_hand = Some(0);
                            } else {
                                board = new_ascension_board(&ascension, &mut ui_rng);
                            }
                            view_zoom = 1.0;
                            view_pan = Vec2::ZERO;
                            modal_grace = 0.0;
                            selected = None;
                            hint_pair = None;
                            floating_texts.clear();
                            flying_tokens.clear();
                            particles.clear();
                            shockwaves.clear();
                            state = GameState::Ascension;
                        }
                    } else {
                        draw_centered_wrapped_text(
                            "???",
                            rect.x + rect.w * 0.5,
                            rect.y + 106.0,
                            rect.w - 18.0,
                            44.0,
                            46.0,
                            Color::from_rgba(130, 138, 134, 220),
                        );
                        draw_centered_wrapped_text(
                            starter.unlock_hint(),
                            rect.x + rect.w * 0.5,
                            rect.y + 174.0,
                            rect.w - 24.0,
                            16.0,
                            20.0,
                            Color::from_rgba(232, 168, 112, 235),
                        );
                    }
                }

                let back_btn = Button::new(
                    Rect::new(sw * 0.5 - 140.0, sh - 80.0, 280.0, 50.0),
                    "Retour au Menu",
                    Color::from_rgba(104, 52, 52, 255),
                );
                if back_btn.draw_and_check() && !input_blocked {
                    sounds.play_ui_click();
                    state = GameState::Menu;
                }
            }

            GameState::Classic => {
                let top_h = 62.0;
                let bottom_h = 78.0;
                draw_top_bar_bg(sw, top_h);

                draw_text(
                    &classic_title,
                    18.0,
                    40.0,
                    22.0,
                    Color::from_rgba(255, 218, 104, 255),
                );

                let rem = board.remaining_count();
                let avail = board.available_pairs().len();
                if !input_blocked
                    && !board.is_cleared()
                    && !(avail == 0 && classic_shuffles_left == 0)
                {
                    classic_elapsed_secs += dt;
                }
                let info = format!(
                    "Tuiles: {rem} | Paires: {avail} | Mel: {classic_shuffles_left}/2 | Temps: {}",
                    format_duration(classic_elapsed_secs.floor() as u32)
                );
                let info_dims = measure_text(&info, None, 17, 1.0);
                draw_text(
                    &info,
                    (sw - info_dims.width) * 0.5 - 108.0,
                    39.0,
                    17.0,
                    Color::from_rgba(232, 240, 232, 245),
                );

                draw_zoom_controls(sw - 568.0, 14.0, &mut view_zoom, &mut view_pan, !input_blocked);

                let b_coll = Button::new(
                    Rect::new(sw - 418.0, 11.0, 124.0, 40.0),
                    "Collection",
                    Color::from_rgba(108, 62, 128, 255),
                );
                let b_info = Button::new(
                    Rect::new(sw - 284.0, 11.0, 128.0, 40.0),
                    "Familles",
                    Color::from_rgba(42, 86, 108, 255),
                );
                let b_set = Button::new(
                    Rect::new(sw - 146.0, 11.0, 132.0, 40.0),
                    "Parametres",
                    Color::from_rgba(88, 78, 54, 255),
                );
                if b_coll.draw_and_check() && !input_blocked {
                    sounds.play_ui_click();
                    selected_collection_item = None;
                    modal = ActiveModal::Collection;
                }
                if b_info.draw_and_check() && !input_blocked {
                    sounds.play_ui_click();
                    selected_info_suit = None;
                    modal = ActiveModal::Info;
                }
                if b_set.draw_and_check() && !input_blocked {
                    sounds.play_ui_click();
                    modal = ActiveModal::Settings;
                }

                let metrics = compute_board_metrics(
                    &board,
                    0.0,
                    top_h,
                    bottom_h,
                    shake_x,
                    shake_y,
                    view_zoom,
                    view_pan,
                );
                let draw_order = board.sorted_draw_indices();
                let (mx, my) = mouse_position();

                let mut hovered_idx: Option<usize> = None;
                if !input_blocked && !board.is_cleared() {
                    for &idx in draw_order.iter().rev() {
                        let p = board.tiles[idx].pos;
                        if metrics.face_rect(p.x, p.y, p.z).contains(Vec2::new(mx, my)) {
                            hovered_idx = Some(idx);
                            break;
                        }
                    }
                }

                for &idx in &draw_order {
                    let tile = board.tiles[idx];
                    let rect = metrics.face_rect(tile.pos.x, tile.pos.y, tile.pos.z);
                    let free = board.is_free(idx);
                    let is_sel = selected == Some(idx);
                    let is_hint = hint_pair.is_some_and(|(a, b)| a == idx || b == idx);
                    let is_hov = hovered_idx == Some(idx);
                    draw_tile_25d(
                        &assets,
                        &settings,
                        tile.kind,
                        tile.material,
                        false,
                        rect,
                        metrics.bevel,
                        free,
                        is_sel,
                        is_hint,
                        is_hov,
                    );
                }

                if !input_blocked
                    && !board.is_cleared()
                    && is_mouse_button_pressed(MouseButton::Left)
                {
                    if let Some(idx) = hovered_idx {
                        if board.is_free(idx) {
                            match selected {
                                None => {
                                    selected = Some(idx);
                                    sounds.play_select();
                                }
                                Some(prev) if prev == idx => {
                                    selected = None;
                                    sounds.play_ui_click();
                                }
                                Some(prev) => {
                                    let p_prev = board.tiles[prev].pos;
                                    let p_curr = board.tiles[idx].pos;
                                    if let Some((ka, _kb)) = board.remove_pair(prev, idx) {
                                        let r1 = metrics.face_rect(p_prev.x, p_prev.y, p_prev.z);
                                        let r2 = metrics.face_rect(p_curr.x, p_curr.y, p_curr.z);
                                        let suit_col = ka.suit().color();
                                        Particle::spawn_burst(
                                            &mut particles,
                                            r1.x + r1.w * 0.5,
                                            r1.y + r1.h * 0.5,
                                            10,
                                            suit_col,
                                            0.85,
                                        );
                                        Particle::spawn_burst(
                                            &mut particles,
                                            r2.x + r2.w * 0.5,
                                            r2.y + r2.h * 0.5,
                                            10,
                                            suit_col,
                                            0.85,
                                        );
                                        selected = None;
                                        hint_pair = None;
                                        if board.is_cleared() {
                                            if !classic_win_recorded {
                                                classic_win_recorded = true;
                                                let before_u = snapshot_unlocks(&meta);
                                                let clear_secs = (classic_elapsed_secs.round() as u32).max(1);
                                                classic_new_record = false;
                                                meta.classic_wins += 1;
                                                if !classic_used_shuffle_or_hint {
                                                    meta.classic_purist_stars += 1;
                                                    classic_got_purist_star = true;
                                                }
                                                match selected_classic_mode {
                                                    ClassicModeKind::Preset(p) => {
                                                        meta.classic_preset_wins[p.index()] += 1;
                                                        let best = &mut meta.classic_preset_best_secs[p.index()];
                                                        if *best == 0 || clear_secs < *best {
                                                            *best = clear_secs;
                                                            classic_new_record = true;
                                                        }
                                                    }
                                                    ClassicModeKind::Journey(lv) => {
                                                        if lv >= meta.classic_journey_level {
                                                            meta.classic_journey_level = lv + 1;
                                                        }
                                                        if meta.classic_journey_best_secs == 0
                                                            || clear_secs < meta.classic_journey_best_secs
                                                        {
                                                            meta.classic_journey_best_secs = clear_secs;
                                                            classic_new_record = true;
                                                        }
                                                    }
                                                    ClassicModeKind::Daily(day) => {
                                                        if meta.daily_last_day != day {
                                                            if meta.daily_last_day + 1 == day {
                                                                meta.daily_streak += 1;
                                                            } else {
                                                                meta.daily_streak = 1;
                                                            }
                                                            meta.daily_last_day = day;
                                                        }
                                                        if meta.daily_best_secs == 0
                                                            || clear_secs < meta.daily_best_secs
                                                        {
                                                            meta.daily_best_secs = clear_secs;
                                                            classic_new_record = true;
                                                        }
                                                    }
                                                }
                                                check_and_notify_unlocks(before_u, &meta, &mut floating_texts, sw, sh);
                                                save::save_state(&settings, sounds.enabled, &meta);
                                            }
                                            modal_grace = 0.75;
                                            sounds.play_gong();
                                            screen_shake = 0.7;
                                            shockwaves.push(Shockwave::new(
                                                sw * 0.5,
                                                sh * 0.5,
                                                sw * 0.42,
                                                Color::from_rgba(255, 214, 88, 255),
                                            ));
                                            Particle::spawn_burst(
                                                &mut particles,
                                                sw * 0.5,
                                                sh * 0.48,
                                                42,
                                                Color::from_rgba(100, 232, 160, 255),
                                                1.5,
                                            );
                                        } else {
                                            sounds.play_pair_classic();
                                        }
                                    } else {
                                        selected = Some(idx);
                                        sounds.play_select();
                                    }
                                }
                            }
                        } else {
                            sounds.play_error();
                        }
                    }
                }

                Shockwave::update_and_draw(&mut shockwaves, dt);
                Particle::update_and_draw(&mut particles, dt);
                FloatingText::update_and_draw(&mut floating_texts, dt);

                draw_rectangle(
                    0.0,
                    sh - bottom_h,
                    sw,
                    bottom_h,
                    Color::from_rgba(12, 26, 20, 235),
                );
                draw_line(
                    0.0,
                    sh - bottom_h,
                    sw,
                    sh - bottom_h,
                    2.0,
                    Color::from_rgba(190, 158, 70, 170),
                );

                let gap = 12.0;
                let btn_w = ((sw - 60.0 - gap * 5.0) / 6.0).clamp(104.0, 185.0);
                let total_bw = btn_w * 6.0 + gap * 5.0;
                let start_x = (sw - total_bw) * 0.5;
                let by = sh - bottom_h + 13.0;
                let bh = 52.0;

                let mut b_hint = Button::new(
                    Rect::new(start_x, by, btn_w, bh),
                    "Indice",
                    Color::from_rgba(38, 108, 118, 255),
                );
                b_hint.enabled = avail > 0 && !input_blocked && !board.is_cleared();
                if b_hint.draw_and_check() {
                    classic_used_shuffle_or_hint = true;
                    sounds.play_ui_click();
                    hint_pair = board.find_hint();
                }

                let mut b_undo = Button::new(
                    Rect::new(start_x + (btn_w + gap), by, btn_w, bh),
                    "Annuler",
                    Color::from_rgba(74, 92, 118, 255),
                );
                b_undo.enabled = board.can_undo() && !input_blocked && !board.is_cleared();
                if b_undo.draw_and_check() {
                    sounds.play_ui_click();
                    board.undo();
                    selected = None;
                    hint_pair = None;
                }

                let mut b_shuffle = Button::new(
                    Rect::new(start_x + (btn_w + gap) * 2.0, by, btn_w, bh),
                    format!("Melanger ({classic_shuffles_left})"),
                    Color::from_rgba(126, 92, 36, 255),
                );
                b_shuffle.enabled = rem >= 2
                    && classic_shuffles_left > 0
                    && !input_blocked
                    && !board.is_cleared();
                if b_shuffle.draw_and_check() {
                    classic_shuffles_left -= 1;
                    classic_used_shuffle_or_hint = true;
                    sounds.play_shuffle();
                    board.shuffle_remaining();
                    selected = None;
                    hint_pair = None;
                }

                let mut b_boards = Button::new(
                    Rect::new(start_x + (btn_w + gap) * 3.0, by, btn_w, bh),
                    "Plateaux",
                    Color::from_rgba(36, 112, 72, 255),
                );
                b_boards.enabled = !input_blocked;
                if b_boards.draw_and_check() {
                    sounds.play_ui_click();
                    state = GameState::ClassicSelect;
                }

                draw_radio_button(
                    Rect::new(start_x + (btn_w + gap) * 4.0, by, btn_w, bh),
                    &mut sounds,
                    !input_blocked,
                );

                let mut b_menu = Button::new(
                    Rect::new(start_x + (btn_w + gap) * 5.0, by, btn_w, bh),
                    "Menu",
                    Color::from_rgba(104, 52, 52, 255),
                );
                b_menu.enabled = !input_blocked;
                if b_menu.draw_and_check() {
                    sounds.play_ui_click();
                    state = GameState::Menu;
                }

                if board.is_cleared() && !input_blocked {
                    let mw = (sw * 0.56).clamp(480.0, 680.0);
                    let mx_box = (sw - mw) * 0.5;
                    let ready = modal_grace <= 0.0;
                    draw_rectangle(
                        mx_box,
                        sh * 0.25,
                        mw,
                        286.0,
                        Color::from_rgba(16, 36, 26, 248),
                    );
                    draw_rectangle_lines(
                        mx_box,
                        sh * 0.25,
                        mw,
                        286.0,
                        3.5,
                        Color::from_rgba(255, 214, 92, 255),
                    );
                    draw_centered_wrapped_text(
                        "Bravo ! Plateau termine !",
                        sw * 0.5,
                        sh * 0.25 + 48.0,
                        mw - 48.0,
                        34.0,
                        38.0,
                        Color::from_rgba(255, 224, 110, 255),
                    );
                    let run_secs = (classic_elapsed_secs.round() as u32).max(1);
                    let rec_secs = match selected_classic_mode {
                        ClassicModeKind::Preset(p) => meta.classic_preset_best_secs[p.index()],
                        ClassicModeKind::Journey(_) => meta.classic_journey_best_secs,
                        ClassicModeKind::Daily(_) => meta.daily_best_secs,
                    };
                    draw_centered_wrapped_text(
                        &format!(
                            "Temps : {}   |   Record : {}{}",
                            format_duration(run_secs),
                            format_duration(rec_secs),
                            if classic_new_record { "   [NOUVEAU RECORD !]" } else { "" }
                        ),
                        sw * 0.5,
                        sh * 0.25 + 88.0,
                        mw - 48.0,
                        20.0,
                        24.0,
                        if classic_new_record {
                            Color::from_rgba(255, 232, 92, 255)
                        } else {
                            Color::from_rgba(218, 240, 228, 245)
                        },
                    );
                    if classic_got_purist_star {
                        draw_centered_wrapped_text(
                            "ETOILE PURISTE OBTENUE ! (0 melange, 0 indice)",
                            sw * 0.5,
                            sh * 0.25 + 122.0,
                            mw - 48.0,
                            18.0,
                            22.0,
                            Color::from_rgba(255, 232, 92, 255),
                        );
                    }
                    let unlock_msg = match meta.classic_wins {
                        1 => "Debloque : Pont du Dragon (64 tuiles) !".to_string(),
                        2 => "Debloque : Grande Forteresse (96 tuiles) !".to_string(),
                        3 => "Debloque : Tours Jumelles (80 tuiles, 5 et.) !".to_string(),
                        4 => "Debloque : Temple du Maitre (104 tuiles) !".to_string(),
                        6 => "Debloque : Arene de Jade (120 tuiles) !".to_string(),
                        7 => "Debloque : Spirale du Lotus (108 tuiles) !".to_string(),
                        9 => "Debloque : Palais du Dragon (136 tuiles) !".to_string(),
                        10 => "Debloque : Etoile Imperiale (128 tuiles) !".to_string(),
                        12 => "Debloque : Tortue Imperiale (144 tuiles) !".to_string(),
                        15 => "Debloque : Grande Muraille (192 tuiles) !".to_string(),
                        w => format!("Total victoires Classiques : {w}"),
                    };
                    draw_centered_wrapped_text(
                        &unlock_msg,
                        sw * 0.5,
                        sh * 0.25 + 158.0,
                        mw - 48.0,
                        19.0,
                        23.0,
                        Color::from_rgba(156, 240, 192, 255),
                    );

                    let gap_b = 18.0;
                    let bw = 220.0;
                    let bx = sw * 0.5 - bw - gap_b * 0.5;
                    let next_lbl = match selected_classic_mode {
                        ClassicModeKind::Journey(_) => {
                            format!("Niveau {}", meta.classic_journey_level)
                        }
                        _ => "Rejouer".to_string(),
                    };
                    let mut replay = Button::new(
                        Rect::new(bx, sh * 0.25 + 206.0, bw, 50.0),
                        next_lbl,
                        Color::from_rgba(36, 116, 74, 255),
                    );
                    let mut choose = Button::new(
                        Rect::new(bx + bw + gap_b, sh * 0.25 + 206.0, bw, 50.0),
                        "Choisir plateau",
                        Color::from_rgba(46, 92, 122, 255),
                    );
                    replay.enabled = ready;
                    choose.enabled = ready;
                    if replay.draw_and_check() {
                        sounds.play_shuffle();
                        if let ClassicModeKind::Journey(_) = selected_classic_mode {
                            selected_classic_mode =
                                ClassicModeKind::Journey(meta.classic_journey_level);
                            classic_board_seed = (meta.classic_journey_level as u64)
                                .wrapping_mul(0x9E37_79B9_7F4A_7C15)
                                ^ 0x243F_6A88_85A3_08D3;
                        } else if let ClassicModeKind::Preset(_) = selected_classic_mode {
                            classic_board_seed = ui_rng.next_u64();
                        }
                        let (nb, nt) =
                            new_classic_board_for_mode(selected_classic_mode, classic_board_seed);
                        board = nb;
                        classic_title = nt;
                        classic_win_recorded = false;
                        classic_shuffles_left = 2;
                        classic_used_shuffle_or_hint = false;
                        classic_got_purist_star = false;
                        classic_elapsed_secs = 0.0;
                        classic_new_record = false;
                        view_zoom = 1.0;
                        view_pan = Vec2::ZERO;
                        selected = None;
                        hint_pair = None;
                    }
                    if choose.draw_and_check() {
                        sounds.play_ui_click();
                        state = GameState::ClassicSelect;
                    }
                } else if avail == 0 && classic_shuffles_left == 0 && !board.is_cleared() && !input_blocked {
                    // Impasse modal: no shuffles left!
                    let mw = (sw * 0.56).clamp(480.0, 680.0);
                    let mx_box = (sw - mw) * 0.5;
                    draw_rectangle(mx_box, sh * 0.30, mw, 210.0, Color::from_rgba(40, 20, 20, 246));
                    draw_rectangle_lines(mx_box, sh * 0.30, mw, 210.0, 3.0, Color::from_rgba(228, 92, 82, 255));
                    draw_centered_wrapped_text(
                        "Impasse ! (0 melange restant)",
                        sw * 0.5,
                        sh * 0.30 + 54.0,
                        mw - 40.0,
                        30.0,
                        34.0,
                        Color::from_rgba(255, 198, 186, 255),
                    );
                    draw_centered_wrapped_text(
                        "Annulez un coup ou recommencez cette meme grille (100% resolvable sans melange).",
                        sw * 0.5,
                        sh * 0.30 + 96.0,
                        mw - 48.0,
                        18.0,
                        22.0,
                        Color::from_rgba(232, 224, 220, 240),
                    );
                    let gap_b = 18.0;
                    let bw = 220.0;
                    let bx = sw * 0.5 - bw - gap_b * 0.5;
                    let mut b_und = Button::new(
                        Rect::new(bx, sh * 0.30 + 136.0, bw, 48.0),
                        "Annuler dernier coup",
                        Color::from_rgba(68, 92, 128, 255),
                    );
                    b_und.enabled = board.can_undo();
                    let b_rst = Button::new(
                        Rect::new(bx + bw + gap_b, sh * 0.30 + 136.0, bw, 48.0),
                        "Recommencer grille",
                        Color::from_rgba(148, 62, 46, 255),
                    );
                    if b_und.draw_and_check() {
                        sounds.play_ui_click();
                        board.undo();
                        selected = None;
                        hint_pair = None;
                    }
                    if b_rst.draw_and_check() {
                        sounds.play_shuffle();
                        let (nb, nt) =
                            new_classic_board_for_mode(selected_classic_mode, classic_board_seed);
                        board = nb;
                        classic_title = nt;
                        classic_shuffles_left = 2;
                        classic_used_shuffle_or_hint = false;
                        classic_elapsed_secs = 0.0;
                        classic_new_record = false;
                        selected = None;
                        hint_pair = None;
                    }
                } else if avail == 0 && !board.is_cleared() {
                    let msg = "Aucune paire libre - Utilisez Melanger ou Annuler";
                    let md = measure_text(msg, None, 22, 1.0);
                    draw_rectangle(
                        (sw - md.width) * 0.5 - 18.0,
                        top_h + 10.0,
                        md.width + 36.0,
                        38.0,
                        Color::from_rgba(120, 42, 36, 230),
                    );
                    draw_text(msg, (sw - md.width) * 0.5, top_h + 36.0, 22.0, WHITE);
                }
            }

            GameState::Ascension => {
                let top_h = 114.0;
                let show_boss_side = ascension.boss.is_some() && sw >= 1020.0;
                let boss_strip_h = if ascension.boss.is_some() && !show_boss_side { 52.0 } else { 0.0 };
                let boss_left_margin = if show_boss_side { 208.0 } else { 0.0 };
                let bottom_h = 74.0;
                let is_architect = ascension.starter == AscensionStarter::Architecte;
                let silenced = ascension.talismans_silenced();
                let jokers_disabled = matches!(ascension.boss, Some(BossKind::OeilDeVerite));
                let mirror_on = ascension.has_seal(RuleSealKind::Miroir);
                let trio_on = ascension.has_seal(RuleSealKind::Trio);

                // Per-Boss ambient VFX behind the tiles + pulsing aura frame
                if let Some(boss) = ascension.boss {
                    draw_boss_ambient_vfx(boss, sw, sh, top_h, bottom_h, t_now);
                    let pulse = (t_now * 3.2).sin() * 0.5 + 0.5;
                    let ac = boss.aura_color();
                    let aura = Color::new(ac.r, ac.g, ac.b, 0.24 + pulse * 0.26);
                    draw_rectangle_lines(2.0, top_h + 1.0, sw - 4.0, sh - top_h - bottom_h - 2.0, 6.0, aura);
                }

                draw_top_bar_bg(sw, top_h);

                // Left HUD: Act / Round / Score / Coins
                let round_lbl = if ascension.endless_mode {
                    if ascension.boss.is_some() {
                        format!("INFINI BOSS A{}", ascension.act)
                    } else {
                        format!("INFINI A{} M{}/3", ascension.act, ascension.round_in_act)
                    }
                } else if ascension.act == 4 && ascension.boss.is_some() {
                    "BOSS FINAL !".to_string()
                } else if ascension.boss.is_some() {
                    format!("BOSS ACTE {}", ascension.act)
                } else {
                    format!("Acte {} - M{}/3", ascension.act, ascension.round_in_act)
                };
                let round_col = if ascension.boss.is_some() {
                    Color::from_rgba(255, 112, 102, 255)
                } else if ascension.endless_mode {
                    Color::from_rgba(218, 152, 255, 255)
                } else {
                    Color::from_rgba(255, 214, 92, 255)
                };
                draw_text(&round_lbl, 18.0, 28.0, 22.0, round_col);

                let tallying = ascension.is_tallying();
                let is_big = tallying && ascension.last_move_total >= 400;
                let score_jitter = if is_big {
                    (t_now * 58.0).sin() * 2.5
                } else {
                    0.0
                };
                let score_fs = if is_big {
                    21.0 + ((t_now * 28.0).sin() * 0.5 + 0.5) * 6.5
                } else if tallying {
                    20.0 + ((t_now * 22.0).sin() * 0.5 + 0.5) * 3.0
                } else {
                    19.0
                };
                let score_col = if ascension.level_won {
                    Color::from_rgba(122, 245, 162, 255)
                } else if is_big {
                    let pulse = (t_now * 16.0).sin() * 0.5 + 0.5;
                    Color::new(1.0, 0.55 + pulse * 0.4, 0.35 + (1.0 - pulse) * 0.55, 1.0)
                } else if tallying {
                    Color::from_rgba(255, 228, 102, 255)
                } else {
                    Color::from_rgba(240, 246, 240, 255)
                };
                let disp_score = ascension.displayed_score.round() as i64;
                let score_str = format!("{} / {}", disp_score, ascension.target);
                draw_text(&score_str, 18.0 + score_jitter, 56.0, score_fs, score_col);

                let coin_str = format!("Pieces : {} P", ascension.coins);
                draw_text(
                    &coin_str,
                    18.0,
                    81.0,
                    19.0,
                    Color::from_rgba(255, 214, 78, 255),
                );

                // Center-left: Formula, Progress Bar & Speed Bar
                let bar_x = 236.0;
                let bar_w = 212.0;
                let f_fs = 18.0 + ascension.formula_pop * 6.0;
                draw_text(
                    &ascension.last_formula,
                    bar_x,
                    30.0,
                    f_fs,
                    if ascension.last_move_total >= 400 && ascension.formula_pop > 0.1 {
                        Color::from_rgba(255, 168, 244, 255)
                    } else {
                        Color::from_rgba(255, 228, 128, 255)
                    },
                );

                let bar_y = 44.0;
                let bar_h = 18.0;
                draw_rectangle(bar_x, bar_y, bar_w, bar_h, Color::from_rgba(28, 42, 36, 255));
                let pct = (ascension.displayed_score / ascension.target.max(1) as f64)
                    .clamp(0.0, 1.0) as f32;
                draw_rectangle(
                    bar_x + 2.0,
                    bar_y + 2.0,
                    (bar_w - 4.0) * pct,
                    bar_h - 4.0,
                    if ascension.level_won {
                        Color::from_rgba(72, 220, 124, 255)
                    } else if is_big {
                        Color::from_rgba(255, 128, 212, 255)
                    } else {
                        Color::from_rgba(238, 184, 54, 255)
                    },
                );
                let bar_border = if ascension.formula_pop > 0.0 || tallying {
                    Color::from_rgba(255, 234, 126, 255)
                } else {
                    Color::from_rgba(180, 168, 130, 220)
                };
                draw_rectangle_lines(bar_x, bar_y, bar_w, bar_h, 2.0, bar_border);

                let active_jade = if is_architect {
                    architect_board.active_jade_count()
                } else {
                    board.active_jade_count()
                };
                if ascension.uses_speed_timer() {
                    let sp_pct = (ascension.speed_timer / ascension.speed_max).clamp(0.0, 1.0);
                    draw_rectangle(bar_x, 68.0, bar_w, 10.0, Color::from_rgba(24, 38, 44, 255));
                    draw_rectangle(
                        bar_x + 1.0,
                        69.0,
                        (bar_w - 2.0) * sp_pct,
                        8.0,
                        if sp_pct > 0.35 {
                            Color::from_rgba(52, 224, 218, 255)
                        } else {
                            Color::from_rgba(242, 88, 72, 255)
                        },
                    );
                    draw_text(
                        &format!("Chrono: {:.1}s", ascension.speed_timer),
                        bar_x,
                        91.0,
                        13.0,
                        Color::from_rgba(136, 236, 230, 240),
                    );
                } else {
                    let jade_note = if active_jade > 0 {
                        format!("Jade actif: +{active_jade} Mult")
                    } else {
                        format!(
                            "Proch. Boss: {}",
                            ascension.upcoming_boss.title().trim_start_matches("BOSS: ")
                        )
                    };
                    draw_text(
                        &jade_note,
                        bar_x,
                        82.0,
                        16.0,
                        if active_jade > 0 {
                            Color::from_rgba(116, 238, 166, 245)
                        } else {
                            Color::from_rgba(218, 184, 154, 210)
                        },
                    );
                }

                // Center-right: Combo + Illustrated Power Tile Tray (4 Talismans + 2 Seals)
                let combo_suit = ascension.last_suit.map(|s| s.label()).unwrap_or("Aucune");
                let combo_col = ascension.last_suit.map(|s| s.color()).unwrap_or(LIGHTGRAY);
                draw_text(
                    &format!("Combo: x{} ({})", ascension.combo_mult, combo_suit),
                    466.0,
                    24.0,
                    19.0,
                    Color::new(
                        combo_col.r.max(0.48),
                        combo_col.g.max(0.48),
                        combo_col.b.max(0.48),
                        1.0,
                    ),
                );
                let (mx, my) = mouse_position();
                let (tray_tip, _) = draw_power_tray(
                    &assets,
                    &mut ascension,
                    &sounds,
                    466.0,
                    38.0,
                    54.0,
                    68.0,
                    6.0,
                    !input_blocked,
                    false,
                    silenced,
                    &mut drag_talisman,
                    &mut drag_seal,
                    &mut flying_tokens,
                );
                if tray_tip.is_some() {
                    pending_tooltip = tray_tip;
                }

                let b_coll = Button::new(
                    Rect::new(sw - 392.0, 10.0, 114.0, 34.0),
                    "Collection",
                    Color::from_rgba(108, 62, 128, 255),
                );
                let b_info = Button::new(
                    Rect::new(sw - 270.0, 10.0, 118.0, 34.0),
                    "Familles",
                    Color::from_rgba(42, 86, 108, 255),
                );
                let b_set = Button::new(
                    Rect::new(sw - 144.0, 10.0, 130.0, 34.0),
                    "Parametres",
                    Color::from_rgba(88, 78, 54, 255),
                );
                if b_coll.draw_and_check() && !input_blocked {
                    sounds.play_ui_click();
                    selected_collection_item = None;
                    modal = ActiveModal::Collection;
                }
                if b_info.draw_and_check() && !input_blocked {
                    sounds.play_ui_click();
                    selected_info_suit = None;
                    modal = ActiveModal::Info;
                }
                if b_set.draw_and_check() && !input_blocked {
                    sounds.play_ui_click();
                    modal = ActiveModal::Settings;
                }

                let rem_display = if is_architect {
                    format!("Pioche : {}", architect_board.remaining_to_place())
                } else {
                    let rem = board.remaining_count();
                    let avail = board
                        .available_pairs_with_rules(mirror_on, jokers_disabled)
                        .len();
                    format!("Tuiles : {rem} | Paires : {avail}")
                };
                draw_text(
                    &rem_display,
                    sw - 266.0,
                    72.0,
                    18.0,
                    Color::from_rgba(220, 234, 224, 240),
                );

                // Personified Boss Portrait Panel on left flank (wide screens) or compact banner (narrow screens)
                if let Some(boss) = ascension.boss {
                    if show_boss_side {
                        draw_boss_side_panel(&assets, boss, &ascension, top_h, bottom_h, t_now);
                    } else {
                        let b_txt = format!("{} - {} : {}", boss.persona_name(), boss.title(), boss.description());
                        let bd = measure_text(&b_txt, None, 18, 1.0);
                        let banner_w = bd.width + 80.0;
                        let bx = (sw - banner_w) * 0.5;
                        let by = top_h + 4.0;
                        draw_rectangle(bx, by, banner_w, 44.0, Color::from_rgba(98, 22, 22, 242));
                        draw_rectangle_lines(bx, by, banner_w, 44.0, 2.2, boss.aura_color());
                        assets.draw_boss_emblem(
                            MetaProgress::boss_id(boss),
                            Rect::new(bx + 8.0, by + 2.0, 40.0, 40.0),
                            WHITE,
                        );
                        draw_text(
                            &b_txt,
                            bx + 54.0,
                            by + 28.0,
                            18.0,
                            Color::from_rgba(255, 238, 212, 255),
                        );
                    }
                }

                // ===== GAMEPLAY AREA: Architecte Inverse Mode OR Standard 2.5D Pyramid =====
                let avail_pairs_count: usize;
                let rem_count: usize;

                if is_architect {
                    // 6x4 Zen Courtyard placement grid + 4-tile Hand at bottom
                    let grid_top = top_h + boss_strip_h + 16.0;
                    let hand_h = 112.0;
                    let avail_h = (sh - grid_top - bottom_h - hand_h - 14.0).max(180.0);
                    let cell_h = (avail_h / ARCHITECT_ROWS as f32).clamp(64.0, 96.0);
                    let cell_w = cell_h * 0.86;
                    let gap_g = 12.0;
                    let total_gw = ARCHITECT_COLS as f32 * cell_w + (ARCHITECT_COLS - 1) as f32 * gap_g;
                    let total_gh = ARCHITECT_ROWS as f32 * cell_h + (ARCHITECT_ROWS - 1) as f32 * gap_g;
                    let gx0 = (sw - total_gw) * 0.5 + shake_x;
                    let gy0 = grid_top + (avail_h - total_gh) * 0.5 + shake_y;

                    draw_rectangle(
                        gx0 - 16.0,
                        gy0 - 14.0,
                        total_gw + 32.0,
                        total_gh + 28.0,
                        Color::from_rgba(12, 32, 24, 175),
                    );
                    draw_rectangle_lines(
                        gx0 - 16.0,
                        gy0 - 14.0,
                        total_gw + 32.0,
                        total_gh + 28.0,
                        2.0,
                        Color::from_rgba(178, 152, 82, 165),
                    );

                    let active_hand_spec = selected_hand.and_then(|hi| architect_board.hand.get(hi).copied());
                    let mut clicked_slot: Option<usize> = None;

                    for r in 0..ARCHITECT_ROWS {
                        for c in 0..ARCHITECT_COLS {
                            let idx = r * ARCHITECT_COLS + c;
                            let cx = gx0 + c as f32 * (cell_w + gap_g);
                            let cy = gy0 + r as f32 * (cell_h + gap_g);
                            let slot_rect = Rect::new(cx, cy, cell_w, cell_h);

                            if let Some(tile) = architect_board.slots[idx] {
                                let mat_shown = if jokers_disabled && tile.material == TileMaterial::Joker {
                                    TileMaterial::Normal
                                } else {
                                    tile.material
                                };
                                draw_tile_25d(
                                    &assets,
                                    &settings,
                                    tile.kind,
                                    mat_shown,
                                    false,
                                    Rect::new(cx + 4.0, cy + 2.0, cell_w - 10.0, cell_h - 10.0),
                                    5.0,
                                    true,
                                    false,
                                    false,
                                    false,
                                );
                            } else {
                                let hov = !input_blocked
                                    && !ascension.level_won
                                    && !ascension.pending_win_celebration
                                    && !ascension.run_lost
                                    && slot_rect.contains(Vec2::new(mx, my));
                                let will_match = active_hand_spec.is_some_and(|spec| {
                                    architect_board.would_match_at(spec, idx, mirror_on, jokers_disabled)
                                });

                                draw_rectangle(
                                    cx,
                                    cy,
                                    cell_w,
                                    cell_h,
                                    if will_match && hov {
                                        Color::from_rgba(44, 138, 86, 200)
                                    } else if will_match {
                                        Color::from_rgba(32, 92, 62, 135)
                                    } else if hov {
                                        Color::from_rgba(52, 82, 68, 175)
                                    } else {
                                        Color::from_rgba(22, 46, 36, 135)
                                    },
                                );
                                draw_rectangle_lines(
                                    cx,
                                    cy,
                                    cell_w,
                                    cell_h,
                                    if will_match { 2.8 } else { 1.4 },
                                    if will_match {
                                        Color::from_rgba(122, 248, 172, 235)
                                    } else if hov {
                                        Color::from_rgba(248, 214, 96, 220)
                                    } else {
                                        Color::from_rgba(116, 148, 128, 110)
                                    },
                                );

                                if hov && is_mouse_button_pressed(MouseButton::Left) && active_hand_spec.is_some() {
                                    clicked_slot = Some(idx);
                                }
                            }
                        }
                    }

                    // Draw 4-tile Hand centered above bottom bar
                    let hand_y = sh - bottom_h - hand_h + 10.0;
                    let hw = 66.0;
                    let hh = 86.0;
                    let hgap = 20.0;
                    let hlen = architect_board.hand.len();
                    let h_total = hlen as f32 * hw + (hlen.saturating_sub(1)) as f32 * hgap;
                    let hx0 = (sw - h_total) * 0.5;

                    draw_text(
                        "MAIN (cliquez une tuile puis une case verte pour fusionner) :",
                        hx0 - 10.0,
                        hand_y - 10.0,
                        15.0,
                        Color::from_rgba(242, 226, 168, 235),
                    );

                    for (hi, &spec) in architect_board.hand.iter().enumerate() {
                        let hx = hx0 + hi as f32 * (hw + hgap);
                        let rect = Rect::new(hx, hand_y, hw, hh);
                        let hov = !input_blocked && rect.contains(Vec2::new(mx, my));
                        let sel = selected_hand == Some(hi);
                        let mat_shown = if jokers_disabled && spec.material == TileMaterial::Joker {
                            TileMaterial::Normal
                        } else {
                            spec.material
                        };
                        draw_tile_25d(
                            &assets,
                            &settings,
                            spec.kind,
                            mat_shown,
                            false,
                            rect,
                            6.0,
                            true,
                            sel,
                            false,
                            hov,
                        );
                        if hov && is_mouse_button_pressed(MouseButton::Left) {
                            selected_hand = Some(hi);
                            sounds.play_select();
                        }
                    }

                    // Handle placement!
                    if let (Some(hi), Some(slot_idx)) = (selected_hand, clicked_slot) {
                        if let Some(res) = architect_board.place_tile(
                            hi,
                            slot_idx,
                            mirror_on,
                            jokers_disabled,
                        ) {
                            let r = slot_idx / ARCHITECT_COLS;
                            let c = slot_idx % ARCHITECT_COLS;
                            let px = gx0 + c as f32 * (cell_w + gap_g) + cell_w * 0.5;
                            let py = gy0 + r as f32 * (cell_h + gap_g) + cell_h * 0.5;

                            if !res.matched_specs.is_empty() {
                                let mv = RemovedMove {
                                    specs: res.matched_specs.clone(),
                                    positions: vec![board::TilePos { x: c as i32 * 2, y: r as i32 * 2, z: 0 }; res.matched_specs.len()],
                                    is_triplet: res.matched_specs.len() >= 3,
                                };
                                let jade_rem = architect_board.active_jade_count();
                                let bag_j = ascension.bag.joker_count();
                                let (_base, mult, total, coins_gained, penalty, speed_ok) =
                                    ascension.score_move(&mv, jade_rem, res.same_suit_neighbors as i64, bag_j);
                                let before_u = snapshot_unlocks(&meta);
                                meta.best_combo = meta.best_combo.max(ascension.combo_mult);
                                meta.best_single_move = meta.best_single_move.max(total);
                                meta.best_coins = meta.best_coins.max(ascension.coins);
                                if !jokers_disabled && mv.specs.iter().any(|s| s.material == TileMaterial::Joker) {
                                    meta.total_joker_pairs += 1;
                                }
                                if mv.is_triplet || mv.specs.len() >= 3 {
                                    meta.total_triplets += 1;
                                }
                                if speed_ok {
                                    meta.total_speed_pairs += 1;
                                }
                                if check_and_notify_unlocks(before_u, &meta, &mut floating_texts, sw, sh) {
                                    save::save_state(&settings, sounds.enabled, &meta);
                                }

                                Particle::spawn_burst(
                                    &mut particles,
                                    px,
                                    py,
                                    (14 + mult as usize * 3).min(34),
                                    mv.specs[0].kind.suit().color(),
                                    1.0,
                                );
                                FlyingToken::spawn_score_orbs(
                                    &mut flying_tokens,
                                    px,
                                    py,
                                    320.0,
                                    52.0,
                                    (3 + total / 120) as usize,
                                    Color::from_rgba(122, 246, 182, 255),
                                );
                                if coins_gained > 0 {
                                    FlyingToken::spawn_coins(&mut flying_tokens, px, py, 82.0, 74.0, coins_gained as usize);
                                    floating_texts.push(FloatingText::new(
                                        format!("+{coins_gained} P"),
                                        px + 44.0,
                                        py - 14.0,
                                        Color::from_rgba(255, 224, 82, 255),
                                        22.0,
                                    ));
                                }
                                floating_texts.push(FloatingText::new(
                                    format!("+{total}"),
                                    px,
                                    py - 10.0,
                                    Color::from_rgba(255, 224, 86, 255),
                                    32.0,
                                ));
                                if res.matched_specs.len() >= 3 {
                                    floating_texts.push(FloatingText::new(
                                        "MULTI-FUSION x3 !",
                                        px,
                                        py - 44.0,
                                        Color::from_rgba(255, 118, 152, 255),
                                        28.0,
                                    ));
                                }
                                if penalty > 0 {
                                    floating_texts.push(FloatingText::new(
                                        format!("-{penalty} (Boss)"),
                                        px - 36.0,
                                        py + 22.0,
                                        Color::from_rgba(255, 110, 100, 255),
                                        20.0,
                                    ));
                                }
                                sounds.play_pair_combo(mult as i32);
                            } else {
                                sounds.play_select();
                            }

                            if architect_board.has_no_moves()
                                && !ascension.level_won
                                && !ascension.pending_win_celebration
                            {
                                ascension.run_lost = true;
                                modal_grace = 0.75;
                                sounds.play_error();
                            }
                        }
                    }

                    rem_count = architect_board.remaining_to_place();
                    avail_pairs_count = if architect_board.is_full() { 0 } else { 1 };
                } else {
                    // Standard 2.5D Pyramid Ascension gameplay
                    let metrics = compute_board_metrics(
                        &board,
                        boss_left_margin,
                        top_h + boss_strip_h,
                        bottom_h,
                        shake_x,
                        shake_y,
                        view_zoom,
                        view_pan,
                    );
                    let draw_order = board.sorted_draw_indices();

                    let mut hovered_idx: Option<usize> = None;
                    if !input_blocked
                        && !ascension.level_won
                        && !ascension.pending_win_celebration
                        && !ascension.run_lost
                    {
                        for &idx in draw_order.iter().rev() {
                            let p = board.tiles[idx].pos;
                            if metrics.face_rect(p.x, p.y, p.z).contains(Vec2::new(mx, my)) {
                                hovered_idx = Some(idx);
                                break;
                            }
                        }
                    }

                    let fog_boss = matches!(ascension.boss, Some(BossKind::BrouillardJade));
                    for &idx in &draw_order {
                        let tile = board.tiles[idx];
                        let rect = metrics.face_rect(tile.pos.x, tile.pos.y, tile.pos.z);
                        let free = board.is_free(idx);
                        let is_hidden = fog_boss && tile.pos.z == 0 && !free;
                        let mat_shown = if jokers_disabled && tile.material == TileMaterial::Joker {
                            TileMaterial::Normal
                        } else {
                            tile.material
                        };
                        let is_sel = selected == Some(idx);
                        let is_hint = hint_pair.is_some_and(|(a, b)| a == idx || b == idx);
                        let is_hov = hovered_idx == Some(idx);
                        draw_tile_25d(
                            &assets,
                            &settings,
                            tile.kind,
                            mat_shown,
                            is_hidden,
                            rect,
                            metrics.bevel,
                            free,
                            is_sel,
                            is_hint,
                            is_hov,
                        );
                    }

                    if !input_blocked
                        && !ascension.level_won
                        && !ascension.pending_win_celebration
                        && !ascension.run_lost
                        && is_mouse_button_pressed(MouseButton::Left)
                    {
                        if let Some(idx) = hovered_idx {
                            if board.is_free(idx) {
                                match selected {
                                    None => {
                                        selected = Some(idx);
                                        sounds.play_select();
                                    }
                                    Some(prev) if prev == idx => {
                                        selected = None;
                                        sounds.play_ui_click();
                                    }
                                    Some(prev) => {
                                        if let Some(mv) = board.remove_pair_with_rules(
                                            prev,
                                            idx,
                                            mirror_on,
                                            trio_on,
                                            jokers_disabled,
                                        ) {
                                            let jade_rem = board.active_jade_count();
                                            let bag_j = ascension.bag.joker_count();
                                            let (_base, mult, total, coins_gained, penalty, speed_ok) =
                                                ascension.score_move(&mv, jade_rem, 0, bag_j);
                                            let before_u = snapshot_unlocks(&meta);
                                            meta.best_combo = meta.best_combo.max(ascension.combo_mult);
                                            meta.best_single_move = meta.best_single_move.max(total);
                                            meta.best_coins = meta.best_coins.max(ascension.coins);
                                            if !jokers_disabled && mv.specs.iter().any(|s| s.material == TileMaterial::Joker) {
                                                meta.total_joker_pairs += 1;
                                            }
                                            if mv.is_triplet || mv.specs.len() >= 3 {
                                                meta.total_triplets += 1;
                                            }
                                            if speed_ok {
                                                meta.total_speed_pairs += 1;
                                            }
                                            if check_and_notify_unlocks(before_u, &meta, &mut floating_texts, sw, sh) {
                                                save::save_state(&settings, sounds.enabled, &meta);
                                            }

                                            for (pos, spec) in
                                                mv.positions.iter().zip(mv.specs.iter())
                                            {
                                                let r = metrics.face_rect(pos.x, pos.y, pos.z);
                                                let burst_n = (10 + mult as usize * 3).min(30);
                                                let spd = 0.85 + (mult as f32 * 0.12).min(0.8);
                                                let col = if spec.material == TileMaterial::Gold {
                                                    Color::from_rgba(255, 212, 62, 255)
                                                } else if spec.material == TileMaterial::Joker
                                                    && !jokers_disabled
                                                {
                                                    Color::from_rgba(202, 118, 255, 255)
                                                } else {
                                                    spec.kind.suit().color()
                                                };
                                                Particle::spawn_burst(
                                                    &mut particles,
                                                    r.x + r.w * 0.5,
                                                    r.y + r.h * 0.5,
                                                    burst_n,
                                                    col,
                                                    spd,
                                                );
                                            }

                                            let p_last = mv.positions[1];
                                            let r2 = metrics.face_rect(p_last.x, p_last.y, p_last.z);
                                            let ox = r2.x + r2.w * 0.5;
                                            let oy = r2.y + r2.h * 0.5;

                                            // Flying score orbs streaking straight into the Score bar!
                                            FlyingToken::spawn_score_orbs(
                                                &mut flying_tokens,
                                                ox,
                                                oy,
                                                320.0,
                                                52.0,
                                                (3 + total / 120) as usize,
                                                if total >= 400 {
                                                    Color::from_rgba(255, 148, 240, 255)
                                                } else {
                                                    Color::from_rgba(255, 224, 92, 255)
                                                },
                                            );
                                            if coins_gained > 0 {
                                                FlyingToken::spawn_coins(
                                                    &mut flying_tokens,
                                                    ox,
                                                    oy,
                                                    82.0,
                                                    74.0,
                                                    coins_gained as usize,
                                                );
                                            }

                                            floating_texts.push(FloatingText::new(
                                                format!("+{total}"),
                                                ox,
                                                r2.y,
                                                if total >= 400 {
                                                    Color::from_rgba(255, 168, 248, 255)
                                                } else {
                                                    Color::from_rgba(255, 224, 86, 255)
                                                },
                                                30.0 + (mult as f32 * 2.5).min(18.0),
                                            ));
                                            if mv.is_triplet {
                                                floating_texts.push(FloatingText::new(
                                                    "TRIO x3 !",
                                                    ox,
                                                    r2.y - 60.0,
                                                    Color::from_rgba(255, 112, 132, 255),
                                                    30.0,
                                                ));
                                            }
                                            if mult >= 2 {
                                                floating_texts.push(FloatingText::new(
                                                    format!("x{mult} !"),
                                                    ox,
                                                    r2.y - 32.0,
                                                    Color::from_rgba(88, 240, 202, 255),
                                                    25.0 + (mult as f32 * 1.5).min(12.0),
                                                ));
                                            }
                                            if speed_ok {
                                                floating_texts.push(FloatingText::new(
                                                    "RAPIDE !",
                                                    ox - 46.0,
                                                    r2.y - 10.0,
                                                    Color::from_rgba(82, 238, 232, 255),
                                                    20.0,
                                                ));
                                            }
                                            if coins_gained > 0 {
                                                floating_texts.push(FloatingText::new(
                                                    format!("+{coins_gained} P"),
                                                    ox + 48.0,
                                                    r2.y - 8.0,
                                                    Color::from_rgba(255, 222, 82, 255),
                                                    22.0,
                                                ));
                                            }
                                            if penalty > 0 {
                                                floating_texts.push(FloatingText::new(
                                                    format!("-{penalty} (Boss)"),
                                                    ox - 38.0,
                                                    r2.y + 20.0,
                                                    Color::from_rgba(255, 110, 100, 255),
                                                    20.0,
                                                ));
                                            }
                                            if mult >= 3 || mv.is_triplet {
                                                screen_shake = (0.35 + mult as f32 * 0.08).min(0.8);
                                                shockwaves.push(Shockwave::new(
                                                    ox,
                                                    oy,
                                                    120.0 + mult as f32 * 18.0,
                                                    Color::from_rgba(92, 238, 198, 220),
                                                ));
                                            }

                                            sounds.play_pair_combo(mult as i32);
                                            selected = None;
                                            hint_pair = None;
                                            if board.is_cleared()
                                                && !ascension.level_won
                                                && !ascension.pending_win_celebration
                                            {
                                                ascension.run_lost = true;
                                                modal_grace = 0.75;
                                                sounds.play_error();
                                            }
                                        } else {
                                            selected = Some(idx);
                                            sounds.play_select();
                                        }
                                    }
                                }
                            } else {
                                sounds.play_error();
                            }
                        }
                    }

                    rem_count = board.remaining_count();
                    avail_pairs_count = board
                        .available_pairs_with_rules(mirror_on, jokers_disabled)
                        .len();
                }

                Shockwave::update_and_draw(&mut shockwaves, dt);
                Particle::update_and_draw(&mut particles, dt);
                FlyingToken::update_and_draw(&mut flying_tokens, dt);
                FloatingText::update_and_draw(&mut floating_texts, dt);

                // Bottom bar with Radio button
                draw_rectangle(
                    0.0,
                    sh - bottom_h,
                    sw,
                    bottom_h,
                    Color::from_rgba(12, 26, 20, 235),
                );
                draw_line(
                    0.0,
                    sh - bottom_h,
                    sw,
                    sh - bottom_h,
                    2.0,
                    Color::from_rgba(190, 158, 70, 170),
                );

                let shuffle_tax = if matches!(ascension.boss, Some(BossKind::TaxeImperiale)) {
                    3
                } else {
                    0
                };
                let shuffle_lbl = if shuffle_tax > 0 {
                    format!("Melanger ({shuffle_tax} P)")
                } else {
                    "Melanger".to_string()
                };

                let by = sh - bottom_h + 11.0;
                draw_zoom_controls(18.0, by + 8.0, &mut view_zoom, &mut view_pan, !input_blocked && !is_architect);

                let gap = 14.0;
                let btn_w = 190.0;
                let start_x = (sw - (btn_w * 4.0 + gap * 3.0)) * 0.5 + 48.0;

                let mut b_hint = Button::new(
                    Rect::new(start_x, by, btn_w, 50.0),
                    "Indice",
                    Color::from_rgba(38, 108, 118, 255),
                );
                b_hint.enabled = !is_architect
                    && avail_pairs_count > 0
                    && !ascension.level_won
                    && !ascension.pending_win_celebration
                    && !ascension.run_lost
                    && !input_blocked;
                if b_hint.draw_and_check() {
                    sounds.play_ui_click();
                    hint_pair = board.find_hint_with_rules(mirror_on, jokers_disabled);
                }

                let mut b_shuf = Button::new(
                    Rect::new(start_x + btn_w + gap, by, btn_w, 50.0),
                    shuffle_lbl,
                    Color::from_rgba(126, 92, 36, 255),
                );
                b_shuf.enabled = rem_count >= 2
                    && !ascension.level_won
                    && !ascension.pending_win_celebration
                    && !ascension.run_lost
                    && !input_blocked
                    && ascension.coins >= shuffle_tax;
                if b_shuf.draw_and_check() {
                    ascension.coins -= shuffle_tax;
                    ascension.cascade_streak = 0;
                    if shuffle_tax > 0 {
                        if let Some(boss) = ascension.boss {
                            ascension.boss_taunt = boss.taunt_trigger().to_string();
                            ascension.boss_flash = 1.0;
                        }
                    }
                    sounds.play_shuffle();
                    if is_architect {
                        architect_board.clear_grid_for_shuffle(ui_rng.next_u64());
                    } else {
                        board.shuffle_remaining();
                        selected = None;
                        hint_pair = None;
                    }
                }

                draw_radio_button(
                    Rect::new(start_x + (btn_w + gap) * 2.0, by, btn_w, 50.0),
                    &mut sounds,
                    !input_blocked,
                );

                let mut b_menu = Button::new(
                    Rect::new(start_x + (btn_w + gap) * 3.0, by, btn_w, 50.0),
                    "Menu",
                    Color::from_rgba(104, 52, 52, 255),
                );
                b_menu.enabled = !input_blocked;
                if b_menu.draw_and_check() {
                    sounds.play_ui_click();
                    state = GameState::Menu;
                }

                if ascension.run_complete_modal && !input_blocked {
                    let mw = (sw * 0.62).clamp(540.0, 760.0);
                    let mx_box = (sw - mw) * 0.5;
                    draw_rectangle(
                        mx_box,
                        sh * 0.25,
                        mw,
                        270.0,
                        Color::from_rgba(16, 36, 26, 248),
                    );
                    draw_rectangle_lines(
                        mx_box,
                        sh * 0.25,
                        mw,
                        270.0,
                        4.0,
                        Color::from_rgba(255, 214, 72, 255),
                    );
                    draw_centered_wrapped_text(
                        "VICTOIRE ! Boss Final vaincu !",
                        sw * 0.5,
                        sh * 0.25 + 56.0,
                        mw - 48.0,
                        36.0,
                        40.0,
                        Color::from_rgba(255, 224, 102, 255),
                    );
                    draw_centered_wrapped_text(
                        &format!("Score : {} / {}", ascension.score, ascension.target),
                        sw * 0.5,
                        sh * 0.25 + 98.0,
                        mw - 48.0,
                        24.0,
                        26.0,
                        Color::from_rgba(214, 242, 220, 255),
                    );
                    draw_centered_wrapped_text(
                        "Set Trio d'Or debloque ! Voulez-vous pousser votre build en Mode Infini ?",
                        sw * 0.5,
                        sh * 0.25 + 136.0,
                        mw - 60.0,
                        19.0,
                        23.0,
                        Color::from_rgba(222, 186, 255, 245),
                    );
                    let gap_b = 18.0;
                    let bw = 240.0;
                    let bx = sw * 0.5 - bw - gap_b * 0.5;
                    let mut endless_btn = Button::new(
                        Rect::new(bx, sh * 0.25 + 190.0, bw, 52.0),
                        "Mode Infini (Acte 5+)",
                        Color::from_rgba(128, 56, 178, 255),
                    );
                    let mut menu_btn = Button::new(
                        Rect::new(bx + bw + gap_b, sh * 0.25 + 190.0, bw, 52.0),
                        "Retour au Menu",
                        Color::from_rgba(104, 52, 52, 255),
                    );
                    endless_btn.enabled = modal_grace <= 0.0;
                    menu_btn.enabled = modal_grace <= 0.0;
                    if endless_btn.draw_and_check() {
                        sounds.play_ui_click();
                        ascension.endless_mode = true;
                        ascension.run_complete_modal = false;
                        ascension.record_shop_discoveries(&mut meta);
                        state = GameState::Shop;
                    }
                    if menu_btn.draw_and_check() {
                        sounds.play_ui_click();
                        state = GameState::Menu;
                    }
                } else if ascension.level_won && !input_blocked {
                    let mw = (sw * 0.58).clamp(520.0, 740.0);
                    let mx_box = (sw - mw) * 0.5;
                    draw_rectangle(
                        mx_box,
                        sh * 0.28,
                        mw,
                        244.0,
                        Color::from_rgba(16, 36, 26, 245),
                    );
                    draw_rectangle_lines(
                        mx_box,
                        sh * 0.28,
                        mw,
                        244.0,
                        3.5,
                        Color::from_rgba(255, 214, 92, 255),
                    );
                    let msg = if ascension.boss.is_some() {
                        format!("Boss de l'Acte {} vaincu !", ascension.act)
                    } else {
                        format!(
                            "Acte {} - Manche {} reussie !",
                            ascension.act, ascension.round_in_act
                        )
                    };
                    draw_centered_wrapped_text(
                        &msg,
                        sw * 0.5,
                        sh * 0.28 + 56.0,
                        mw - 48.0,
                        34.0,
                        38.0,
                        Color::from_rgba(255, 224, 110, 255),
                    );
                    draw_centered_wrapped_text(
                        &format!("Score : {} / {}", ascension.score, ascension.target),
                        sw * 0.5,
                        sh * 0.28 + 94.0,
                        mw - 48.0,
                        23.0,
                        26.0,
                        Color::from_rgba(210, 238, 216, 255),
                    );
                    draw_centered_wrapped_text(
                        &ascension.last_payout_summary,
                        sw * 0.5,
                        sh * 0.28 + 130.0,
                        mw - 48.0,
                        20.0,
                        24.0,
                        Color::from_rgba(255, 218, 86, 255),
                    );

                    let gap_b = 18.0;
                    let bw = 220.0;
                    let bx = sw * 0.5 - bw - gap_b * 0.5;
                    let mut shop_btn = Button::new(
                        Rect::new(bx, sh * 0.28 + 164.0, bw, 52.0),
                        "Ouvrir la Boutique",
                        Color::from_rgba(38, 124, 78, 255),
                    );
                    let mut menu_btn = Button::new(
                        Rect::new(bx + bw + gap_b, sh * 0.28 + 164.0, bw, 52.0),
                        "Menu",
                        Color::from_rgba(104, 52, 52, 255),
                    );
                    shop_btn.enabled = modal_grace <= 0.0;
                    menu_btn.enabled = modal_grace <= 0.0;
                    if shop_btn.draw_and_check() {
                        sounds.play_ui_click();
                        ascension.record_shop_discoveries(&mut meta);
                        save::save_state(&settings, sounds.enabled, &meta);
                        state = GameState::Shop;
                    }
                    if menu_btn.draw_and_check() {
                        sounds.play_ui_click();
                        state = GameState::Menu;
                    }
                } else if ascension.run_lost && !input_blocked {
                    draw_rectangle(
                        sw * 0.24,
                        sh * 0.30,
                        sw * 0.52,
                        206.0,
                        Color::from_rgba(38, 18, 18, 245),
                    );
                    draw_rectangle_lines(
                        sw * 0.24,
                        sh * 0.30,
                        sw * 0.52,
                        206.0,
                        3.5,
                        Color::from_rgba(220, 86, 76, 255),
                    );
                    draw_centered_wrapped_text(
                        "Fin de partie - Score insuffisant",
                        sw * 0.5,
                        sh * 0.30 + 64.0,
                        sw * 0.48,
                        30.0,
                        34.0,
                        Color::from_rgba(255, 190, 180, 255),
                    );

                    let gap_b = 18.0;
                    let bw = 210.0;
                    let bx = sw * 0.5 - bw - gap_b * 0.5;
                    let mut retry_btn = Button::new(
                        Rect::new(bx, sh * 0.30 + 124.0, bw, 50.0),
                        "Rejouer",
                        Color::from_rgba(148, 58, 42, 255),
                    );
                    let mut menu_btn = Button::new(
                        Rect::new(bx + bw + gap_b, sh * 0.30 + 124.0, bw, 50.0),
                        "Menu",
                        Color::from_rgba(104, 52, 52, 255),
                    );
                    retry_btn.enabled = modal_grace <= 0.0;
                    menu_btn.enabled = modal_grace <= 0.0;
                    if retry_btn.draw_and_check() {
                        sounds.play_shuffle();
                        state = GameState::AscensionSelect;
                    }
                    if menu_btn.draw_and_check() {
                        sounds.play_ui_click();
                        state = GameState::Menu;
                    }
                } else if !is_architect
                    && avail_pairs_count == 0
                    && !ascension.level_won
                    && !ascension.pending_win_celebration
                    && !ascension.run_lost
                {
                    let msg = if shuffle_tax > 0 && ascension.coins < shuffle_tax {
                        "Aucune paire libre et pas assez de pieces !"
                    } else {
                        "Aucune paire libre - Cliquez sur Melanger !"
                    };
                    let md = measure_text(msg, None, 22, 1.0);
                    draw_rectangle(
                        (sw - md.width) * 0.5 - 18.0,
                        top_h + boss_strip_h + 10.0,
                        md.width + 36.0,
                        38.0,
                        Color::from_rgba(120, 42, 36, 230),
                    );
                    draw_text(
                        msg,
                        (sw - md.width) * 0.5,
                        top_h + boss_strip_h + 36.0,
                        22.0,
                        WHITE,
                    );
                }
            }

            GameState::Shop => {
                let top_h = 80.0;
                draw_top_bar_bg(sw, top_h);

                let title = format!("Boutique  -  Pieces : {} P", ascension.coins);
                draw_text(
                    &title,
                    22.0,
                    48.0,
                    28.0,
                    Color::from_rgba(255, 214, 92, 255),
                );

                let slot_info = format!(
                    "Tal: {}/4  |  Sc: {}/2",
                    ascension.talismans.len(),
                    ascension.seals.len()
                );
                draw_text(
                    &slot_info,
                    sw - 700.0,
                    47.0,
                    20.0,
                    Color::from_rgba(220, 236, 224, 245),
                );

                let b_coll = Button::new(
                    Rect::new(sw - 504.0, 20.0, 110.0, 40.0),
                    "Collection",
                    Color::from_rgba(108, 62, 128, 255),
                );
                let b_info = Button::new(
                    Rect::new(sw - 384.0, 20.0, 104.0, 40.0),
                    "Familles",
                    Color::from_rgba(42, 86, 108, 255),
                );
                let b_set = Button::new(
                    Rect::new(sw - 270.0, 20.0, 122.0, 40.0),
                    "Parametres",
                    Color::from_rgba(88, 78, 54, 255),
                );
                let b_menu = Button::new(
                    Rect::new(sw - 138.0, 20.0, 118.0, 40.0),
                    "Menu",
                    Color::from_rgba(104, 52, 52, 255),
                );
                if b_coll.draw_and_check() && !input_blocked {
                    sounds.play_ui_click();
                    selected_collection_item = None;
                    modal = ActiveModal::Collection;
                }
                if b_info.draw_and_check() && !input_blocked {
                    sounds.play_ui_click();
                    selected_info_suit = None;
                    modal = ActiveModal::Info;
                }
                if b_set.draw_and_check() && !input_blocked {
                    sounds.play_ui_click();
                    modal = ActiveModal::Settings;
                }
                if b_menu.draw_and_check() && !input_blocked {
                    sounds.play_ui_click();
                    state = GameState::Menu;
                }

                let (g_cnt, j_cnt, k_cnt) = ascension.bag.material_counts();
                let bag_str = format!(
                    "Sac (52 tuiles) : {} Or  |  {} Jade  |  {} / 4 Joker (?)",
                    g_cnt, j_cnt, k_cnt
                );
                draw_text(
                    &bag_str,
                    82.0,
                    top_h + 34.0,
                    20.0,
                    Color::from_rgba(218, 236, 222, 240),
                );

                let boss_preview = format!(
                    "Prochain Boss (Acte {}) : {} ({})",
                    ascension.act,
                    ascension.upcoming_boss.persona_name(),
                    ascension.upcoming_boss.description()
                );
                assets.draw_boss_emblem(
                    MetaProgress::boss_id(ascension.upcoming_boss),
                    Rect::new(26.0, top_h + 14.0, 48.0, 48.0),
                    WHITE,
                );
                draw_text(
                    &boss_preview,
                    82.0,
                    top_h + 60.0,
                    18.0,
                    Color::from_rgba(255, 174, 152, 240),
                );

                // Shop owned Power Tile Tray (right side of header strip) with Reorder + Sell/Replace!
                let tray_x = (sw - 426.0).max(580.0);
                let (shop_tip, sold_any) = draw_power_tray(
                    &assets,
                    &mut ascension,
                    &sounds,
                    tray_x,
                    top_h + 16.0,
                    58.0,
                    74.0,
                    8.0,
                    !input_blocked,
                    true,
                    false,
                    &mut drag_talisman,
                    &mut drag_seal,
                    &mut flying_tokens,
                );
                if shop_tip.is_some() {
                    pending_tooltip = shop_tip;
                }
                if sold_any {
                    save::save_state(&settings, sounds.enabled, &meta);
                }

                let card_gap = 18.0;
                let card_w = ((sw - 64.0 - card_gap * 3.0) / 4.0).clamp(210.0, 310.0);
                let card_h = (sh - top_h - 134.0 - 94.0).clamp(265.0, 340.0);
                let total_cw = card_w * 4.0 + card_gap * 3.0;
                let start_cx = (sw - total_cw) * 0.5;
                let card_y = top_h + 130.0;

                let full_talismans = ascension.talismans.len() >= 4;
                let full_seals = ascension.seals.len() >= 2;
                let mut buy_idx: Option<usize> = None;
                for (i, item) in ascension.shop_items.iter().enumerate() {
                    let rect = Rect::new(
                        start_cx + (i as f32) * (card_w + card_gap),
                        card_y,
                        card_w,
                        card_h,
                    );
                    if item.draw_card(&assets, rect, ascension.coins, full_talismans, full_seals)
                        && !input_blocked
                    {
                        buy_idx = Some(i);
                    }
                }

                if let Some(i) = buy_idx {
                    if ascension.purchase_shop_item(i, &mut ui_rng) {
                        sounds.play_shop_buy();
                        save::save_state(&settings, sounds.enabled, &meta);
                    }
                }

                let gap = 18.0;
                let bw = 230.0;
                let bx = (sw - (bw * 3.0 + gap * 2.0)) * 0.5;
                let by = sh - 80.0;

                let mut reroll_btn = Button::new(
                    Rect::new(bx, by, bw, 52.0),
                    format!("Relancer ({} P)", ascension.reroll_cost),
                    Color::from_rgba(128, 92, 36, 255),
                );
                reroll_btn.enabled = !input_blocked && ascension.coins >= ascension.reroll_cost;
                if reroll_btn.draw_and_check() {
                    ascension.coins -= ascension.reroll_cost;
                    ascension.reroll_cost += 1;
                    ascension.refresh_shop_items(&mut ui_rng, &meta);
                    ascension.record_shop_discoveries(&mut meta);
                    save::save_state(&settings, sounds.enabled, &meta);
                    sounds.play_shuffle();
                }

                draw_radio_button(Rect::new(bx + bw + gap, by, bw, 52.0), &mut sounds, !input_blocked);

                let next_lbl = if ascension.round_in_act == 2 {
                    "Affronter le BOSS !"
                } else {
                    "Manche suivante"
                };
                let mut next_btn = Button::new(
                    Rect::new(bx + (bw + gap) * 2.0, by, bw, 52.0),
                    next_lbl,
                    if ascension.round_in_act == 2 {
                        Color::from_rgba(164, 48, 46, 255)
                    } else {
                        Color::from_rgba(38, 122, 78, 255)
                    },
                );
                next_btn.enabled = !input_blocked;
                if next_btn.draw_and_check() {
                    sounds.play_ui_click();
                    ascension.advance_round(&mut ui_rng, &mut meta);
                    save::save_state(&settings, sounds.enabled, &meta);
                    if ascension.starter == AscensionStarter::Architecte {
                        architect_board = ArchitectBoard::new(&ascension.bag, ui_rng.next_u64());
                        selected_hand = Some(0);
                    } else {
                        board = new_ascension_board(&ascension, &mut ui_rng);
                    }
                    view_zoom = 1.0;
                    view_pan = Vec2::ZERO;
                    modal_grace = 0.0;
                    selected = None;
                    hint_pair = None;
                    floating_texts.clear();
                    flying_tokens.clear();
                    particles.clear();
                    shockwaves.clear();
                    state = GameState::Ascension;
                }
            }
        }

        if !input_blocked {
            if let Some((ax, ay, title, subtitle, body, accent)) = pending_tooltip {
                draw_tooltip(ax, ay, &title, &subtitle, &body, accent);
            }
        }

        match modal {
            ActiveModal::None => {}
            ActiveModal::Settings => {
                let mut snd_flag = sounds.enabled;
                let act = draw_settings_modal(&assets, &mut settings, &mut snd_flag);
                if snd_flag != sounds.enabled {
                    sounds.set_enabled(snd_flag);
                }
                if act.test_gong {
                    sounds.play_gong();
                } else if act.clicked_any {
                    sounds.play_ui_click();
                    save::save_state(&settings, sounds.enabled, &meta);
                }
                if act.changed_classic_size && state == GameState::Classic {
                    let preset = if settings.large_classic_board {
                        ClassicBoardPreset::PetitJardin
                    } else {
                        ClassicBoardPreset::MoyenPagode
                    };
                    selected_classic_mode = ClassicModeKind::Preset(preset);
                    classic_board_seed = ui_rng.next_u64();
                    let (nb, nt) =
                        new_classic_board_for_mode(selected_classic_mode, classic_board_seed);
                    board = nb;
                    classic_title = nt;
                    classic_win_recorded = false;
                    classic_shuffles_left = 2;
                    classic_used_shuffle_or_hint = false;
                    classic_got_purist_star = false;
                    classic_elapsed_secs = 0.0;
                    classic_new_record = false;
                    view_zoom = 1.0;
                    view_pan = Vec2::ZERO;
                    selected = None;
                    hint_pair = None;
                }
                if act.close {
                    save::save_state(&settings, sounds.enabled, &meta);
                    modal = ActiveModal::None;
                }
            }
            ActiveModal::Info => {
                let show_asc = matches!(state, GameState::Ascension | GameState::Shop);
                let rem_by_suit = board.remaining_by_suit();
                if draw_info_modal(
                    &assets,
                    &settings,
                    show_asc,
                    &ascension.suit_base_bonus,
                    &ascension.suit_mult_bonus,
                    &rem_by_suit,
                    &mut selected_info_suit,
                ) {
                    sounds.play_ui_click();
                    selected_info_suit = None;
                    modal = ActiveModal::None;
                }
            }
            ActiveModal::Collection => {
                if draw_collection_modal(
                    &assets,
                    &meta,
                    &mut collection_tab,
                    &mut talisman_filter,
                    &mut selected_collection_item,
                ) {
                    sounds.play_ui_click();
                    selected_collection_item = None;
                    modal = ActiveModal::None;
                }
            }
        }

        next_frame().await;
    }
}
