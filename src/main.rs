mod audio;
mod board;
mod save;
mod tiles;
mod ui;

use macroquad::prelude::*;
use std::collections::VecDeque;

use audio::SoundBank;
use board::{
    ascension_layout, ascension_reserve_layout, classic_journey_config, ArchitectBoard,
    AscensionStarter, Board, ClassicBoardPreset, RemovedMove, Rng, TileBag, ARCHITECT_COLS,
    ARCHITECT_ROWS,
};
use tiles::{
    draw_power_tile_25d, draw_spell_tile_25d, draw_tile_25d, Suit, TileAssets, TileMaterial,
    TileMetrics, VisualSettings,
};
use ui::{
    draw_ascension_tutorial_modal, draw_bag_workshop_modal, draw_centered_wrapped_text,
    draw_collection_modal, draw_info_modal, draw_mini_suit_tile, draw_sequence_strip,
    draw_settings_modal, draw_star_5, draw_tooltip, draw_top_bar_bg, draw_unlock_recap_modal,
    draw_wrapped_text, format_compact_score, format_duration, BossKind, Button, CollectionItem,
    CollectionTab, FloatingText, FlyingToken, MetaProgress, OrderedSequence, Particle,
    RuleSealKind, RunVoucher, ScoreEffectTier, SequenceReq, Shockwave, ShopCardContext, ShopItem,
    ShopOffer, SpellKind, TalismanCategory, TalismanKind, TutorialModalAction, UnlockCondition,
    UnlockRecapItem, UnlockVisual,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TriggerSource {
    Equation,
    Talisman(usize),
    Seal(usize),
    Triplet,
}

#[derive(Clone, Debug)]
struct ScoreTriggerStep {
    source: TriggerSource,
    label: String,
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
enum ConfirmAction {
    EndAscensionRun,
    OverwriteWithStarter(AscensionStarter),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ActiveModal {
    None,
    Settings,
    Info,
    Collection,
    BagWorkshop,
    AscensionTutorial,
    Confirm(ConfirmAction),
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
    digit_base_bonus: [i32; 9],
    digit_mult_bonus: [i32; 9],
    bag_purge_cost: i32,
    bag: TileBag,
    /// `(kind, level)` where `level` is `1..=3`.
    talismans: Vec<(TalismanKind, u8)>,
    talisman_pops: [f32; 5],
    seals: Vec<RuleSealKind>,
    seal_pops: [f32; 3],
    spells: Vec<SpellKind>,
    spell_pops: [f32; 3],
    vouchers: Vec<RunVoucher>,
    stash: Vec<board::TileSpec>,
    last_move_from_stash: bool,
    eclipse_next_move: bool,
    align_zen_moves: u8,
    boss_neutralized: bool,
    spell_cast_this_round: bool,
    run_spells_cast: usize,
    run_glass_shattered: usize,
    run_sequences_completed: usize,
    encre_bonus_base: i64,
    fourneau_bonus_mult: i64,
    horloge_bonus_mult: i64,
    suits_played_mask: u8,
    round_pairs_played: usize,
    voeu_double_talismans: bool,
    forge_pair_counter: usize,
    trigger_queue: VecDeque<ScoreTriggerStep>,
    trigger_timer: f32,
    trigger_step_idx: usize,
    active_trigger_badges: Vec<(TriggerSource, String, Color, f32)>,
    active_calc_label: String,
    active_calc_badge: String,
    active_calc_color: Color,
    calc_banner_timer: f32,
    pending_tally_score: Option<i64>,
    pending_was_triplet: bool,
    pending_climax_tier: Option<ScoreEffectTier>,
    cascade_streak: i32,
    boss_taunt: String,
    boss_flash: f32,
    boss_hurt_flash: f32,
    boss_intro_timer: f32,
    boss_phase2_triggered: bool,
    pending_boss_phase2: bool,
    shop_items: Vec<ShopItem>,
    reroll_cost: i32,
    level_won: bool,
    run_lost: bool,
    loss_reason: String,
    active_sequence: OrderedSequence,
    rollback_used_in_act: bool,
    pending_replace_shop_idx: Option<usize>,
    skip_reward_seed: u64,
}

impl AscensionRun {
    fn new(starter: AscensionStarter, rng: &mut Rng, meta: &MetaProgress) -> Self {
        let defeated_boss_ids = Vec::new();
        let upcoming_boss = Self::roll_boss(rng, 1, &defeated_boss_ids);
        let bag = TileBag::new_for_starter(starter, rng);
        let mut seals = Vec::new();
        let mut spells = Vec::new();
        let start_coins = match starter {
            AscensionStarter::Equilibre => {
                spells.push(SpellKind::ToucheOr);
                5
            }
            AscensionStarter::ForetJade | AscensionStarter::SablierVent => 5,
            AscensionStarter::Architecte => 6,
            AscensionStarter::TrioOr => {
                seals.push(RuleSealKind::Trio);
                5
            }
            AscensionStarter::Arcaniste => {
                seals.push(RuleSealKind::SceauArcane);
                spells.push(SpellKind::ToucheOr);
                spells.push(SpellKind::TempoInfini);
                5
            }
            AscensionStarter::Reserve => 6,
        };
        let mut run = Self {
            starter,
            act: 1,
            round_in_act: 1,
            endless_mode: false,
            run_complete_modal: false,
            boss: None,
            upcoming_boss,
            defeated_boss_ids,
            coins: start_coins,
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
            digit_base_bonus: [0; 9],
            digit_mult_bonus: [0; 9],
            bag_purge_cost: 4,
            bag,
            talismans: Vec::new(),
            talisman_pops: [0.0; 5],
            seals,
            seal_pops: [0.0; 3],
            spells,
            spell_pops: [0.0; 3],
            vouchers: Vec::new(),
            stash: Vec::new(),
            last_move_from_stash: false,
            eclipse_next_move: false,
            align_zen_moves: 0,
            boss_neutralized: false,
            spell_cast_this_round: false,
            run_spells_cast: 0,
            run_glass_shattered: 0,
            run_sequences_completed: 0,
            encre_bonus_base: 0,
            fourneau_bonus_mult: 0,
            horloge_bonus_mult: 0,
            suits_played_mask: 0,
            round_pairs_played: 0,
            voeu_double_talismans: false,
            forge_pair_counter: 0,
            trigger_queue: VecDeque::new(),
            trigger_timer: 0.0,
            trigger_step_idx: 0,
            active_trigger_badges: Vec::new(),
            active_calc_label: String::new(),
            active_calc_badge: String::new(),
            active_calc_color: Color::from_rgba(255, 224, 118, 255),
            calc_banner_timer: 0.0,
            pending_tally_score: None,
            pending_was_triplet: false,
            pending_climax_tier: None,
            cascade_streak: 0,
            boss_taunt: String::new(),
            boss_flash: 0.0,
            boss_hurt_flash: 0.0,
            boss_intro_timer: 0.0,
            boss_phase2_triggered: false,
            pending_boss_phase2: false,
            shop_items: Vec::new(),
            reroll_cost: 2,
            level_won: false,
            run_lost: false,
            loss_reason: String::new(),
            active_sequence: Self::roll_sequence(rng, 1),
            rollback_used_in_act: false,
            pending_replace_shop_idx: None,
            skip_reward_seed: rng.next_u64(),
        };
        run.refresh_shop_items(rng, meta);
        run
    }

    fn roll_sequence(rng: &mut Rng, act: usize) -> OrderedSequence {
        let main = [Suit::Bamboo, Suit::Circle, Suit::Character];
        let s1 = main[rng.gen_range(main.len())];
        let mut s2 = main[rng.gen_range(main.len())];
        while s2 == s1 {
            s2 = main[rng.gen_range(main.len())];
        }
        let steps = match rng.gen_range(6) {
            0 => [SequenceReq::Suit(s1), SequenceReq::Suit(s2), SequenceReq::Suit(s1)],
            1 => [SequenceReq::AnyEven, SequenceReq::AnyOdd, SequenceReq::Suit(s1)],
            2 => [SequenceReq::Suit(s1), SequenceReq::HigherDigit, SequenceReq::HigherDigit],
            3 => [SequenceReq::Suit(s1), SequenceReq::LowerDigit, SequenceReq::AnyEven],
            4 => [SequenceReq::Suit(s1), SequenceReq::AnySpecial, SequenceReq::Suit(s2)],
            _ => [SequenceReq::Suit(s1), SequenceReq::AnyOdd, SequenceReq::Suit(s2)],
        };
        OrderedSequence {
            steps,
            progress: 0,
            last_digit: None,
            reward_mult_tenths: (15 + (act as i64 * 2)).min(25),
            reward_coins: 3 + (act as i32 / 2).min(4),
        }
    }

    /// Returns `(can_skip, next_act, next_round, reward_label)` for the upcoming combat.
    /// Bosses (round 3) can NEVER be skipped.
    fn skip_wave_info(&self, meta: &MetaProgress) -> (bool, usize, usize, String) {
        let (next_act, next_round) = if self.round_in_act < 3 {
            (self.act, self.round_in_act + 1)
        } else {
            (self.act + 1, 1)
        };
        if next_round == 3 {
            return (false, next_act, next_round, "Boss obligatoire".to_string());
        }
        let mut r = Rng::new(self.skip_reward_seed ^ ((next_act as u64) << 16) ^ (next_round as u64));
        let label = match r.gen_range(4) {
            0 => {
                let avail: Vec<TalismanKind> = TalismanKind::all()
                    .into_iter()
                    .filter(|t| t.is_unlocked(meta) && !self.has_talisman(*t))
                    .collect();
                if !avail.is_empty() && self.talismans.len() < 4 {
                    let chosen = avail[r.gen_range(avail.len())];
                    format!("+Talisman: {}", chosen.title())
                } else {
                    "+2 Tuiles VERRE".to_string()
                }
            }
            1 => "+2 Tuiles BOMBE".to_string(),
            2 => "+2 Tuiles PRISME".to_string(),
            _ => "+2 Tuiles VERRE".to_string(),
        };
        (true, next_act, next_round, label)
    }

    /// Skips the upcoming non-Boss wave (0 coins, 0 shop) in exchange for its strategic reward,
    /// jumping straight into the wave after it.
    fn execute_skip_wave(&mut self, rng: &mut Rng, meta: &mut MetaProgress) -> Option<String> {
        let (can_skip, next_act, next_round, _) = self.skip_wave_info(meta);
        if !can_skip {
            return None;
        }
        let mut r = Rng::new(self.skip_reward_seed ^ ((next_act as u64) << 16) ^ (next_round as u64));
        let reward_msg = match r.gen_range(4) {
            0 => {
                let avail: Vec<TalismanKind> = TalismanKind::all()
                    .into_iter()
                    .filter(|t| t.is_unlocked(meta) && !self.has_talisman(*t))
                    .collect();
                if !avail.is_empty() && self.talismans.len() < 4 {
                    let chosen = avail[r.gen_range(avail.len())];
                    self.talismans.push((chosen, 1));
                    meta.mark_talisman(chosen);
                    format!("Skip M{next_round} -> Talisman {} !", chosen.title())
                } else {
                    self.bag.upgrade_normal_pairs(TileMaterial::Glass, 1, rng);
                    format!("Skip M{next_round} -> +2 Tuiles VERRE !")
                }
            }
            1 => {
                self.bag.upgrade_normal_pairs(TileMaterial::Bomb, 1, rng);
                format!("Skip M{next_round} -> +2 Tuiles BOMBE !")
            }
            2 => {
                self.bag.upgrade_normal_pairs(TileMaterial::Prism, 1, rng);
                format!("Skip M{next_round} -> +2 Tuiles PRISME !")
            }
            _ => {
                self.bag.upgrade_normal_pairs(TileMaterial::Glass, 1, rng);
                format!("Skip M{next_round} -> +2 Tuiles VERRE !")
            }
        };

        // Advance once to the skipped wave, then advance a second time past it directly into the following combat!
        self.advance_round(rng, meta);
        self.advance_round(rng, meta);
        Some(reward_msg)
    }

    fn rollback_wave_cost(&self) -> i32 {
        if self.has_talisman(TalismanKind::SablierZen)
            || self.has_talisman(TalismanKind::HorlogeCeleste)
        {
            0
        } else {
            4
        }
    }

    fn can_rollback_wave(&self) -> bool {
        !self.rollback_used_in_act
            && (self.round_in_act == 1 || self.round_in_act == 2)
            && self.coins >= self.rollback_wave_cost()
    }

    /// Replays the current wave (1x per Act) to farm extra coins & shop upgrades before advancing.
    fn execute_rollback_wave(&mut self, rng: &mut Rng, meta: &mut MetaProgress) -> bool {
        if !self.can_rollback_wave() {
            return false;
        }
        let cost = self.rollback_wave_cost();
        self.coins -= cost;
        self.rollback_used_in_act = true;
        self.pending_replace_shop_idx = None;
        self.boss = None;
        self.boss_taunt.clear();
        self.boss_flash = 0.0;
        self.boss_hurt_flash = 0.0;
        self.boss_intro_timer = 0.0;
        self.boss_phase2_triggered = false;
        self.pending_boss_phase2 = false;
        self.cascade_streak = 0;
        self.eclipse_next_move = false;
        self.align_zen_moves = 0;
        self.boss_neutralized = false;
        self.spell_cast_this_round = false;
        self.suits_played_mask = 0;
        self.round_pairs_played = 0;
        self.voeu_double_talismans = false;
        self.forge_pair_counter = 0;
        self.spell_pops = [0.0; 3];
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
        self.talisman_pops = [0.0; 5];
        self.seal_pops = [0.0; 3];
        self.trigger_queue.clear();
        self.trigger_timer = 0.0;
        self.trigger_step_idx = 0;
        self.active_trigger_badges.clear();
        self.pending_tally_score = None;
        self.pending_was_triplet = false;
        self.pending_climax_tier = None;
        self.active_calc_label.clear();
        self.active_calc_badge.clear();
        self.calc_banner_timer = 0.0;
        self.level_won = false;
        self.run_complete_modal = false;
        self.run_lost = false;
        self.loss_reason.clear();
        self.active_sequence = Self::roll_sequence(rng, self.act);
        self.stash.clear();
        self.last_move_from_stash = false;
        self.reroll_cost = self.base_reroll_cost();
        self.refresh_shop_items(rng, meta);
        self.record_shop_discoveries(meta);
        true
    }

    fn has_voucher(&self, v: RunVoucher) -> bool {
        self.vouchers.contains(&v)
    }

    fn max_talisman_slots(&self) -> usize {
        if self.has_voucher(RunVoucher::CeintureMaitre) {
            5
        } else {
            4
        }
    }

    fn max_seal_slots(&self) -> usize {
        if self.has_voucher(RunVoucher::AutelElargi) {
            3
        } else {
            2
        }
    }

    fn max_stash_slots(&self) -> usize {
        if self.starter != AscensionStarter::Reserve {
            return 0;
        }
        let extra = self
            .talismans
            .iter()
            .filter(|&&(k, _)| k == TalismanKind::CoffreElargi)
            .map(|&(_, lv)| if lv >= 2 { 2 } else { 1 })
            .sum::<usize>();
        (4 + extra).min(6)
    }

    /// Deposits a tile into the Reserve Stash (applying `TransmutationReserve` if owned).
    /// If it matches an existing tile in the Stash, removes the partner and returns `Some((a, b))`.
    fn deposit_into_stash(
        &mut self,
        mut spec: board::TileSpec,
        rng: &mut Rng,
    ) -> Option<(board::TileSpec, board::TileSpec)> {
        if spec.material == TileMaterial::Normal {
            if let Some(lv) = self
                .talismans
                .iter()
                .find(|&&(k, _)| k == TalismanKind::TransmutationReserve)
                .map(|&(_, lv)| lv)
            {
                let pct = match lv {
                    1 => 35,
                    2 => 55,
                    _ => 80,
                };
                if rng.gen_range(100) < pct {
                    spec.material = if rng.gen_range(2) == 0 {
                        TileMaterial::Gold
                    } else {
                        TileMaterial::Glass
                    };
                }
            }
        }
        let mirror_on = self.mirror_active();
        let vortex_on = self.vortex_active();
        let jokers_disabled = self.jokers_disabled();
        if let Some(pos) = self
            .stash
            .iter()
            .position(|other| spec.matches_ext(other, mirror_on, vortex_on, jokers_disabled))
        {
            let partner = self.stash.remove(pos);
            return Some((partner, spec));
        }
        if self.stash.len() < self.max_stash_slots() {
            self.stash.push(spec);
        }
        None
    }

    fn sell_bonus(&self) -> i32 {
        if self.has_voucher(RunVoucher::BourseMarchand) {
            1
        } else {
            0
        }
    }

    fn base_reroll_cost(&self) -> i32 {
        if self.has_voucher(RunVoucher::BourseMarchand) {
            1
        } else {
            2
        }
    }

    fn max_talisman_sell_value(&self) -> i32 {
        let bonus = self.sell_bonus();
        self.talismans
            .iter()
            .map(|&(t, lv)| t.sell_value(lv) + bonus)
            .max()
            .unwrap_or(0)
    }

    fn max_seal_sell_value(&self) -> i32 {
        let bonus = self.sell_bonus();
        self.seals
            .iter()
            .map(|&s| s.sell_value() + bonus)
            .max()
            .unwrap_or(0)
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
            pool.push(BossKind::DevoreurFamille);
        }
        if act >= 3 {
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
            (1, 1) => 320,
            (1, 2) => 580,
            (1, 3) => 950,
            (2, 1) => 1_550,
            (2, 2) => 2_400,
            (2, 3) => 3_800,
            (3, 1) => 5_600,
            (3, 2) => 8_600,
            (3, 3) => 13_500,
            (4, 1) => 19_500,
            (4, 2) => 30_000,
            (4, 3) => 46_000,
            (a, r) => {
                let base = 46_000.0 * 3.0_f64.powi((a as i32) - 4);
                let mult = match r {
                    1 => 1.0,
                    2 => 1.55,
                    _ => 2.35,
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

    fn has_seal(&self, kind: RuleSealKind) -> bool {
        self.seals.contains(&kind)
    }

    /// Returns how many leftmost Talisman slots are silenced by `SceauDuSilence` (reordering counterplay!).
    fn silenced_talisman_count(&self) -> usize {
        if !self.boss_neutralized && matches!(self.boss, Some(BossKind::SceauDuSilence)) {
            self.talismans.len().div_ceil(2)
        } else {
            0
        }
    }

    fn is_talisman_slot_silenced(&self, slot_idx: usize) -> bool {
        slot_idx < self.silenced_talisman_count()
    }

    fn is_talisman_active_anywhere(&self, kind: TalismanKind) -> bool {
        self.talismans
            .iter()
            .enumerate()
            .any(|(idx, &(k, _))| k == kind && !self.is_talisman_slot_silenced(idx))
    }

    fn jokers_disabled(&self) -> bool {
        !self.boss_neutralized && matches!(self.boss, Some(BossKind::OeilDeVerite))
    }

    fn active_boss(&self) -> Option<BossKind> {
        if self.boss_neutralized {
            None
        } else {
            self.boss
        }
    }

    fn max_spell_slots(&self) -> usize {
        if self.has_seal(RuleSealKind::SceauArcane) {
            3
        } else {
            2
        }
    }

    fn mirror_active(&self) -> bool {
        self.has_seal(RuleSealKind::Miroir) || self.align_zen_moves > 0
    }

    fn vortex_active(&self) -> bool {
        self.has_seal(RuleSealKind::SceauVortex)
    }

    fn spell_price_for(&self, sp: SpellKind) -> i32 {
        let discount = if self.has_seal(RuleSealKind::SceauArcane) {
            2
        } else {
            0
        };
        (sp.price() - discount).max(1)
    }

    fn uses_speed_timer(&self) -> bool {
        self.starter == AscensionStarter::SablierVent
            || self.is_talisman_active_anywhere(TalismanKind::SablierZen)
            || self.is_talisman_active_anywhere(TalismanKind::EclairJade)
            || self.is_talisman_active_anywhere(TalismanKind::HorlogeCeleste)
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
        self.talismans
            .iter()
            .enumerate()
            .find(|&(idx, &(k, _))| k == TalismanKind::SceauCombo && !self.is_talisman_slot_silenced(idx))
            .map_or(1, |(_, &(_, lv))| match lv {
                1 => 2,
                2 => 3,
                3 => 4,
                _ => 1,
            })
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
                ShopOffer::Spell(sp) => meta.mark_spell(sp),
                _ => {}
            }
        }
        for &s in &self.seals {
            meta.mark_seal(s);
        }
        for &sp in &self.spells {
            meta.mark_spell(sp);
        }
    }

    /// Immediately finishes any pending sequential trigger animation so fast clicks never drop feedback.
    fn flush_trigger_queue(&mut self, meta: &MetaProgress) {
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
                self.tally_duration = (0.30 + (total as f32 / 1200.0)).clamp(0.30, 0.90);
                self.tick_cooldown = 0.0;
                self.tick_step = 0;
                self.pending_climax_tier = ScoreEffectTier::for_score(total, meta);
                self.pending_big_score_fanfare = self.pending_climax_tier.is_some();
            }
        }
    }

    /// Evaluates one Talisman effect (also reused by `CopisteImperial` without recursion).
    #[allow(clippy::too_many_arguments)]
    fn eval_single_talisman(
        &mut self,
        tal: TalismanKind,
        lv: u8,
        mv: &RemovedMove,
        non_joker_suit: Suit,
        gold_count: i32,
        is_triplet_move: bool,
        elapsed_since_last: f32,
        bag_joker_count: usize,
        has_joker: bool,
        switched_suit: bool,
        active_jade_remaining: i32,
        base: &mut i64,
        mult: &mut i64,
        coins_gained: &mut i32,
        speed_bonus: &mut bool,
    ) -> Option<(String, Color, bool)> {
        let col_base = Color::from_rgba(104, 212, 255, 255);
        let col_mult = Color::from_rgba(255, 134, 98, 255);
        let col_xmult = Color::from_rgba(255, 96, 232, 255);
        let col_coin = Color::from_rgba(255, 218, 72, 255);
        let lv_u = lv.clamp(1, 3) as usize;

        match tal {
            TalismanKind::JadePur => {
                if matches!(non_joker_suit, Suit::Bamboo | Suit::Circle) {
                    let add = [0, 25, 45, 75][lv_u];
                    *base += add;
                    return Some((format!("+{add} B"), col_base, false));
                }
            }
            TalismanKind::FlammeRouge => {
                if non_joker_suit == Suit::Character {
                    let add_b = [0, 30, 50, 80][lv_u];
                    *base += add_b;
                    *mult += lv_u as i64;
                    return Some((format!("+{add_b}B +{lv_u}M"), col_mult, false));
                }
            }
            TalismanKind::BoussoleOr => {
                if matches!(non_joker_suit, Suit::Wind | Suit::Dragon) {
                    let add_m = [0, 2, 4, 7][lv_u];
                    *mult += add_m;
                    return Some((format!("+{add_m} M"), col_mult, false));
                }
            }
            TalismanKind::CouronneSolaire => {
                if non_joker_suit == Suit::Season {
                    let add_b = [0, 60, 100, 150][lv_u];
                    let add_m = [0, 2, 4, 6][lv_u];
                    *base += add_b;
                    *mult += add_m;
                    return Some((format!("+{add_b}B +{add_m}M"), col_mult, false));
                }
            }
            TalismanKind::OeilSage => {
                let add_b = [0, 20, 40, 70][lv_u];
                *base += add_b;
                return Some((format!("+{add_b} B"), col_base, false));
            }
            TalismanKind::BourseJade => {
                if matches!(non_joker_suit, Suit::Dragon | Suit::Season) || self.combo_mult >= 4 {
                    let c_add = lv_u as i32;
                    self.coins += c_add;
                    *coins_gained += c_add;
                    return Some((format!("+{c_add} P"), col_coin, false));
                }
            }
            TalismanKind::LotusPair => {
                if mv
                    .specs
                    .iter()
                    .any(|s| matches!(s.kind.number_value(), Some(2 | 4 | 6 | 8)))
                {
                    let add_b = [0, 30, 55, 90][lv_u];
                    *base += add_b;
                    *mult += lv_u as i64;
                    return Some((format!("+{add_b}B +{lv_u}M"), col_mult, false));
                }
            }
            TalismanKind::BambouMillenaire => {
                if non_joker_suit == Suit::Bamboo {
                    let add_b = [0, 40, 70, 110][lv_u];
                    let add_m = [0, 2, 3, 5][lv_u];
                    *base += add_b;
                    *mult += add_m;
                    return Some((format!("+{add_b}B +{add_m}M"), col_mult, false));
                }
            }
            TalismanKind::MiroirOr => {
                if gold_count > 0 {
                    let factor = [1.0f64, 1.5, 2.0, 2.5][lv_u];
                    *base = ((*base as f64) * factor).round() as i64;
                    self.coins += lv_u as i32;
                    *coins_gained += lv_u as i32;
                    return Some((format!("x{factor:.1}B +{lv_u}P"), col_coin, true));
                }
            }
            TalismanKind::ClocheTriples => {
                if is_triplet_move {
                    let add_b = [0, 60, 110, 180][lv_u];
                    let add_m = [0, 3, 5, 8][lv_u];
                    *base += add_b;
                    *mult += add_m;
                    return Some((format!("+{add_b}B +{add_m}M"), col_mult, false));
                }
            }
            TalismanKind::EclairJade => {
                if elapsed_since_last < 3.0 {
                    let add_b = [0, 35, 65, 105][lv_u];
                    let add_m = [0, 2, 4, 6][lv_u];
                    *base += add_b;
                    *mult += add_m;
                    *speed_bonus = true;
                    return Some((format!("+{add_b}B +{add_m}M"), col_mult, false));
                }
            }
            TalismanKind::MasqueBouffon => {
                if bag_joker_count > 0 {
                    let add_m = [0i64, 3, 5, 8][lv_u] * bag_joker_count as i64;
                    *mult += add_m;
                    return Some((format!("+{add_m} M"), col_mult, false));
                }
            }
            TalismanKind::LingotImperial => {
                if self.coins > 0 {
                    let add_b = [0i64, 2, 4, 6][lv_u] * self.coins as i64;
                    *base += add_b;
                    return Some((format!("+{add_b} B"), col_base, false));
                }
            }
            TalismanKind::SablierZen => {
                if elapsed_since_last < 3.5 {
                    let factor = [1.0f64, 1.5, 2.0, 2.5][lv_u];
                    *mult = ((*mult as f64) * factor).round() as i64;
                    *speed_bonus = true;
                    return Some((format!("x{factor:.1} M!"), col_xmult, true));
                }
            }
            TalismanKind::PhenixCombo => {
                if self.combo_mult >= 5 {
                    let factor = [1.0f64, 2.0, 2.5, 3.5][lv_u];
                    *mult = ((*mult as f64) * factor).round() as i64;
                    return Some((format!("x{factor:.1} M!"), col_xmult, true));
                }
            }
            TalismanKind::DragonEmpereur => {
                if matches!(non_joker_suit, Suit::Dragon | Suit::Season) {
                    let f = (lv_u + 1) as i64;
                    *mult *= f;
                    return Some((format!("x{f} M!"), col_xmult, true));
                }
            }
            TalismanKind::TroneDragon => {
                if matches!(non_joker_suit, Suit::Dragon | Suit::Season) || is_triplet_move {
                    let factor = [1.0f64, 2.5, 3.5, 5.0][lv_u];
                    *mult = ((*mult as f64) * factor).round() as i64;
                    return Some((format!("x{factor:.1} M!"), col_xmult, true));
                }
            }
            TalismanKind::CouronneChaos => {
                if has_joker {
                    let factor = [1.0f64, 2.0, 2.5, 3.0][lv_u];
                    *mult = ((*mult as f64) * factor).round() as i64;
                    return Some((format!("x{factor:.1} M!"), col_xmult, true));
                }
            }
            TalismanKind::EtoileCeleste => {
                if self.talismans.len() >= 3 {
                    let f = (lv_u + 1) as i64;
                    *mult *= f;
                    return Some((format!("x{f} M!"), col_xmult, true));
                }
            }
            TalismanKind::PicDuNuage => {
                let max_z = mv.positions.iter().map(|p| p.z).max().unwrap_or(0);
                if max_z >= 1 {
                    let add_b = max_z as i64 * [0, 30, 55, 90][lv_u];
                    *base += add_b;
                    return Some((format!("+{add_b} B"), col_base, false));
                }
            }
            TalismanKind::SagesseImpaire => {
                if mv
                    .specs
                    .iter()
                    .any(|s| matches!(s.kind.number_value(), Some(1 | 3 | 5 | 7 | 9)))
                {
                    let add_b = [0, 30, 55, 90][lv_u];
                    *base += add_b;
                    *mult += lv_u as i64;
                    return Some((format!("+{add_b}B +{lv_u}M"), col_mult, false));
                }
            }
            TalismanKind::PrismeYinYang => {
                if switched_suit {
                    let add_m = [0i64, 4, 7, 11][lv_u];
                    let factor = [1.0f64, 1.5, 2.0, 2.5][lv_u];
                    *mult += add_m;
                    *mult = ((*mult as f64) * factor).round() as i64;
                    return Some((format!("+{add_m} x{factor:.1}!"), col_xmult, true));
                }
            }
            TalismanKind::EncreEternelle => {
                if self.combo_mult >= 3 {
                    self.encre_bonus_base += [0, 8, 14, 22][lv_u];
                }
                if self.encre_bonus_base > 0 {
                    *base += self.encre_bonus_base;
                    return Some((format!("+{} B", self.encre_bonus_base), col_base, false));
                }
            }
            TalismanKind::FourneauOr => {
                if gold_count > 0 {
                    self.fourneau_bonus_mult += gold_count as i64 * lv_u as i64;
                }
                if self.fourneau_bonus_mult > 0 {
                    *mult += self.fourneau_bonus_mult;
                    return Some((format!("+{} M", self.fourneau_bonus_mult), col_mult, false));
                }
            }
            TalismanKind::GrimoireArcane => {
                if self.run_spells_cast > 0 {
                    let add_m = [0i64, 3, 5, 8][lv_u] * self.run_spells_cast as i64;
                    *mult += add_m;
                    return Some((format!("+{add_m} M"), col_mult, false));
                }
            }
            TalismanKind::CatalyseurRunique => {
                if self.spell_cast_this_round {
                    let factor = [1.0f64, 2.0, 2.5, 3.5][lv_u];
                    *mult = ((*mult as f64) * factor).round() as i64;
                    return Some((format!("x{factor:.1} M!"), col_xmult, true));
                }
            }
            TalismanKind::VideZen => {
                let empty_slots = 4usize.saturating_sub(self.talismans.len());
                if empty_slots > 0 {
                    let factor = [1.0f64, 1.35, 1.60, 1.90][lv_u].powi(empty_slots as i32);
                    *mult = ((*mult as f64) * factor).round() as i64;
                    return Some((format!("x{factor:.2} M!"), col_xmult, true));
                }
            }
            TalismanKind::CoeurDeJade => {
                if active_jade_remaining > 0 {
                    let factor = [1.0f64, 1.15, 1.25, 1.35][lv_u]
                        .powi(active_jade_remaining.min(6));
                    *mult = ((*mult as f64) * factor).round() as i64;
                    return Some((format!("x{factor:.2} M!"), col_xmult, true));
                }
            }
            TalismanKind::HarmonieElements => {
                let n = self.suits_played_mask.count_ones() as i64;
                if n > 0 {
                    let add_m = n * [0, 3, 5, 8][lv_u];
                    *mult += add_m;
                    return Some((format!("+{add_m} M"), col_mult, false));
                }
            }
            TalismanKind::EclatDeCristal => {
                if mv.positions.iter().any(|p| p.z >= 2) {
                    let add_b = [0, 40, 75, 120][lv_u];
                    *base += add_b;
                    *mult += lv_u as i64;
                    return Some((format!("+{add_b}B +{lv_u}M"), col_mult, false));
                }
            }
            TalismanKind::HorlogeCeleste => {
                if elapsed_since_last < 3.0 {
                    self.horloge_bonus_mult += lv_u as i64;
                    *speed_bonus = true;
                }
                if self.horloge_bonus_mult > 0 {
                    *mult += self.horloge_bonus_mult;
                    return Some((format!("+{} M", self.horloge_bonus_mult), col_mult, false));
                }
            }
            TalismanKind::MiroirImperial => {
                if self.active_boss().is_some() || self.mirror_active() || self.vortex_active() {
                    let factor = [1.0f64, 1.8, 2.4, 3.2][lv_u];
                    *mult = ((*mult as f64) * factor).round() as i64;
                    return Some((format!("x{factor:.1} M!"), col_xmult, true));
                }
            }
            TalismanKind::EclatBrise => {
                if self.run_glass_shattered > 0 {
                    let step = [0.0f64, 0.4, 0.6, 0.8][lv_u];
                    let factor = 1.0 + step * self.run_glass_shattered as f64;
                    *mult = ((*mult as f64) * factor).round() as i64;
                    return Some((format!("x{factor:.1} M"), col_xmult, true));
                }
            }
            TalismanKind::CiseauxMoine => {
                let purged = 9usize.saturating_sub(self.bag.distinct_digits_remaining());
                if purged > 0 {
                    let per = [0i64, 2, 3, 5][lv_u];
                    let add = per * purged as i64;
                    *mult += add;
                    return Some((format!("+{add} M"), col_mult, false));
                }
            }
            TalismanKind::ChaudronAlchimique => {
                let ext = self.bag.material_counts_ext();
                let specials: usize = ext.iter().sum();
                if specials > 0 {
                    let per = [0i64, 8, 14, 22][lv_u];
                    let add = per * specials as i64;
                    *base += add;
                    return Some((format!("+{add} B"), col_base, false));
                }
            }
            TalismanKind::ElanSequence => {
                if self.run_sequences_completed > 0 {
                    let step = [0.0f64, 0.3, 0.5, 0.8][lv_u];
                    let factor = 1.0 + step * self.run_sequences_completed as f64;
                    *mult = ((*mult as f64) * factor).round() as i64;
                    return Some((format!("x{factor:.1} M"), col_xmult, true));
                }
            }
            TalismanKind::CoffreElargi => {
                let add = [0i64, 15, 25, 40][lv_u];
                *base += add;
                return Some((format!("+{add} B"), col_base, false));
            }
            TalismanKind::PatienceOr => {
                if !self.stash.is_empty() {
                    let per = [0i64, 2, 4, 6][lv_u];
                    let add = per * self.stash.len() as i64;
                    *mult += add;
                    return Some((format!("+{add} M"), col_mult, false));
                }
            }
            TalismanKind::EchoTampon => {
                if self.last_move_from_stash {
                    let factor = [1.0f64, 1.5, 2.0, 2.5][lv_u];
                    *mult = ((*mult as f64) * factor).round() as i64;
                    return Some((format!("x{factor:.1} R!"), col_xmult, true));
                }
            }
            TalismanKind::TransmutationReserve => {}
            TalismanKind::SceauCombo | TalismanKind::CopisteImperial => {}
        }
        None
    }

    /// Scores a removed pair/triplet/fusion strictly LEFT-TO-RIGHT (Balatro ordering meta!)
    /// and queues animated sequential activation steps for each triggered power tile.
    /// Returns `(base, mult, total, coins_gained, penalty, speed_bonus, forge_trigger, seq_completed)`.
    fn score_move(
        &mut self,
        mv: &RemovedMove,
        active_jade_remaining: i32,
        extra_mult: i64,
        bag_joker_count: usize,
        meta: &MetaProgress,
    ) -> (i64, i64, i64, i32, i64, bool, bool, bool) {
        self.score_move_ext(mv, active_jade_remaining, extra_mult, 0, 0, bag_joker_count, meta)
    }

    #[allow(clippy::too_many_arguments)]
    fn score_move_ext(
        &mut self,
        mv: &RemovedMove,
        active_jade_remaining: i32,
        extra_mult: i64,
        bomb_aoe_base: i64,
        prism_aoe_mult: i64,
        bag_joker_count: usize,
        meta: &MetaProgress,
    ) -> (i64, i64, i64, i32, i64, bool, bool, bool) {
        self.flush_trigger_queue(meta);
        let was_won = self.level_won;
        let prev_ratio = (self.score as f64 / self.target.max(1) as f64).clamp(0.0, 1.0);
        let jokers_disabled = self.jokers_disabled();
        let silenced_count = self.silenced_talisman_count();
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
        self.suits_played_mask |= 1u8 << s_idx;
        let eff_suit = self.effective_combo_suit(non_joker_suit);
        let mut penalty: i64 = 0;
        let mut switched_suit = false;

        if has_joker {
            self.combo_mult += 1;
            if let Some(chaos_lv) = self
                .talismans
                .iter()
                .enumerate()
                .find(|&(idx, &(k, _))| k == TalismanKind::CouronneChaos && idx >= silenced_count)
                .map(|(_, &(_, lv))| lv)
            {
                self.combo_mult += chaos_lv as i32;
            }
        } else if self.last_suit == Some(eff_suit) {
            self.combo_mult += 1;
            if self.has_seal(RuleSealKind::Harmonie)
                && matches!(non_joker_suit, Suit::Wind | Suit::Dragon)
            {
                self.pop_seal(RuleSealKind::Harmonie);
            }
        } else {
            if self.last_suit.is_some() {
                switched_suit = true;
                if matches!(self.active_boss(), Some(BossKind::CoupureCombo)) {
                    penalty = 40;
                    self.score = (self.score - penalty).max(0);
                    self.displayed_score = self.displayed_score.min(self.score as f64);
                    if let Some(boss) = self.boss {
                        self.boss_taunt = boss.taunt_trigger().to_string();
                        self.boss_flash = 1.0;
                    }
                }
            }
            self.last_suit = Some(eff_suit);
            if switched_suit && self.has_seal(RuleSealKind::SceauEternite) {
                self.combo_mult = (self.combo_mult / 2).max(self.starting_combo());
                self.pop_seal(RuleSealKind::SceauEternite);
            } else {
                self.combo_mult = self.starting_combo();
            }
            if self.is_talisman_active_anywhere(TalismanKind::SceauCombo) {
                self.pop_talisman(TalismanKind::SceauCombo);
            }
        }

        self.cascade_streak += 1;
        self.round_pairs_played += 1;
        self.forge_pair_counter += 1;

        let col_base = Color::from_rgba(104, 212, 255, 255);
        let col_mult = Color::from_rgba(255, 134, 98, 255);
        let col_xmult = Color::from_rgba(255, 96, 232, 255);
        let col_coin = Color::from_rgba(255, 218, 72, 255);
        let mut steps: VecDeque<ScoreTriggerStep> = VecDeque::new();

        let mut base: i64 = match self.active_boss() {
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

        let initial_base = base;
        let initial_mult: i64 = 1;
        steps.push_back(ScoreTriggerStep {
            source: TriggerSource::Equation,
            label: format!("Tuiles {}", non_joker_suit.label()),
            badge: format!("+{base} Base"),
            color: col_base,
            running_base: base,
            running_mult: initial_mult,
            is_mult_x: false,
        });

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
            steps.push_back(ScoreTriggerStep {
                source: TriggerSource::Equation,
                label: "Tuile OR".to_string(),
                badge: format!("x2 B +{coins_gained}P"),
                color: col_coin,
                running_base: base,
                running_mult: initial_mult,
                is_mult_x: true,
            });
        }

        let mut mult: i64 = (self.combo_mult + self.suit_mult_bonus[s_idx]) as i64 + extra_mult;
        steps.push_back(ScoreTriggerStep {
            source: TriggerSource::Equation,
            label: format!("Combo x{}", self.combo_mult),
            badge: format!("{mult} Mult"),
            color: col_mult,
            running_base: base,
            running_mult: mult,
            is_mult_x: false,
        });

        let mut seen_digits = [false; 9];
        for sp in &mv.specs {
            if let Some(d) = sp.kind.number_value() {
                if (1..=9).contains(&d) {
                    let di = (d - 1) as usize;
                    if !seen_digits[di] {
                        seen_digits[di] = true;
                        let db = self.digit_base_bonus[di];
                        let dm = self.digit_mult_bonus[di];
                        if db > 0 || dm > 0 {
                            base += db as i64;
                            mult += dm as i64;
                            let mut parts = Vec::new();
                            if db > 0 {
                                parts.push(format!("+{db}B"));
                            }
                            if dm > 0 {
                                parts.push(format!("+{dm}M"));
                            }
                            steps.push_back(ScoreTriggerStep {
                                source: TriggerSource::Equation,
                                label: format!("Chiffre {d}"),
                                badge: parts.join(" "),
                                color: col_coin,
                                running_base: base,
                                running_mult: mult,
                                is_mult_x: false,
                            });
                        }
                    }
                }
            }
        }

        if active_jade_remaining > 0 {
            mult += active_jade_remaining as i64;
            steps.push_back(ScoreTriggerStep {
                source: TriggerSource::Equation,
                label: "Jade actif".to_string(),
                badge: format!("+{active_jade_remaining} Mult"),
                color: Color::from_rgba(88, 232, 152, 255),
                running_base: base,
                running_mult: mult,
                is_mult_x: false,
            });
        }

        // Special Tile: Glass (x2 Mult per Glass tile played!)
        let glass_count = mv
            .specs
            .iter()
            .filter(|s| s.material == TileMaterial::Glass)
            .count();
        for _ in 0..glass_count {
            mult *= 2;
            steps.push_back(ScoreTriggerStep {
                source: TriggerSource::Equation,
                label: "Tuile VERRE".to_string(),
                badge: "x2 Mult !".to_string(),
                color: Color::from_rgba(118, 224, 255, 255),
                running_base: base,
                running_mult: mult,
                is_mult_x: true,
            });
        }

        // Special Tile: Bomb AOE (+25 Base per neighbor in blast radius)
        if bomb_aoe_base > 0 {
            base += bomb_aoe_base;
            steps.push_back(ScoreTriggerStep {
                source: TriggerSource::Equation,
                label: "Explosion BOMBE".to_string(),
                badge: format!("+{bomb_aoe_base} Base"),
                color: Color::from_rgba(255, 118, 48, 255),
                running_base: base,
                running_mult: mult,
                is_mult_x: false,
            });
        }

        // Special Tile: Prism AOE (+Mult per resonant neighbor)
        if prism_aoe_mult > 0 {
            mult += prism_aoe_mult;
            steps.push_back(ScoreTriggerStep {
                source: TriggerSource::Equation,
                label: "Resonance PRISME".to_string(),
                badge: format!("+{prism_aoe_mult} Mult"),
                color: Color::from_rgba(196, 122, 255, 255),
                running_base: base,
                running_mult: mult,
                is_mult_x: false,
            });
        }

        let is_triplet_move = mv.is_triplet || mv.specs.len() >= 3;
        let elapsed_since_last = self.speed_max - self.speed_timer;
        let mut speed_bonus = false;
        let mut forge_trigger = false;

        if self.starter == AscensionStarter::SablierVent && self.speed_timer > 0.0 {
            mult += 2;
            speed_bonus = true;
            steps.push_back(ScoreTriggerStep {
                source: TriggerSource::Equation,
                label: "Vitesse".to_string(),
                badge: "+2 Mult".to_string(),
                color: Color::from_rgba(68, 232, 224, 255),
                running_base: base,
                running_mult: mult,
                is_mult_x: false,
            });
        }
        self.speed_timer = self.speed_max;

        // Active Spell Buff: Alignement Zen (+3 Mult)
        if self.align_zen_moves > 0 {
            self.align_zen_moves -= 1;
            mult += 3;
            steps.push_back(ScoreTriggerStep {
                source: TriggerSource::Triplet,
                label: "Alignement Zen".to_string(),
                badge: "+3 Mult".to_string(),
                color: Color::from_rgba(88, 224, 186, 255),
                running_base: base,
                running_mult: mult,
                is_mult_x: false,
            });
        }

        // STRICT LEFT -> RIGHT Talisman evaluation (left half silenced by SceauDuSilence!)
        let tal_passes = if self.voeu_double_talismans {
            self.voeu_double_talismans = false;
            2
        } else {
            1
        };
        let mut any_tal_silenced = false;
        for pass in 0..tal_passes {
            for slot_idx in 0..self.talismans.len() {
                if slot_idx < silenced_count {
                    any_tal_silenced = true;
                    continue;
                }
                let (tal, lv) = self.talismans[slot_idx];
                let triggered = if tal == TalismanKind::CopisteImperial {
                    if let Some(&(right_tal, right_lv)) = self.talismans.get(slot_idx + 1) {
                        if right_tal != TalismanKind::CopisteImperial {
                            self.eval_single_talisman(
                                right_tal,
                                lv.max(right_lv),
                                mv,
                                non_joker_suit,
                                gold_count,
                                is_triplet_move,
                                elapsed_since_last,
                                bag_joker_count,
                                has_joker,
                                switched_suit,
                                active_jade_remaining,
                                &mut base,
                                &mut mult,
                                &mut coins_gained,
                                &mut speed_bonus,
                            )
                            .map(|(b, c, xm)| (format!("CP:{b}"), c, xm))
                        } else {
                            None
                        }
                    } else {
                        None
                    }
                } else {
                    self.eval_single_talisman(
                        tal,
                        lv,
                        mv,
                        non_joker_suit,
                        gold_count,
                        is_triplet_move,
                        elapsed_since_last,
                        bag_joker_count,
                        has_joker,
                        switched_suit,
                        active_jade_remaining,
                        &mut base,
                        &mut mult,
                        &mut coins_gained,
                        &mut speed_bonus,
                    )
                };
                if let Some((badge, color, is_mult_x)) = triggered {
                    let lbl = if pass == 1 {
                        format!("Voeu: {}", tal.title())
                    } else {
                        tal.title().to_string()
                    };
                    steps.push_back(ScoreTriggerStep {
                        source: TriggerSource::Talisman(slot_idx),
                        label: lbl,
                        badge,
                        color,
                        running_base: base,
                        running_mult: mult,
                        is_mult_x,
                    });
                }
            }
        }
        if any_tal_silenced {
            if let Some(boss) = self.boss {
                self.boss_taunt = boss.taunt_trigger().to_string();
                self.boss_flash = 0.7;
            }
        }

        // Sceau de Resonance: retriggers rightmost active Talisman!
        if self.has_seal(RuleSealKind::SceauResonance) && self.talismans.len() > silenced_count {
            let r_idx = self.talismans.len() - 1;
            let (r_tal, r_lv) = self.talismans[r_idx];
            if r_tal != TalismanKind::CopisteImperial {
                if let Some((badge, color, is_mult_x)) = self.eval_single_talisman(
                    r_tal,
                    r_lv,
                    mv,
                    non_joker_suit,
                    gold_count,
                    is_triplet_move,
                    elapsed_since_last,
                    bag_joker_count,
                    has_joker,
                    switched_suit,
                    active_jade_remaining,
                    &mut base,
                    &mut mult,
                    &mut coins_gained,
                    &mut speed_bonus,
                ) {
                    steps.push_back(ScoreTriggerStep {
                        source: TriggerSource::Talisman(r_idx),
                        label: format!("Resonance: {}", r_tal.title()),
                        badge: format!("ECHO {badge}"),
                        color,
                        running_base: base,
                        running_mult: mult,
                        is_mult_x,
                    });
                }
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
                RuleSealKind::SceauForge => {
                    if self.forge_pair_counter.is_multiple_of(3) {
                        forge_trigger = true;
                        mult = ((mult as f64) * 1.5).round() as i64;
                        triggered = Some(("FORGE x1.5!".to_string(), Color::from_rgba(255, 168, 56, 255), true));
                    }
                }
                RuleSealKind::SceauAurore => {
                    if self.round_pairs_played <= 3 {
                        base += 60;
                        mult *= 2;
                        triggered = Some(("+60B x2M!".to_string(), Color::from_rgba(255, 178, 72, 255), true));
                    }
                }
                _ => {}
            }
            if let Some((badge, color, is_mult_x)) = triggered {
                steps.push_back(ScoreTriggerStep {
                    source: TriggerSource::Seal(slot_idx),
                    label: seal.title().to_string(),
                    badge,
                    color,
                    running_base: base,
                    running_mult: mult,
                    is_mult_x,
                });
            }
        }

        // Active Spell Buff: Eclipse Rouge (+150 Base & x3 Mult)
        if self.eclipse_next_move {
            self.eclipse_next_move = false;
            base += 150;
            mult *= 3;
            steps.push_back(ScoreTriggerStep {
                source: TriggerSource::Triplet,
                label: "Eclipse Rouge".to_string(),
                badge: "+150B x3M!".to_string(),
                color: Color::from_rgba(255, 88, 102, 255),
                running_base: base,
                running_mult: mult,
                is_mult_x: true,
            });
        }

        if is_triplet_move {
            mult *= 3;
            steps.push_back(ScoreTriggerStep {
                source: TriggerSource::Triplet,
                label: "Trio !".to_string(),
                badge: "x3 Mult !".to_string(),
                color: col_xmult,
                running_base: base,
                running_mult: mult,
                is_mult_x: true,
            });
        }

        // Ordered 3-step combo quest ("Sequence Imperiale")
        let move_digit = mv.specs.iter().find_map(|s| s.kind.number_value());
        let move_has_special = mv.specs.iter().any(|s| s.material != TileMaterial::Normal);
        let seq_completed = self
            .active_sequence
            .advance(non_joker_suit, move_digit, move_has_special);
        if seq_completed {
            self.run_sequences_completed += 1;
            let tenths = self.active_sequence.reward_mult_tenths;
            let rc = self.active_sequence.reward_coins;
            mult = ((mult * tenths + 5) / 10).max(mult + 1);
            self.coins += rc;
            coins_gained += rc;
            steps.push_back(ScoreTriggerStep {
                source: TriggerSource::Triplet,
                label: "Sequence Imperiale !".to_string(),
                badge: format!("x{:.1}M +{rc}P", tenths as f32 * 0.1),
                color: col_coin,
                running_base: base,
                running_mult: mult,
                is_mult_x: true,
            });
        }

        let total = base * mult;
        self.score += total;
        let new_ratio = (self.score as f64 / self.target.max(1) as f64).clamp(0.0, 1.0);
        if let Some(boss) = self.active_boss() {
            if prev_ratio < 0.50 && new_ratio >= 0.50 && !self.boss_phase2_triggered {
                self.boss_phase2_triggered = true;
                self.pending_boss_phase2 = true;
                self.boss_taunt = boss.taunt_hurt().to_string();
                self.boss_hurt_flash = 1.0;
            } else if total >= 300 || (prev_ratio < 0.85 && new_ratio >= 0.85) {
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
            self.trigger_timer = 0.04;
            self.pending_tally_score = Some(total);
            self.pending_was_triplet = is_triplet_move;
            self.calc_banner_timer = 1.4;
        } else {
            self.last_formula = format!("{base} x {mult} = {total}");
            if total > 0 {
                self.tally_start_score = self.displayed_score;
                self.tally_elapsed = 0.0;
                self.tally_duration = (0.45 + (total as f32 / 750.0)).clamp(0.45, 1.4);
                self.tick_cooldown = 0.0;
                self.tick_step = 0;
                self.pending_climax_tier = ScoreEffectTier::for_score(total, meta);
                self.pending_big_score_fanfare = self.pending_climax_tier.is_some();
            }
        }

        if self.score >= self.target && !was_won {
            self.pending_win_celebration = true;
        }
        (base, mult, total, coins_gained, penalty, speed_bonus, forge_trigger, seq_completed)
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
        fast_scoring: bool,
        meta: &MetaProgress,
        sounds: &SoundBank,
        particles: &mut Vec<Particle>,
    ) -> (bool, Option<ScoreEffectTier>, bool) {
        let mut fire_win_celebration = false;
        let mut fire_tier: Option<ScoreEffectTier> = None;
        let fire_boss_p2 = self.pending_boss_phase2;
        if fire_boss_p2 {
            self.pending_boss_phase2 = false;
        }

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

        // Decay floating activation badges & Boss intro
        self.active_trigger_badges.retain_mut(|b| {
            b.3 -= dt;
            b.3 > 0.0
        });
        if self.boss_intro_timer > 0.0 {
            self.boss_intro_timer = (self.boss_intro_timer - dt).max(0.0);
        }
        if self.calc_banner_timer > 0.0 && self.trigger_queue.is_empty() && !self.is_tallying() {
            self.calc_banner_timer = (self.calc_banner_timer - dt).max(0.0);
        }

        // Sequential Balatro-style step-by-step calculation (Mode Lent vs Option Rapide)
        if !self.trigger_queue.is_empty() {
            self.trigger_timer -= dt;
            if self.trigger_timer <= 0.0 {
                if let Some(step) = self.trigger_queue.pop_front() {
                    self.trigger_timer = if fast_scoring {
                        0.085
                    } else if step.is_mult_x {
                        0.40
                    } else {
                        0.30
                    };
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
                        TriggerSource::Equation | TriggerSource::Triplet => {}
                    }
                    self.active_calc_label = step.label;
                    self.active_calc_badge = step.badge.clone();
                    self.active_calc_color = step.color;
                    self.calc_banner_timer = if fast_scoring { 0.75 } else { 1.35 };
                    if step.source != TriggerSource::Equation {
                        self.active_trigger_badges
                            .push((step.source, step.badge, step.color, if fast_scoring { 0.55 } else { 0.90 }));
                    }
                    self.last_formula = format!("{} x {}", step.running_base, step.running_mult);
                    self.formula_pop = 1.0;
                    sounds.play_step_ping(self.trigger_step_idx, step.is_mult_x);
                    self.trigger_step_idx += if step.is_mult_x { 2 } else { 1 };
                }
            }
        } else if let Some(total) = self.pending_tally_score.take() {
            self.last_formula = if self.pending_was_triplet {
                format!("TRIO {} = {total}", self.last_formula)
            } else {
                format!("{} = {total}", self.last_formula)
            };
            self.active_calc_label = if self.pending_was_triplet {
                "TOTAL TRIO".to_string()
            } else {
                "TOTAL DU COUP".to_string()
            };
            self.active_calc_badge = format!("+{total} pts");
            self.active_calc_color = ScoreEffectTier::for_score(total, meta)
                .map_or(Color::from_rgba(255, 224, 108, 255), |t| t.accent());
            self.calc_banner_timer = if fast_scoring { 0.85 } else { 1.55 };
            self.tally_start_score = self.displayed_score;
            self.tally_elapsed = 0.0;
            self.tally_duration = if fast_scoring {
                (0.22 + (total as f32 / 1800.0)).clamp(0.22, 0.50)
            } else {
                (0.55 + (total as f32 / 750.0)).clamp(0.55, 1.45)
            };
            self.tick_cooldown = 0.0;
            self.tick_step = 0;
            self.pending_climax_tier = ScoreEffectTier::for_score(total, meta);
            self.pending_big_score_fanfare = self.pending_climax_tier.is_some();
        }

        if !self.trigger_queue.is_empty() {
            // Pause numeric tally roll until all equation/power steps finish firing!
        } else if self.is_tallying() {
            self.tally_elapsed += dt;
            let dur = self.tally_duration.max(0.18);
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
                self.tick_cooldown = if fast_scoring {
                    0.045
                } else if self.last_move_total >= 400 {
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
                    fire_tier = self.pending_climax_tier.take();
                }
            }
        } else {
            self.displayed_score = self.score as f64;
            if self.pending_big_score_fanfare {
                self.pending_big_score_fanfare = false;
                fire_tier = self.pending_climax_tier.take();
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
        for p in &mut self.spell_pops {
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

        (fire_win_celebration, fire_tier, fire_boss_p2)
    }

    fn refresh_shop_items(&mut self, rng: &mut Rng, meta: &MetaProgress) {
        // Guided pedagogical first Shop for first-time Ascension players:
        // showcases every category clearly (Talisman +Base, Talisman xMult, Rule Seal, Spell, Bag Switch).
        if !meta.ascension_tutorial_done && self.act == 1 && self.round_in_act == 1 && self.talismans.is_empty() {
            self.pending_replace_shop_idx = None;
            self.shop_items = vec![
                ShopItem {
                    offer: ShopOffer::Talisman(TalismanKind::JadePur, 1),
                    price: 4,
                    sold: false,
                },
                ShopItem {
                    offer: ShopOffer::Talisman(TalismanKind::FlammeRouge, 1),
                    price: 5,
                    sold: false,
                },
                ShopItem {
                    offer: ShopOffer::RuleSeal(RuleSealKind::Miroir),
                    price: 5,
                    sold: false,
                },
                ShopItem {
                    offer: ShopOffer::Spell(SpellKind::ToucheOr),
                    price: 3,
                    sold: false,
                },
                ShopItem {
                    offer: ShopOffer::PruneBag {
                        remove: Suit::Character,
                        focus: Suit::Bamboo,
                    },
                    price: 4,
                    sold: false,
                },
            ];
            return;
        }

        let mut items = Vec::with_capacity(6);
        let suits = Suit::all();

        let available_talismans: Vec<TalismanKind> = TalismanKind::all()
            .into_iter()
            .filter(|t| {
                t.is_unlocked(meta)
                    && !self.has_talisman(*t)
                    && (!t.is_reserve_exclusive() || self.starter == AscensionStarter::Reserve)
            })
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

        // Slot 1: 50% SuitBoost, 50% DigitBoost (only digits currently in the bag)
        let act_surcharge = (self.act as i32 - 1).clamp(0, 3);
        let digit_counts = self.bag.digit_pair_counts();
        let active_digits: Vec<u8> = (1u8..=9)
            .filter(|&d| digit_counts[(d - 1) as usize] > 0)
            .collect();
        if !active_digits.is_empty() && rng.gen_range(2) == 0 {
            let d = active_digits[rng.gen_range(active_digits.len())];
            items.push(ShopItem {
                offer: ShopOffer::DigitBoost {
                    digit: d,
                    add_base: 18 + (self.act as i32) * 10,
                    add_mult: if rng.gen_range(2) == 0 { 1 } else { 0 },
                },
                price: 4 + act_surcharge,
                sold: false,
            });
        } else {
            let s1 = suits[rng.gen_range(suits.len())];
            items.push(ShopItem {
                offer: ShopOffer::SuitBoost {
                    suit: s1,
                    add_base: 15 + (self.act as i32) * 10,
                    add_mult: if rng.gen_range(2) == 0 { 1 } else { 0 },
                },
                price: 4 + act_surcharge,
                sold: false,
            });
        }

        // Slot 2: Either Upgrade an owned Talisman (Lv 2/3) OR offer a rarity-weighted new unlocked Talisman
        // Even with 4/4 Talismans, we still offer new Talismans ~55% of the time to encourage strategic trade-in replacement!
        let prefer_upgrade = !upgradable_talismans.is_empty()
            && (available_talismans.is_empty() || rng.gen_range(100) < 42);
        if prefer_upgrade {
            let (t, cur_lv) = upgradable_talismans[rng.gen_range(upgradable_talismans.len())];
            let target_lv = (cur_lv + 1).min(3);
            let price = t.rarity().base_price() + ((target_lv as i32) - 1) * 3;
            items.push(ShopItem {
                offer: ShopOffer::Talisman(t, target_lv),
                price,
                sold: false,
            });
        } else if !available_talismans.is_empty() {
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

        // Slot 3: Rule Seal OR extra Talisman (both support strategic trade-in when full)
        let can_add_joker = self.bag.joker_count() < 4;
        let joker_price = 7 + self.bag.joker_count() as i32;
        if !available_seals.is_empty() && rng.gen_range(3) != 0 {
            let seal = available_seals[rng.gen_range(available_seals.len())];
            items.push(ShopItem {
                offer: ShopOffer::RuleSeal(seal),
                price: seal.rarity().base_price() + 1,
                sold: false,
            });
        } else if !available_talismans.is_empty() {
            let chosen = available_talismans[rng.gen_range(available_talismans.len())];
            items.push(ShopItem {
                offer: ShopOffer::Talisman(chosen, 1),
                price: chosen.rarity().base_price(),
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

        // Slot 4: Guaranteed unlocked Active Spell offer!
        let available_spells: Vec<SpellKind> = SpellKind::all()
            .into_iter()
            .filter(|s| s.is_unlocked(meta))
            .collect();
        let spell_pool: &[SpellKind] = if available_spells.is_empty() {
            &[SpellKind::ToucheOr]
        } else {
            &available_spells
        };
        let sp = spell_pool[rng.gen_range(spell_pool.len())];
        items.push(ShopItem {
            offer: ShopOffer::Spell(sp),
            price: self.spell_price_for(sp),
            sold: false,
        });

        // Slot 5: Deck/Bag visual schema modification (Suit Switch, Digit Switch, Digit Purge, Gold, Jade, Joker)
        let suit_counts = self.bag.suit_pair_counts();
        let make_prune_bag = |rng: &mut Rng| -> (ShopOffer, i32) {
            let main = [Suit::Bamboo, Suit::Circle, Suit::Character];
            let avail_rm: Vec<Suit> = main
                .iter()
                .copied()
                .filter(|&s| suit_counts[Self::suit_idx(s)] > 0)
                .collect();
            let rm = if avail_rm.is_empty() {
                main[rng.gen_range(main.len())]
            } else {
                avail_rm[rng.gen_range(avail_rm.len())]
            };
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
        };
        let distinct_digits = self.bag.distinct_digits_remaining();
        let roll = rng.gen_range(100);
        let bag_offer = if roll < 20 {
            make_prune_bag(rng)
        } else if roll < 36 && !active_digits.is_empty() {
            let rm_d = active_digits[rng.gen_range(active_digits.len())];
            let mut fc_d = (1u8 + rng.gen_range(9) as u8).clamp(1, 9);
            while fc_d == rm_d {
                fc_d = (1u8 + rng.gen_range(9) as u8).clamp(1, 9);
            }
            (
                ShopOffer::SwitchDigit {
                    remove: rm_d,
                    focus: fc_d,
                },
                4,
            )
        } else if roll < 48 && distinct_digits >= 2 {
            let d = active_digits[rng.gen_range(active_digits.len())];
            (ShopOffer::PurgeDigit { digit: d }, 5)
        } else if roll < 60 {
            (ShopOffer::UpgradeBagGlass, 6)
        } else if roll < 72 {
            (ShopOffer::UpgradeBagBomb, 7)
        } else if roll < 84 {
            (ShopOffer::UpgradeBagPrism, 7)
        } else if roll < 90 {
            (ShopOffer::UpgradeBagGold, 5)
        } else if roll < 95 {
            (ShopOffer::UpgradeBagJade, 5)
        } else if can_add_joker {
            (ShopOffer::AddJokerPair, joker_price)
        } else {
            make_prune_bag(rng)
        };
        items.push(ShopItem {
            offer: bag_offer.0,
            price: bag_offer.1,
            sold: false,
        });

        // Slot 6 (optional): Permanent Run Voucher ("Bon Imperial") on Act opening / or extra card with Etalage Royal!
        let unowned_vouchers: Vec<RunVoucher> = RunVoucher::all()
            .into_iter()
            .filter(|v| !self.has_voucher(*v))
            .collect();
        if !unowned_vouchers.is_empty() && (self.round_in_act == 1 || self.has_voucher(RunVoucher::EtalageRoyal)) {
            let v = unowned_vouchers[rng.gen_range(unowned_vouchers.len())];
            items.push(ShopItem {
                offer: ShopOffer::Voucher(v),
                price: v.price(),
                sold: false,
            });
        } else if self.has_voucher(RunVoucher::EtalageRoyal) {
            let s_extra = suits[rng.gen_range(suits.len())];
            items.push(ShopItem {
                offer: ShopOffer::SuitBoost {
                    suit: s_extra,
                    add_base: 20 + (self.act as i32) * 10,
                    add_mult: 1,
                },
                price: 5 + act_surcharge,
                sold: false,
            });
        }

        self.pending_replace_shop_idx = None;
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
                if !self.has_talisman(t) && self.talismans.len() >= self.max_talisman_slots() {
                    return false;
                }
                if target_lvl >= 2 && !self.has_talisman(t) {
                    return false;
                }
            }
            ShopOffer::RuleSeal(_) if self.seals.len() >= self.max_seal_slots() => return false,
            ShopOffer::Spell(_) if self.spells.len() >= self.max_spell_slots() => return false,
            ShopOffer::Voucher(v) if self.has_voucher(v) => return false,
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
            ShopOffer::DigitBoost {
                digit,
                add_base,
                add_mult,
            } => {
                if (1..=9).contains(&digit) {
                    let idx = (digit - 1) as usize;
                    self.digit_base_bonus[idx] += add_base;
                    self.digit_mult_bonus[idx] += add_mult;
                }
            }
            ShopOffer::Talisman(t, target_lvl) => {
                if let Some(pos) = self.talismans.iter().position(|&(k, _)| k == t) {
                    self.talismans[pos].1 = target_lvl.clamp(1, 3);
                } else if self.talismans.len() < self.max_talisman_slots() {
                    self.talismans.push((t, 1));
                }
            }
            ShopOffer::RuleSeal(s) => {
                if self.seals.len() < self.max_seal_slots() && !self.has_seal(s) {
                    self.seals.push(s);
                }
            }
            ShopOffer::Spell(sp) => {
                if self.spells.len() < self.max_spell_slots() {
                    self.spells.push(sp);
                }
            }
            ShopOffer::Voucher(v) => {
                if !self.has_voucher(v) {
                    self.vouchers.push(v);
                    if v == RunVoucher::BourseMarchand {
                        self.reroll_cost = (self.reroll_cost - 1).max(1);
                    }
                }
            }
            ShopOffer::UpgradeBagGold => {
                self.bag.upgrade_normal_pairs(TileMaterial::Gold, 2, rng);
            }
            ShopOffer::UpgradeBagJade => {
                self.bag.upgrade_normal_pairs(TileMaterial::Jade, 1, rng);
            }
            ShopOffer::UpgradeBagGlass => {
                self.bag.upgrade_normal_pairs(TileMaterial::Glass, 1, rng);
            }
            ShopOffer::UpgradeBagBomb => {
                self.bag.upgrade_normal_pairs(TileMaterial::Bomb, 1, rng);
            }
            ShopOffer::UpgradeBagPrism => {
                self.bag.upgrade_normal_pairs(TileMaterial::Prism, 1, rng);
            }
            ShopOffer::AddJokerPair => {
                self.bag.add_joker_pair(rng);
            }
            ShopOffer::PruneBag { remove, focus } => {
                self.bag.prune_and_focus(remove, focus, 2, rng);
            }
            ShopOffer::SwitchDigit { remove, focus } => {
                self.bag.replace_digit(remove, Some(focus), 3, rng);
            }
            ShopOffer::PurgeDigit { digit } => {
                self.bag.replace_digit(digit, None, usize::MAX, rng);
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
            if self.defeated_boss_ids.len() >= 7 {
                self.defeated_boss_ids.clear();
            }
            // Catalyseur Runique grants a free random unlocked Spell after defeating a Boss!
            if self.is_talisman_active_anywhere(TalismanKind::CatalyseurRunique)
                && self.spells.len() < self.max_spell_slots()
            {
                let unlocked_sp: Vec<SpellKind> = SpellKind::all()
                    .into_iter()
                    .filter(|s| s.is_unlocked(meta))
                    .collect();
                if !unlocked_sp.is_empty() {
                    let gift = unlocked_sp[rng.gen_range(unlocked_sp.len())];
                    self.spells.push(gift);
                    meta.mark_spell(gift);
                }
            }
        }

        if self.round_in_act < 3 {
            self.round_in_act += 1;
        } else {
            self.act += 1;
            self.round_in_act = 1;
            self.rollback_used_in_act = false;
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
        self.boss_intro_timer = if self.boss.is_some() { 1.8 } else { 0.0 };
        self.boss_phase2_triggered = false;
        self.pending_boss_phase2 = false;
        self.cascade_streak = 0;
        self.eclipse_next_move = false;
        self.align_zen_moves = 0;
        self.boss_neutralized = false;
        self.spell_cast_this_round = false;
        self.suits_played_mask = 0;
        self.round_pairs_played = 0;
        self.voeu_double_talismans = false;
        self.forge_pair_counter = 0;
        self.spell_pops = [0.0; 3];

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
        self.talisman_pops = [0.0; 5];
        self.seal_pops = [0.0; 3];
        self.trigger_queue.clear();
        self.trigger_timer = 0.0;
        self.trigger_step_idx = 0;
        self.active_trigger_badges.clear();
        self.pending_tally_score = None;
        self.pending_was_triplet = false;
        self.pending_climax_tier = None;
        self.active_calc_label.clear();
        self.active_calc_badge.clear();
        self.calc_banner_timer = 0.0;
        self.level_won = false;
        self.run_complete_modal = false;
        self.run_lost = false;
        self.loss_reason.clear();
        self.active_sequence = Self::roll_sequence(rng, self.act);
        self.stash.clear();
        self.last_move_from_stash = false;
        self.pending_replace_shop_idx = None;
        self.skip_reward_seed = rng.next_u64();
        self.reroll_cost = self.base_reroll_cost();
        self.refresh_shop_items(rng, meta);
        self.record_shop_discoveries(meta);
    }

    fn check_board_deadlock_reason(&self, board: &Board) -> Option<&'static str> {
        if self.level_won
            || self.pending_win_celebration
            || self.run_lost
            || self.run_complete_modal
            || self.score >= self.target
        {
            return None;
        }
        let rem = board.remaining_count();
        if rem == 0 {
            return Some("Plateau vide - Score insuffisant");
        }
        let mirror_on = self.mirror_active();
        let vortex_on = self.vortex_active();
        let jokers_disabled = self.jokers_disabled();
        let has_stash_free_match =
            board.has_free_match_against_specs(&self.stash, mirror_on, vortex_on, jokers_disabled);
        if has_stash_free_match {
            return None;
        }
        let has_any_match = board.has_any_possible_match_ext(mirror_on, vortex_on, jokers_disabled)
            || board.has_any_match_against_specs(&self.stash, mirror_on, vortex_on, jokers_disabled);
        if rem == 1 {
            let has_brise = self.spells.contains(&SpellKind::BriseBoss);
            let can_masque = !self.stash.is_empty()
                && self.spells.contains(&SpellKind::MasqueArcane)
                && (!jokers_disabled || has_brise);
            let can_align = self.spells.contains(&SpellKind::AlignementZen)
                && board.has_any_match_against_specs(&self.stash, true, vortex_on, jokers_disabled);
            let can_brise = has_brise
                && jokers_disabled
                && board.has_any_match_against_specs(&self.stash, mirror_on, vortex_on, false);
            if can_masque || can_align || can_brise {
                return None;
            }
            return Some("Impasse - Derniere tuile impossible a apparier");
        }
        if !board
            .available_pairs_ext(mirror_on, vortex_on, jokers_disabled)
            .is_empty()
        {
            return None;
        }
        // In Reserve mode, if the player still has open Stash capacity and at least one
        // realizable match remains across (board U stash), they can stash a free tile
        // to uncover buried tiles (including peeling a vertical stack of 2-3 tiles).
        if self.stash.len() < self.max_stash_slots() && has_any_match {
            return None;
        }
        if !has_any_match {
            let has_brise = self.spells.contains(&SpellKind::BriseBoss);
            let can_masque =
                self.spells.contains(&SpellKind::MasqueArcane) && (!jokers_disabled || has_brise);
            let can_align = self.spells.contains(&SpellKind::AlignementZen)
                && (board.has_any_possible_match_ext(true, vortex_on, jokers_disabled)
                    || board.has_any_match_against_specs(
                        &self.stash,
                        true,
                        vortex_on,
                        jokers_disabled,
                    ));
            let can_brise = has_brise
                && jokers_disabled
                && (board.has_any_possible_match_ext(mirror_on, vortex_on, false)
                    || board.has_any_match_against_specs(&self.stash, mirror_on, vortex_on, false));
            if can_masque || can_align || can_brise {
                return None;
            }
            return Some("Impasse - Plus aucune paire realisable");
        }
        if matches!(self.active_boss(), Some(BossKind::TaxeImperiale)) && self.coins < 3 {
            let can_pluie = self.spells.contains(&SpellKind::PluiePieces);
            let can_brise = self.spells.contains(&SpellKind::BriseBoss);
            let can_forge = self.spells.contains(&SpellKind::ForgeAstrale)
                && !self.talismans.iter().any(|(_, lv)| *lv < 3);
            let can_masque = self.spells.contains(&SpellKind::MasqueArcane) && !jokers_disabled;
            let can_align = self.spells.contains(&SpellKind::AlignementZen)
                && !board
                    .available_pairs_ext(true, vortex_on, jokers_disabled)
                    .is_empty();
            if can_pluie || can_brise || can_forge || can_masque || can_align {
                return None;
            }
            return Some("Impasse - Pas assez de pieces pour melanger");
        }
        None
    }
}

const ALL_BOSSES: [BossKind; 7] = [
    BossKind::BrouillardJade,
    BossKind::VentContraire(Suit::Bamboo),
    BossKind::TaxeImperiale,
    BossKind::CoupureCombo,
    BossKind::OeilDeVerite,
    BossKind::SceauDuSilence,
    BossKind::DevoreurFamille,
];

fn build_saved_run(
    phase: save::SavedAscensionPhase,
    ascension: &AscensionRun,
    board: &Board,
    architect_board: &ArchitectBoard,
) -> save::SavedAscensionRun {
    save::SavedAscensionRun {
        phase,
        starter: ascension.starter,
        act: ascension.act,
        round_in_act: ascension.round_in_act,
        endless_mode: ascension.endless_mode,
        run_complete_modal: ascension.run_complete_modal,
        boss: ascension.boss,
        upcoming_boss: ascension.upcoming_boss,
        defeated_boss_ids: ascension.defeated_boss_ids.clone(),
        coins: ascension.coins,
        last_payout_summary: ascension.last_payout_summary.clone(),
        score: ascension.score,
        target: ascension.target,
        speed_timer: ascension.speed_timer,
        speed_max: ascension.speed_max,
        last_suit: ascension.last_suit,
        combo_mult: ascension.combo_mult,
        last_formula: ascension.last_formula.clone(),
        suit_base_bonus: ascension.suit_base_bonus,
        suit_mult_bonus: ascension.suit_mult_bonus,
        digit_base_bonus: ascension.digit_base_bonus,
        digit_mult_bonus: ascension.digit_mult_bonus,
        bag_purge_cost: ascension.bag_purge_cost,
        bag: ascension.bag.clone(),
        talismans: ascension.talismans.clone(),
        seals: ascension.seals.clone(),
        spells: ascension.spells.clone(),
        eclipse_next_move: ascension.eclipse_next_move,
        align_zen_moves: ascension.align_zen_moves,
        boss_neutralized: ascension.boss_neutralized,
        spell_cast_this_round: ascension.spell_cast_this_round,
        run_spells_cast: ascension.run_spells_cast,
        encre_bonus_base: ascension.encre_bonus_base,
        fourneau_bonus_mult: ascension.fourneau_bonus_mult,
        horloge_bonus_mult: ascension.horloge_bonus_mult,
        suits_played_mask: ascension.suits_played_mask,
        round_pairs_played: ascension.round_pairs_played,
        voeu_double_talismans: ascension.voeu_double_talismans,
        forge_pair_counter: ascension.forge_pair_counter,
        cascade_streak: ascension.cascade_streak,
        boss_phase2_triggered: ascension.boss_phase2_triggered,
        shop_items: ascension.shop_items.clone(),
        reroll_cost: ascension.reroll_cost,
        level_won: ascension.level_won,
        rollback_used_in_act: ascension.rollback_used_in_act,
        vouchers: ascension.vouchers.clone(),
        stash: ascension.stash.clone(),
        board_tiles: if ascension.starter == AscensionStarter::Architecte {
            Vec::new()
        } else {
            board.tiles.clone()
        },
        architect_slots: architect_board.slots,
        architect_draw_pile: architect_board.draw_pile.clone(),
        architect_hand: architect_board.hand.clone(),
    }
}

fn persist_ascension_run(
    phase: save::SavedAscensionPhase,
    ascension: &AscensionRun,
    board: &Board,
    architect_board: &ArchitectBoard,
) -> Option<save::SavedRunSummary> {
    if ascension.run_lost {
        return None;
    }
    let snapshot = build_saved_run(phase, ascension, board, architect_board);
    let summary = snapshot.summary();
    save::save_active_run(&snapshot);
    Some(summary)
}

fn restore_saved_run(
    saved: save::SavedAscensionRun,
    rng: &mut Rng,
) -> (AscensionRun, Board, ArchitectBoard, GameState) {
    let pending_win = saved.score >= saved.target && !saved.level_won && !saved.run_complete_modal;
    let run = AscensionRun {
        starter: saved.starter,
        act: saved.act,
        round_in_act: saved.round_in_act,
        endless_mode: saved.endless_mode,
        run_complete_modal: saved.run_complete_modal,
        boss: saved.boss,
        upcoming_boss: saved.upcoming_boss,
        defeated_boss_ids: saved.defeated_boss_ids,
        coins: saved.coins,
        last_payout_summary: saved.last_payout_summary,
        score: saved.score,
        displayed_score: saved.score as f64,
        tally_start_score: saved.score as f64,
        tally_elapsed: 0.0,
        tally_duration: 0.0,
        tick_cooldown: 0.0,
        tick_step: 0,
        last_move_total: 0,
        pending_big_score_fanfare: false,
        pending_win_celebration: pending_win,
        score_spark_cooldown: 0.0,
        speed_timer: saved.speed_timer,
        speed_max: saved.speed_max,
        target: saved.target,
        last_suit: saved.last_suit,
        combo_mult: saved.combo_mult,
        last_formula: saved.last_formula,
        formula_pop: 0.0,
        suit_base_bonus: saved.suit_base_bonus,
        suit_mult_bonus: saved.suit_mult_bonus,
        digit_base_bonus: saved.digit_base_bonus,
        digit_mult_bonus: saved.digit_mult_bonus,
        bag_purge_cost: saved.bag_purge_cost,
        bag: saved.bag,
        talismans: saved.talismans,
        talisman_pops: [0.0; 5],
        seals: saved.seals,
        seal_pops: [0.0; 3],
        spells: saved.spells,
        spell_pops: [0.0; 3],
        vouchers: saved.vouchers,
        stash: saved.stash,
        last_move_from_stash: false,
        eclipse_next_move: saved.eclipse_next_move,
        align_zen_moves: saved.align_zen_moves,
        boss_neutralized: saved.boss_neutralized,
        spell_cast_this_round: saved.spell_cast_this_round,
        run_spells_cast: saved.run_spells_cast,
        run_glass_shattered: 0,
        run_sequences_completed: 0,
        encre_bonus_base: saved.encre_bonus_base,
        fourneau_bonus_mult: saved.fourneau_bonus_mult,
        horloge_bonus_mult: saved.horloge_bonus_mult,
        suits_played_mask: saved.suits_played_mask,
        round_pairs_played: saved.round_pairs_played,
        voeu_double_talismans: saved.voeu_double_talismans,
        forge_pair_counter: saved.forge_pair_counter,
        trigger_queue: VecDeque::new(),
        trigger_timer: 0.0,
        trigger_step_idx: 0,
        active_trigger_badges: Vec::new(),
        active_calc_label: String::new(),
        active_calc_badge: String::new(),
        active_calc_color: Color::from_rgba(255, 224, 118, 255),
        calc_banner_timer: 0.0,
        pending_tally_score: None,
        pending_was_triplet: false,
        pending_climax_tier: None,
        cascade_streak: saved.cascade_streak,
        boss_taunt: saved
            .boss
            .map_or_else(String::new, |b| b.taunt_intro().to_string()),
        boss_flash: 0.0,
        boss_hurt_flash: 0.0,
        boss_intro_timer: 0.0,
        boss_phase2_triggered: saved.boss_phase2_triggered,
        pending_boss_phase2: false,
        shop_items: saved.shop_items,
        reroll_cost: saved.reroll_cost,
        level_won: saved.level_won,
        run_lost: false,
        loss_reason: String::new(),
        active_sequence: AscensionRun::roll_sequence(rng, saved.act),
        rollback_used_in_act: saved.rollback_used_in_act,
        pending_replace_shop_idx: None,
        skip_reward_seed: rng.next_u64(),
    };
    let (board, architect_board) = if run.starter == AscensionStarter::Architecte {
        let ab = ArchitectBoard {
            slots: saved.architect_slots,
            draw_pile: saved.architect_draw_pile,
            hand: saved.architect_hand,
        };
        (new_ascension_board(&run, rng), ab)
    } else {
        let b = if saved.board_tiles.is_empty() {
            new_ascension_board(&run, rng)
        } else {
            Board::from_saved_tiles(saved.board_tiles, rng.next_u64())
        };
        let ab = ArchitectBoard::new(&run.bag, rng.next_u64());
        (b, ab)
    };
    let target_state = match saved.phase {
        save::SavedAscensionPhase::Playing => GameState::Ascension,
        save::SavedAscensionPhase::Shop => GameState::Shop,
    };
    (run, board, architect_board, target_state)
}

#[allow(clippy::too_many_arguments)]
fn start_new_ascension_run(
    starter: AscensionStarter,
    ui_rng: &mut Rng,
    meta: &mut MetaProgress,
    settings: &VisualSettings,
    sound_enabled: bool,
    sounds: &SoundBank,
    ascension: &mut AscensionRun,
    board: &mut Board,
    architect_board: &mut ArchitectBoard,
    saved_run_summary: &mut Option<save::SavedRunSummary>,
    selected_hand: &mut Option<usize>,
    view_zoom: &mut f32,
    view_pan: &mut Vec2,
    modal_grace: &mut f32,
    selected: &mut Option<usize>,
    hint_pair: &mut Option<(usize, usize)>,
    floating_texts: &mut Vec<FloatingText>,
    flying_tokens: &mut Vec<FlyingToken>,
    particles: &mut Vec<Particle>,
    shockwaves: &mut Vec<Shockwave>,
) -> GameState {
    sounds.play_shuffle();
    *ascension = AscensionRun::new(starter, ui_rng, meta);
    ascension.record_shop_discoveries(meta);
    save::save_state(settings, sound_enabled, meta);
    if starter == AscensionStarter::Architecte {
        *architect_board = ArchitectBoard::new(&ascension.bag, ui_rng.next_u64());
        *selected_hand = Some(0);
    } else {
        *board = new_ascension_board(ascension, ui_rng);
    }
    *saved_run_summary =
        persist_ascension_run(save::SavedAscensionPhase::Playing, ascension, board, architect_board);
    *view_zoom = 1.0;
    *view_pan = Vec2::ZERO;
    *modal_grace = 0.0;
    *selected = None;
    *hint_pair = None;
    floating_texts.clear();
    flying_tokens.clear();
    particles.clear();
    shockwaves.clear();
    GameState::Ascension
}

fn draw_boss_trophy_strip(
    assets: &TileAssets,
    meta: &MetaProgress,
    rect: Rect,
    compact: bool,
    allow_hover: bool,
) -> Option<(f32, f32, String, String, String, Color)> {
    draw_rectangle(rect.x, rect.y, rect.w, rect.h, Color::from_rgba(16, 26, 22, 228));
    draw_rectangle_lines(
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        1.5,
        Color::from_rgba(182, 162, 108, 175),
    );
    let pad = 6.0;
    let gap = if compact { 4.0 } else { 8.0 };
    let slot_w = ((rect.w - pad * 2.0 - gap * 5.0) / 6.0).max(24.0);
    let slot_h = (rect.h - 8.0).max(20.0);
    let (mx, my) = mouse_position();
    let mut tooltip = None;

    for (i, &boss) in ALL_BOSSES.iter().enumerate() {
        let id = MetaProgress::boss_id(boss);
        let seen = meta.has_boss(id);
        let defeats = meta.boss_defeats(id);
        let best = meta.boss_best_score(id);
        let defeated = defeats > 0;
        let sx = rect.x + pad + i as f32 * (slot_w + gap);
        let sy = rect.y + 4.0;
        let srect = Rect::new(sx, sy, slot_w, slot_h);
        let hov = allow_hover && srect.contains(Vec2::new(mx, my));
        let ac = boss.aura_color();

        draw_rectangle(
            sx,
            sy,
            slot_w,
            slot_h,
            if defeated {
                Color::from_rgba(48, 38, 16, 236)
            } else if seen {
                Color::from_rgba(38, 22, 22, 222)
            } else {
                Color::from_rgba(20, 24, 22, 198)
            },
        );
        draw_rectangle_lines(
            sx,
            sy,
            slot_w,
            slot_h,
            if hov { 2.2 } else { 1.3 },
            if hov {
                Color::from_rgba(255, 224, 102, 255)
            } else if defeated {
                Color::from_rgba(244, 206, 86, 225)
            } else if seen {
                Color::new(ac.r, ac.g, ac.b, 0.62)
            } else {
                Color::from_rgba(74, 80, 78, 155)
            },
        );

        if seen || defeated {
            let em_sz = (slot_h - 6.0).clamp(18.0, if compact { 26.0 } else { 32.0 });
            let show_text = slot_w >= 62.0;
            let ex = if show_text {
                sx + 4.0
            } else {
                sx + (slot_w - em_sz) * 0.5
            };
            let ey = sy + (slot_h - em_sz) * 0.5;
            let tint = if defeated {
                WHITE
            } else {
                Color::new(0.86, 0.80, 0.78, 0.90)
            };
            assets.draw_boss_emblem(id, Rect::new(ex, ey, em_sz, em_sz), tint);

            if defeated {
                let star_r = if compact { 5.2 } else { 6.2 };
                draw_star_5(
                    ex + em_sz - 2.0,
                    ey + 4.0,
                    star_r,
                    star_r * 0.46,
                    Color::from_rgba(255, 220, 68, 255),
                );
            }
            if show_text {
                let tx = ex + em_sz + 5.0;
                let max_tw = (sx + slot_w - tx - 3.0).max(16.0);
                let line1 = if defeated {
                    format!("x{defeats}")
                } else {
                    "Vu".to_string()
                };
                let mut fs1 = if compact { 12.0f32 } else { 15.0f32 };
                while fs1 > 10.0 && measure_text(&line1, None, fs1 as u16, 1.0).width > max_tw {
                    fs1 -= 1.0;
                }
                if defeated && slot_h >= 28.0 && slot_w >= 86.0 {
                    draw_text(
                        &line1,
                        tx,
                        sy + slot_h * 0.44,
                        fs1,
                        Color::from_rgba(255, 228, 128, 255),
                    );
                    let line2 = format_compact_score(best);
                    let mut fs2 = if compact { 11.0f32 } else { 13.0f32 };
                    while fs2 > 9.0 && measure_text(&line2, None, fs2 as u16, 1.0).width > max_tw {
                        fs2 -= 1.0;
                    }
                    draw_text(
                        &line2,
                        tx,
                        sy + slot_h * 0.84,
                        fs2,
                        Color::from_rgba(232, 240, 214, 240),
                    );
                } else {
                    draw_text(
                        &line1,
                        tx,
                        sy + slot_h * 0.64,
                        fs1,
                        if defeated {
                            Color::from_rgba(255, 228, 128, 255)
                        } else {
                            Color::from_rgba(218, 178, 168, 225)
                        },
                    );
                }
            } else if defeated {
                let badge = format!("x{defeats}");
                let bd = measure_text(&badge, None, 10, 1.0);
                draw_rectangle(
                    sx + slot_w - bd.width - 4.0,
                    sy + slot_h - 11.0,
                    bd.width + 4.0,
                    11.0,
                    Color::from_rgba(24, 18, 8, 225),
                );
                draw_text(
                    &badge,
                    sx + slot_w - bd.width - 2.0,
                    sy + slot_h - 2.0,
                    10.0,
                    Color::from_rgba(255, 228, 128, 255),
                );
            }
        } else {
            let q = "?";
            let qd = measure_text(q, None, if compact { 16 } else { 20 }, 1.0);
            draw_text(
                q,
                sx + (slot_w - qd.width) * 0.5,
                sy + slot_h * 0.68,
                if compact { 16.0 } else { 20.0 },
                Color::from_rgba(128, 138, 132, 210),
            );
        }

        if hov {
            let (title, subtitle, body, accent) = if seen || defeated {
                let sub = if defeated {
                    format!("Vaincu x{defeats} | Record: {best} pts")
                } else {
                    "Rencontre - Pas encore vaincu".to_string()
                };
                (
                    boss.persona_name().to_string(),
                    sub,
                    format!("{} : {}", boss.persona_role(), boss.description()),
                    if defeated {
                        Color::from_rgba(255, 218, 82, 255)
                    } else {
                        ac
                    },
                )
            } else {
                (
                    "Boss inconnu".to_string(),
                    "Non rencontre".to_string(),
                    "Atteignez la Manche 3 d'un Acte pour decouvrir ce Boss.".to_string(),
                    Color::from_rgba(148, 158, 152, 255),
                )
            };
            tooltip = Some((sx + slot_w * 0.5, sy + slot_h + 6.0, title, subtitle, body, accent));
        }
    }
    tooltip
}

fn draw_confirm_modal(action: ConfirmAction) -> (bool, bool) {
    let sw = screen_width();
    let sh = screen_height();
    draw_rectangle(0.0, 0.0, sw, sh, Color::from_rgba(0, 0, 0, 178));

    let mw = (sw - 28.0).min(540.0);
    let mh = if sh < 420.0 { 196.0 } else { 236.0 };
    let mx = (sw - mw) * 0.5;
    let my = (sh - mh) * 0.5;
    let (title, body, confirm_lbl, confirm_col, border_col) = match action {
        ConfirmAction::EndAscensionRun => (
            "Terminer la partie en cours ?".to_string(),
            "Votre progression Ascension actuelle sera definitivement perdue (Codex et records conserves).".to_string(),
            "Terminer",
            Color::from_rgba(168, 46, 46, 255),
            Color::from_rgba(232, 92, 76, 255),
        ),
        ConfirmAction::OverwriteWithStarter(starter) => (
            "Remplacer la partie en cours ?".to_string(),
            format!(
                "1 seule partie Ascension en cours a la fois. Lancer \"{}\" effacera definitivement la partie sauvegardee.",
                starter.title()
            ),
            "Remplacer",
            Color::from_rgba(176, 86, 38, 255),
            Color::from_rgba(244, 198, 86, 255),
        ),
    };

    draw_rectangle(mx + 4.0, my + 6.0, mw, mh, Color::from_rgba(0, 0, 0, 140));
    draw_rectangle(mx, my, mw, mh, Color::from_rgba(26, 20, 20, 250));
    draw_rectangle(mx, my, mw, 7.0, border_col);
    draw_rectangle_lines(mx, my, mw, mh, 3.0, border_col);

    draw_centered_wrapped_text(
        &title,
        sw * 0.5,
        my + if sh < 420.0 { 38.0 } else { 46.0 },
        mw - 28.0,
        if mw < 380.0 { 20.0 } else { 26.0 },
        28.0,
        Color::from_rgba(255, 228, 178, 255),
    );
    draw_centered_wrapped_text(
        &body,
        sw * 0.5,
        my + if sh < 420.0 { 78.0 } else { 96.0 },
        mw - 34.0,
        if mw < 380.0 { 15.0 } else { 18.0 },
        if mw < 380.0 { 19.0 } else { 23.0 },
        Color::from_rgba(238, 226, 222, 245),
    );

    let gap = 14.0;
    let bw = ((mw - 42.0 - gap) * 0.5).min(200.0);
    let bh = if sh < 420.0 { 40.0 } else { 48.0 };
    let bx = sw * 0.5 - bw - gap * 0.5;
    let by = my + mh - bh - 16.0;
    let b_cancel = Button::new(Rect::new(bx, by, bw, bh), "Annuler", Color::from_rgba(58, 78, 86, 255));
    let b_ok = Button::new(Rect::new(bx + bw + gap, by, bw, bh), confirm_lbl, confirm_col);
    let cancelled = b_cancel.draw_and_check() || is_key_pressed(KeyCode::Escape);
    let confirmed = !cancelled && b_ok.draw_and_check();
    (confirmed, cancelled)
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
    if run.starter == AscensionStarter::Reserve {
        Board::new_from_pairs_for_reserve(
            &ascension_reserve_layout(),
            &run.bag.pairs,
            rng.next_u64(),
            3,
        )
    } else {
        Board::new_from_pairs(&ascension_layout(), &run.bag.pairs, rng.next_u64())
    }
}

fn compute_board_metrics(
    board: &Board,
    left_margin: f32,
    right_margin: f32,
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

    let avail_w = (sw - left_margin - right_margin - 24.0).max(200.0);
    let avail_h = (sh - top_margin - bottom_margin - 18.0).max(140.0);

    let max_tw_by_w = avail_w / (grid_w_tiles + 0.55);
    let max_tw_by_h = (avail_h / (grid_h_tiles + 0.55)) * 0.76;
    let base_tile_w = max_tw_by_w.min(max_tw_by_h).clamp(16.0, 108.0);
    let tile_w = (base_tile_w * zoom).clamp(12.0, 150.0);
    let tile_h = tile_w * 1.30;

    let total_w = grid_w_tiles * tile_w;
    let total_h = grid_h_tiles * tile_h;

    let origin_x = left_margin
        + (sw - left_margin - right_margin - total_w) * 0.5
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

/// Snapshot of all unlockable challenges, starters, and classic presets before a meta update.
#[derive(Clone)]
struct UnlockSnapshot {
    conditions: [bool; 22],
    starters: [bool; 7],
    presets: [bool; 12],
}

impl UnlockSnapshot {
    fn capture(meta: &MetaProgress) -> Self {
        let mut conditions = [false; 22];
        for (i, c) in UnlockCondition::all().into_iter().enumerate() {
            conditions[i] = c.is_unlocked(meta);
        }
        let mut starters = [false; 7];
        for (i, s) in AscensionStarter::all().into_iter().enumerate() {
            starters[i] = s.is_unlocked(meta.best_act, meta.ascension_wins, meta.total_spells_cast);
        }
        let mut presets = [false; 12];
        for (i, p) in ClassicBoardPreset::all().into_iter().enumerate() {
            presets[i] = meta.classic_wins >= p.required_wins();
        }
        Self {
            conditions,
            starters,
            presets,
        }
    }
}

/// Compares `before` against updated `meta`, appends detailed items to `pending_recap`,
/// triggers a crisp golden toast banner, and returns whether anything new unlocked.
fn collect_new_unlocks(
    before: &UnlockSnapshot,
    meta: &MetaProgress,
    pending_recap: &mut Vec<UnlockRecapItem>,
    unlock_banner: &mut Option<(String, f32)>,
) -> bool {
    let mut newly_added: Vec<String> = Vec::new();

    for (i, cond) in UnlockCondition::all().into_iter().enumerate() {
        if !before.conditions[i] && cond.is_unlocked(meta) {
            let (reward_title, reward_subtitle, body, accent) = cond.reward_detail();
            newly_added.push(reward_title.clone());
            pending_recap.push(UnlockRecapItem {
                category_label: "DEFI UNLOCK".to_string(),
                challenge_title: cond.title().to_string(),
                reward_title,
                reward_subtitle,
                body,
                tip: format!("Condition accomplie : {}", cond.requirement_text()),
                accent,
                visual: cond.primary_visual(),
            });
        }
    }

    for (i, st) in AscensionStarter::all().into_iter().enumerate() {
        let now_open = st.is_unlocked(meta.best_act, meta.ascension_wins, meta.total_spells_cast);
        if !before.starters[i] && now_open {
            newly_added.push(st.title().to_string());
            pending_recap.push(UnlockRecapItem {
                category_label: "NOUVEAU SET ASCENSION".to_string(),
                challenge_title: st.subtitle().to_string(),
                reward_title: st.title().to_string(),
                reward_subtitle: "Deck de depart debloque !".to_string(),
                body: st.description().to_string(),
                tip: format!("Recompense : {}", st.unlock_hint()),
                accent: Color::from_rgba(168, 128, 252, 255),
                visual: UnlockVisual::Crest,
            });
        }
    }

    for (i, preset) in ClassicBoardPreset::all().into_iter().enumerate() {
        let now_open = meta.classic_wins >= preset.required_wins();
        if !before.presets[i] && now_open {
            newly_added.push(preset.title().to_string());
            pending_recap.push(UnlockRecapItem {
                category_label: "NOUVEAU PLATEAU CLASSIQUE".to_string(),
                challenge_title: format!("{} tuiles", preset.tile_count()),
                reward_title: preset.title().to_string(),
                reward_subtitle: "Disponible dans Plateaux Libres !".to_string(),
                body: format!("Debloque apres {} victoire(s) en Mode Classique.", preset.required_wins()),
                tip: "Essayez d'obtenir l'Etoile Puriste sans melange ni indice !".to_string(),
                accent: Color::from_rgba(88, 224, 152, 255),
                visual: UnlockVisual::Crest,
            });
        }
    }

    if !newly_added.is_empty() {
        let msg = if newly_added.len() == 1 {
            format!("DEBLOQUE : {} !", newly_added[0])
        } else {
            format!(
                "DEBLOQUE ({}) : {} !",
                newly_added.len(),
                newly_added[0]
            )
        };
        *unlock_banner = Some((msg, 3.8));
        true
    } else {
        false
    }
}

/// Active visual climax overlay triggered by a high-scoring move or Codex preview.
#[derive(Clone, Copy, Debug)]
struct ScoreClimaxEffect {
    tier: ScoreEffectTier,
    elapsed: f32,
    duration: f32,
}

impl ScoreClimaxEffect {
    fn new(tier: ScoreEffectTier) -> Self {
        let duration = match tier {
            ScoreEffectTier::EtincelleBambou => 0.70,
            ScoreEffectTier::FlammeOr => 0.95,
            ScoreEffectTier::TonnerreJade => 1.15,
            ScoreEffectTier::FureurDragon => 1.35,
            ScoreEffectTier::SupernovaCeleste => 1.55,
            ScoreEffectTier::EclipseCosmique => 1.85,
        };
        Self {
            tier,
            elapsed: 0.0,
            duration,
        }
    }
}

fn trigger_score_climax(
    tier: ScoreEffectTier,
    sw: f32,
    sh: f32,
    sounds: &SoundBank,
    screen_shake: &mut f32,
    shockwaves: &mut Vec<Shockwave>,
    particles: &mut Vec<Particle>,
    floating_texts: &mut Vec<FloatingText>,
    climax: &mut Option<ScoreClimaxEffect>,
) {
    sounds.play_score_tier(tier.index());
    let ac = tier.accent();
    *climax = Some(ScoreClimaxEffect::new(tier));
    let shake = match tier {
        ScoreEffectTier::EtincelleBambou => 0.25,
        ScoreEffectTier::FlammeOr => 0.55,
        ScoreEffectTier::TonnerreJade => 0.78,
        ScoreEffectTier::FureurDragon => 0.92,
        ScoreEffectTier::SupernovaCeleste => 1.0,
        ScoreEffectTier::EclipseCosmique => 1.15,
    };
    *screen_shake = screen_shake.max(shake);
    shockwaves.push(Shockwave::new(sw * 0.5, sh * 0.45, sw * (0.20 + tier.index() as f32 * 0.06), ac));
    if tier.index() >= 2 {
        shockwaves.push(Shockwave::new(
            sw * 0.5,
            sh * 0.45,
            sw * (0.14 + tier.index() as f32 * 0.045),
            Color::from_rgba(255, 240, 176, 255),
        ));
    }
    let burst_n = 14 + tier.index() * 10;
    Particle::spawn_burst(particles, sw * 0.5, sh * 0.45, burst_n, ac, 0.9 + tier.index() as f32 * 0.16);
    floating_texts.push(FloatingText::new(
        tier.impact_banner(),
        sw * 0.5,
        sh * 0.34,
        ac,
        30.0 + tier.index() as f32 * 3.2,
    ));
}

fn draw_score_climax(climax: &mut Option<ScoreClimaxEffect>, sw: f32, sh: f32, dt: f32) {
    let Some(fx) = climax.as_mut() else {
        return;
    };
    fx.elapsed += dt;
    let p = (fx.elapsed / fx.duration).clamp(0.0, 1.0);
    let alpha = (1.0 - p * p).max(0.0);
    let cx = sw * 0.5;
    let cy = sh * 0.45;
    let ac = fx.tier.accent();

    match fx.tier {
        ScoreEffectTier::EtincelleBambou => {
            let r = 40.0 + p * 180.0;
            draw_circle_lines(cx, cy, r, 3.0, Color::new(ac.r, ac.g, ac.b, alpha * 0.7));
        }
        ScoreEffectTier::FlammeOr => {
            draw_rectangle_lines(3.0, 3.0, sw - 6.0, sh - 6.0, 8.0 * alpha, Color::new(ac.r, ac.g, ac.b, alpha * 0.65));
            let r = 60.0 + p * 260.0;
            draw_circle(cx, cy, r * 0.45, Color::new(1.0, 0.85, 0.32, alpha * 0.14));
            for i in 0..8 {
                let a = i as f32 * std::f32::consts::FRAC_PI_4 + p * 1.4;
                let x = cx + a.cos() * r;
                let y = cy + a.sin() * r * 0.65;
                draw_circle(x, y, (10.0 * alpha).max(1.5), Color::new(1.0, 0.80, 0.25, alpha * 0.8));
            }
        }
        ScoreEffectTier::TonnerreJade => {
            draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.20, 0.92, 0.82, alpha * 0.14));
            draw_rectangle_lines(4.0, 4.0, sw - 8.0, sh - 8.0, 10.0 * alpha, Color::new(ac.r, ac.g, ac.b, alpha * 0.8));
            for side in [-1.0f32, 1.0] {
                let bx = cx + side * (sw * 0.22 + p * 70.0);
                draw_line(bx, 0.0, bx - side * 42.0, sh * 0.35, 5.0 * alpha, Color::new(0.75, 1.0, 0.96, alpha));
                draw_line(bx - side * 42.0, sh * 0.35, bx + side * 26.0, sh * 0.72, 4.0 * alpha, Color::new(0.20, 0.96, 0.80, alpha));
            }
        }
        ScoreEffectTier::FureurDragon => {
            draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.95, 0.22, 0.12, alpha * 0.16));
            draw_rectangle_lines(4.0, 4.0, sw - 8.0, sh - 8.0, 14.0 * alpha, Color::new(1.0, 0.42, 0.18, alpha * 0.85));
            for i in 0..12 {
                let a = i as f32 * (std::f32::consts::TAU / 12.0) + p * 1.8;
                let r1 = 50.0 + p * 190.0;
                let r2 = r1 + 95.0;
                draw_line(
                    cx + a.cos() * r1,
                    cy + a.sin() * r1 * 0.72,
                    cx + a.cos() * r2,
                    cy + a.sin() * r2 * 0.72,
                    5.0 * alpha,
                    Color::new(1.0, 0.72, 0.22, alpha * 0.85),
                );
            }
        }
        ScoreEffectTier::SupernovaCeleste => {
            draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.92, 0.48, 1.0, alpha * 0.18));
            let rays = 16;
            for i in 0..rays {
                let a = i as f32 * (std::f32::consts::TAU / rays as f32) + p * 0.9;
                let col = if i % 2 == 0 {
                    Color::new(1.0, 0.56, 0.98, alpha * 0.55)
                } else {
                    Color::new(0.45, 0.92, 1.0, alpha * 0.55)
                };
                draw_line(
                    cx,
                    cy,
                    cx + a.cos() * sw * 0.75,
                    cy + a.sin() * sw * 0.75,
                    12.0 * alpha,
                    col,
                );
            }
            draw_circle(cx, cy, 35.0 + p * 150.0, Color::new(1.0, 0.95, 1.0, alpha * 0.35));
        }
        ScoreEffectTier::EclipseCosmique => {
            draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.08, 0.04, 0.18, alpha * 0.48));
            let r = 80.0 + p * 260.0;
            draw_poly_lines(cx, cy, 8, r, p * 48.0, 5.0 * alpha, Color::new(1.0, 0.86, 0.38, alpha));
            draw_poly_lines(cx, cy, 8, r * 0.78, -p * 64.0, 4.0 * alpha, Color::new(0.72, 0.52, 1.0, alpha));
            for i in 0..18 {
                let a = i as f32 * (std::f32::consts::TAU / 18.0) + p * 1.4;
                let dist = 90.0 + (p * 340.0) * (0.6 + (i % 3) as f32 * 0.25);
                draw_circle(
                    cx + a.cos() * dist,
                    cy + a.sin() * dist * 0.65,
                    (7.0 * alpha).max(1.5),
                    Color::new(1.0, 0.90, 0.52, alpha),
                );
            }
            draw_rectangle_lines(4.0, 4.0, sw - 8.0, sh - 8.0, 14.0 * alpha, Color::new(0.78, 0.56, 1.0, alpha * 0.9));
        }
    }

    if p >= 1.0 {
        *climax = None;
    }
}

/// Draws the compact live step-by-step calculation breakdown pill during Mode Lent / Rapide.
fn draw_calc_stage_banner(
    ascension: &AscensionRun,
    fast_scoring: bool,
    sw: f32,
    y_top: f32,
    compact: bool,
) {
    if ascension.trigger_queue.is_empty() && ascension.calc_banner_timer <= 0.0 {
        return;
    }
    if ascension.active_calc_label.is_empty() {
        return;
    }
    let alpha = if !ascension.trigger_queue.is_empty() || ascension.is_tallying() {
        1.0
    } else {
        (ascension.calc_banner_timer / 0.45).clamp(0.0, 1.0)
    };
    let ac = ascension.active_calc_color;
    let mode_tag = if fast_scoring { "RAPIDE" } else { "LENT" };
    let txt = format!(
        "[{}]  {}  {}   |   {}",
        mode_tag, ascension.active_calc_label, ascension.active_calc_badge, ascension.last_formula
    );
    let mut fs = if compact { 14.0f32 } else { 19.0f32 };
    let max_w = sw - 28.0;
    while fs > 11.0 && measure_text(&txt, None, fs as u16, 1.0).width > max_w - 28.0 {
        fs -= 1.0;
    }
    let d = measure_text(&txt, None, fs as u16, 1.0);
    let bw = (d.width + 32.0).min(max_w);
    let bh = if compact { 30.0 } else { 38.0 };
    let bx = (sw - bw) * 0.5;
    draw_rectangle(bx, y_top, bw, bh, Color::new(0.05, 0.09, 0.08, 0.94 * alpha));
    draw_rectangle_lines(bx, y_top, bw, bh, 2.5, Color::new(ac.r, ac.g, ac.b, alpha));
    draw_text(&txt, bx + (bw - d.width) * 0.5, y_top + bh * 0.68, fs, Color::new(1.0, 0.96, 0.86, alpha));
}

/// Draws the right-flank Active Spell Dock during Ascension gameplay (adapts to compact height).
/// Returns `(optional_tooltip, optional_clicked_spell_slot)`.
#[allow(clippy::too_many_arguments)]
fn draw_spell_dock(
    assets: &TileAssets,
    ascension: &AscensionRun,
    top_h: f32,
    bottom_h: f32,
    dock_w: f32,
    interactive: bool,
) -> (Option<(f32, f32, String, String, String, Color)>, Option<usize>) {
    let sw = screen_width();
    let sh = screen_height();
    let compact = dock_w < 108.0 || (sh - top_h - bottom_h) < 320.0;
    let pw = dock_w;
    let px = sw - pw - if compact { 6.0 } else { 12.0 };
    let py = top_h + if compact { 6.0 } else { 10.0 };
    let ph = (sh - top_h - bottom_h - if compact { 12.0 } else { 20.0 }).max(180.0);

    draw_rectangle(px, py, pw, ph, Color::from_rgba(18, 22, 42, 232));
    draw_rectangle(px, py, pw, 5.0, Color::from_rgba(128, 136, 252, 255));
    draw_rectangle_lines(px, py, pw, ph, 2.0, Color::from_rgba(148, 162, 248, 195));

    let max_slots = ascension.max_spell_slots();
    let visible_slots = max_slots.max(ascension.spells.len());
    let hdr = format!("SORTS {}/{max_slots}", ascension.spells.len());
    let hdr_fs = if compact { 14.0 } else { 18.0 };
    let hd = measure_text(&hdr, None, hdr_fs as u16, 1.0);
    draw_text(
        &hdr,
        px + (pw - hd.width) * 0.5,
        py + if compact { 20.0 } else { 28.0 },
        hdr_fs,
        Color::from_rgba(196, 212, 255, 250),
    );

    let (mx, my) = mouse_position();
    let mp = Vec2::new(mx, my);
    let left_pressed = is_mouse_button_pressed(MouseButton::Left);

    let avail_slot_h = (ph - if compact { 44.0 } else { 96.0 }).max(110.0);
    let slot_step_max = avail_slot_h / visible_slots.max(1) as f32;
    let gap = if compact { 6.0 } else { 14.0 };
    let lbl_h = if compact { 10.0 } else { 18.0 };
    let tile_h: f32 = (slot_step_max - gap - lbl_h)
        .min(if visible_slots >= 3 { 88.0 } else { 104.0 })
        .max(38.0);
    let tile_w = (tile_h * 0.77).round().min(pw - 14.0);
    let start_y = py + if compact { 28.0 } else { 42.0 };

    let mut tooltip: Option<(f32, f32, String, String, String, Color)> = None;
    let mut cast_slot: Option<usize> = None;

    for slot in 0..visible_slots {
        let tx = px + (pw - tile_w) * 0.5;
        let ty = start_y + slot as f32 * (tile_h + gap + lbl_h);
        let rect = Rect::new(tx, ty, tile_w, tile_h);
        if let Some(&sp) = ascension.spells.get(slot) {
            let disabled = !interactive
                || ascension.level_won
                || ascension.pending_win_celebration
                || ascension.run_lost;
            let hov = !disabled && rect.contains(mp);
            let pop = ascension.spell_pops.get(slot).copied().unwrap_or(0.0);
            draw_spell_tile_25d(
                assets,
                rect,
                sp.rarity().color(),
                sp.index(),
                sp.effect_badge(),
                pop,
                hov,
                disabled,
            );
            if !compact {
                let lbl = if hov { "LANCER !" } else { "Cliquer" };
                let ld = measure_text(lbl, None, 15, 1.0);
                draw_text(
                    lbl,
                    px + (pw - ld.width) * 0.5,
                    ty + tile_h + 15.0,
                    15.0,
                    if hov {
                        Color::from_rgba(255, 226, 108, 255)
                    } else {
                        Color::from_rgba(182, 198, 240, 215)
                    },
                );
            }
            if rect.contains(mp) && interactive {
                tooltip = Some((
                    px,
                    ty + tile_h * 0.4,
                    sp.title().to_string(),
                    format!("Sort {} (Actif)", sp.rarity().label()),
                    format!("{}  {}", sp.description(), sp.detailed_tip()),
                    sp.accent(),
                ));
            }
            if hov && left_pressed {
                cast_slot = Some(slot);
            }
        } else {
            draw_rectangle(tx, ty, tile_w, tile_h, Color::from_rgba(22, 26, 48, 200));
            draw_rectangle_lines(tx, ty, tile_w, tile_h, 1.5, Color::from_rgba(104, 118, 178, 165));
            draw_text(
                "?",
                tx + tile_w * 0.5 - 5.0,
                ty + tile_h * 0.5 + 7.0,
                if compact { 18.0 } else { 22.0 },
                Color::from_rgba(116, 130, 184, 170),
            );
        }
    }

    // Active Spell Buff indicator chips near bottom of dock
    let chip_fs = if compact { 12.0 } else { 15.0 };
    let chip_h = if compact { 17.0 } else { 22.0 };
    let mut chip_y = py + ph - 8.0;
    if ascension.boss_neutralized {
        draw_rectangle(px + 6.0, chip_y - chip_h, pw - 12.0, chip_h, Color::from_rgba(148, 52, 42, 238));
        draw_text("BOSS STOP", px + 10.0, chip_y - 4.0, chip_fs, Color::from_rgba(255, 236, 148, 255));
        chip_y -= chip_h + 4.0;
    }
    if ascension.align_zen_moves > 0 {
        draw_rectangle(px + 6.0, chip_y - chip_h, pw - 12.0, chip_h, Color::from_rgba(32, 118, 98, 238));
        draw_text(
            &format!("ZEN x{}", ascension.align_zen_moves),
            px + 14.0,
            chip_y - 4.0,
            chip_fs,
            Color::from_rgba(196, 255, 236, 255),
        );
        chip_y -= chip_h + 4.0;
    }
    if ascension.eclipse_next_move {
        draw_rectangle(px + 6.0, chip_y - chip_h, pw - 12.0, chip_h, Color::from_rgba(156, 36, 56, 242));
        draw_text("ECLIPSE x3", px + 10.0, chip_y - 4.0, chip_fs, Color::from_rgba(255, 218, 128, 255));
        chip_y -= chip_h + 4.0;
    }
    if ascension.voeu_double_talismans {
        draw_rectangle(px + 6.0, chip_y - chip_h, pw - 12.0, chip_h, Color::from_rgba(168, 118, 24, 242));
        draw_text("VOEU x2", px + 14.0, chip_y - 4.0, chip_fs, Color::from_rgba(255, 242, 168, 255));
    }

    (tooltip, cast_slot)
}

/// Draws a horizontal Active Spell Strip (used on mobile Portrait above the bottom bar).
fn draw_spell_strip(
    assets: &TileAssets,
    ascension: &AscensionRun,
    strip_y: f32,
    strip_h: f32,
    interactive: bool,
) -> (Option<(f32, f32, String, String, String, Color)>, Option<usize>) {
    let sw = screen_width();
    draw_rectangle(6.0, strip_y, sw - 12.0, strip_h, Color::from_rgba(18, 22, 42, 236));
    draw_rectangle(6.0, strip_y, sw - 12.0, 4.0, Color::from_rgba(128, 136, 252, 255));
    draw_rectangle_lines(6.0, strip_y, sw - 12.0, strip_h, 1.6, Color::from_rgba(148, 162, 248, 195));

    let max_slots = ascension.max_spell_slots();
    let visible_slots = max_slots.max(ascension.spells.len());
    draw_text(
        &format!("SORTS {}/{max_slots}", ascension.spells.len()),
        14.0,
        strip_y + 24.0,
        15.0,
        Color::from_rgba(196, 212, 255, 250),
    );
    // Compact buff indicator on the left side under the label
    let mut bx = 14.0;
    let by = strip_y + 34.0;
    if ascension.boss_neutralized {
        draw_rectangle(bx, by, 72.0, 18.0, Color::from_rgba(148, 52, 42, 240));
        draw_text("NO BOSS", bx + 5.0, by + 13.0, 13.0, Color::from_rgba(255, 236, 148, 255));
        bx += 76.0;
    }
    if ascension.align_zen_moves > 0 {
        draw_rectangle(bx, by, 54.0, 18.0, Color::from_rgba(32, 118, 98, 240));
        draw_text(&format!("ZEN x{}", ascension.align_zen_moves), bx + 5.0, by + 13.0, 13.0, Color::from_rgba(196, 255, 236, 255));
        bx += 58.0;
    } else if ascension.eclipse_next_move {
        draw_rectangle(bx, by, 68.0, 18.0, Color::from_rgba(156, 36, 56, 242));
        draw_text("ECL x3", bx + 8.0, by + 13.0, 13.0, Color::from_rgba(255, 218, 128, 255));
        bx += 72.0;
    }
    if ascension.voeu_double_talismans {
        draw_rectangle(bx, by, 68.0, 18.0, Color::from_rgba(168, 118, 24, 242));
        draw_text("VOEU x2", bx + 6.0, by + 13.0, 13.0, Color::from_rgba(255, 242, 168, 255));
    }

    let mp = Vec2::from(mouse_position());
    let left_pressed = is_mouse_button_pressed(MouseButton::Left);
    let tile_h = (strip_h - 14.0).clamp(40.0, 56.0);
    let tile_w = (tile_h * 0.78).round();
    let gap = 10.0;
    let total_w = spells_tray_width(visible_slots, tile_w, gap);
    let start_x = sw - 16.0 - total_w;
    let ty = strip_y + (strip_h - tile_h) * 0.5 + 2.0;

    let mut tooltip = None;
    let mut cast_slot = None;
    for slot in 0..visible_slots {
        let tx = start_x + slot as f32 * (tile_w + gap);
        let rect = Rect::new(tx, ty, tile_w, tile_h);
        if let Some(&sp) = ascension.spells.get(slot) {
            let disabled = !interactive
                || ascension.level_won
                || ascension.pending_win_celebration
                || ascension.run_lost;
            let hov = !disabled && rect.contains(mp);
            let pop = ascension.spell_pops.get(slot).copied().unwrap_or(0.0);
            draw_spell_tile_25d(
                assets,
                rect,
                sp.rarity().color(),
                sp.index(),
                sp.effect_badge(),
                pop,
                hov,
                disabled,
            );
            if rect.contains(mp) && interactive {
                tooltip = Some((
                    tx + tile_w * 0.5,
                    ty,
                    sp.title().to_string(),
                    format!("Sort {} (Actif)", sp.rarity().label()),
                    format!("{}  {}", sp.description(), sp.detailed_tip()),
                    sp.accent(),
                ));
            }
            if hov && left_pressed {
                cast_slot = Some(slot);
            }
        } else {
            draw_rectangle(tx, ty, tile_w, tile_h, Color::from_rgba(22, 26, 48, 200));
            draw_rectangle_lines(tx, ty, tile_w, tile_h, 1.4, Color::from_rgba(104, 118, 178, 165));
            draw_text("?", tx + tile_w * 0.5 - 5.0, ty + tile_h * 0.5 + 6.0, 18.0, Color::from_rgba(116, 130, 184, 170));
        }
    }
    (tooltip, cast_slot)
}

/// Draws owned Spells in the Shop header strip with Sell buttons to free slots.
#[allow(clippy::too_many_arguments)]
fn draw_shop_spells_tray(
    assets: &TileAssets,
    ascension: &mut AscensionRun,
    sounds: &SoundBank,
    start_x: f32,
    start_y: f32,
    tile_w: f32,
    tile_h: f32,
    gap: f32,
    interactive: bool,
    flying_tokens: &mut Vec<FlyingToken>,
) -> (Option<(f32, f32, String, String, String, Color)>, bool) {
    let mut tooltip = None;
    let mut sold_any = false;
    let max_slots = ascension.max_spell_slots();
    let visible_slots = max_slots.max(ascension.spells.len());
    let sp_cap_fs = if tile_w < 46.0 { 12.0 } else { 15.0 };
    let sp_cap_y = start_y - if tile_w < 46.0 { 5.0 } else { 6.0 };
    let sp_cap_txt = if tile_w < 36.0 {
        format!("Sorts {}/{max_slots}", ascension.spells.len())
    } else {
        format!("Sorts ({}/{max_slots})", ascension.spells.len())
    };
    draw_text(
        &sp_cap_txt,
        start_x,
        sp_cap_y,
        sp_cap_fs,
        Color::from_rgba(196, 214, 255, 238),
    );
    let mp = Vec2::from(mouse_position());
    let left_pressed = is_mouse_button_pressed(MouseButton::Left);
    let mut sell_idx: Option<usize> = None;
    let sell_h = if tile_w < 38.0 { 20.0 } else { 22.0 };
    let sell_fs = if tile_w < 38.0 { 13.0 } else { 15.0 };
    let sell_ty = if tile_w < 38.0 { 14.0 } else { 16.0 };

    for slot in 0..visible_slots {
        let x = start_x + slot as f32 * (tile_w + gap);
        let rect = Rect::new(x, start_y, tile_w, tile_h);
        if let Some(&sp) = ascension.spells.get(slot) {
            let hov = interactive && rect.contains(mp);
            draw_spell_tile_25d(
                assets,
                rect,
                sp.rarity().color(),
                sp.index(),
                sp.effect_badge(),
                0.0,
                hov,
                false,
            );
            if hov {
                tooltip = Some((
                    x + tile_w * 0.5,
                    start_y + tile_h,
                    sp.title().to_string(),
                    format!("Sort {} (Revente: {} P)", sp.rarity().label(), sp.sell_value()),
                    format!("{}  {}", sp.description(), sp.detailed_tip()),
                    sp.accent(),
                ));
            }
            let s_val = sp.sell_value();
            let sb = Rect::new(x, start_y + tile_h + 4.0, tile_w, sell_h);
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
            let sd = measure_text(&sl, None, sell_fs as u16, 1.0);
            draw_text(&sl, sb.x + (sb.w - sd.width) * 0.5, sb.y + sell_ty, sell_fs, WHITE);
            if shov && left_pressed {
                sell_idx = Some(slot);
            }
        } else {
            draw_rectangle(x, start_y, tile_w, tile_h, Color::from_rgba(22, 26, 48, 205));
            draw_rectangle_lines(x, start_y, tile_w, tile_h, 1.4, Color::from_rgba(104, 118, 178, 165));
        }
    }

    if let Some(idx) = sell_idx {
        let sp = ascension.spells.remove(idx);
        let gain = sp.sell_value();
        ascension.coins += gain;
        sounds.play_shop_buy();
        FlyingToken::spawn_coins(
            flying_tokens,
            start_x + idx as f32 * (tile_w + gap) + tile_w * 0.5,
            start_y + tile_h * 0.5,
            150.0,
            44.0,
            (gain as usize).min(5),
        );
        sold_any = true;
    }

    (tooltip, sold_any)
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
        BossKind::DevoreurFamille => {
            let pulse = (t * 3.2).sin() * 0.5 + 0.5;
            draw_circle_lines(sw * 0.58, top_h + area_h * 0.5, 130.0 + pulse * 70.0, 3.0, Color::new(ac.r, ac.g, ac.b, 0.18));
            draw_circle_lines(sw * 0.58, top_h + area_h * 0.5, 220.0 - pulse * 35.0, 2.0, Color::new(ac.r, ac.g, ac.b, 0.12));
        }
    }
}

/// Exact rendered width of `draw_power_tray` for the given Talisman/Seal slot counts.
fn power_tray_width(max_tal: usize, max_seal: usize, tile_w: f32, gap: f32) -> f32 {
    let slots = max_tal + max_seal;
    slots as f32 * tile_w + slots.saturating_sub(1) as f32 * gap + 14.0
}

/// Exact rendered width of a horizontal Spell tray for the given slot count.
fn spells_tray_width(spell_slots: usize, tile_w: f32, gap: f32) -> f32 {
    spell_slots as f32 * tile_w + spell_slots.saturating_sub(1) as f32 * gap
}

/// Draws the illustrated 4..=5 Talisman + 2..=3 Seal Mahjong Power Tile tray with:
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
    silenced_count: usize,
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

    let max_tal = ascension.max_talisman_slots();
    let max_seal = ascension.max_seal_slots();
    let sell_bonus = ascension.sell_bonus();

    // Subtle ordering caption (shortened automatically when tile size is compact)
    let compact_tray = tile_w < 46.0;
    let cap_y = start_y - if compact_tray { 5.0 } else { 7.0 };
    let cap_fs = if compact_tray { 12.0 } else { 15.0 };
    let cap_col = if silenced_count > 0 {
        Color::from_rgba(255, 118, 108, 240)
    } else {
        Color::from_rgba(196, 224, 206, 225)
    };
    if compact_tray && allow_sell && silenced_count == 0 {
        draw_text("Talismans", start_x, cap_y, cap_fs, cap_col);
        draw_text(
            "Sceaux",
            start_x + max_tal as f32 * (tile_w + gap) + 10.0,
            cap_y,
            cap_fs,
            cap_col,
        );
    } else {
        let cap = if silenced_count > 0 {
            format!("{silenced_count} slot(s) GAUCHE bloques -> reordonnez !")
        } else if compact_tray {
            "Ordre G->D".to_string()
        } else if allow_sell {
            "Glissez pour reordonner (G->D) | Vendez ici".to_string()
        } else {
            "Ordre gauche -> droite (glisser pour reordonner)".to_string()
        };
        draw_text(&cap, start_x, cap_y, cap_fs, cap_col);
    }

    // 4..=5 Talisman slots
    let sell_h = if tile_w < 38.0 { 20.0 } else { 24.0 };
    let sell_fs = if tile_w < 38.0 { 13.0 } else { 16.0 };
    let sell_ty = if tile_w < 38.0 { 14.0 } else { 17.0 };
    let empty_fs = if tile_w < 38.0 { 15.0 } else { 19.0 };
    let mut sell_talisman_idx: Option<usize> = None;
    let mut tal_rects = [Rect::default(); 5];
    for slot in 0..max_tal {
        let x = start_x + slot as f32 * (tile_w + gap);
        let rect = Rect::new(x, start_y, tile_w, tile_h);
        tal_rects[slot] = rect;
        let pop = ascension.talisman_pops[slot];
        let slot_silenced = slot < silenced_count;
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
                slot_silenced,
            );
            if slot_silenced {
                draw_line(rect.x + 4.0, rect.y + 4.0, rect.x + rect.w - 4.0, rect.y + rect.h - 4.0, 3.0, Color::from_rgba(224, 52, 52, 235));
                draw_line(rect.x + rect.w - 4.0, rect.y + 4.0, rect.x + 4.0, rect.y + rect.h - 4.0, 3.0, Color::from_rgba(224, 52, 52, 235));
            }
            if hov && !left_down {
                let body = if slot_silenced {
                    "DESACTIVE par Sceau du Silence ! Glissez-le a DROITE pour l'activer.".to_string()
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
                let s_val = tal.sell_value(lvl) + sell_bonus;
                let sb = Rect::new(x, start_y + tile_h + 4.0, tile_w, sell_h);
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
                let sd = measure_text(&sl, None, sell_fs as u16, 1.0);
                draw_text(&sl, sb.x + (sb.w - sd.width) * 0.5, sb.y + sell_ty, sell_fs, WHITE);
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
            let el = format!("{}", slot + 1);
            let ed = measure_text(&el, None, empty_fs as u16, 1.0);
            draw_text(
                &el,
                x + (tile_w - ed.width) * 0.5,
                start_y + tile_h * 0.5 + empty_fs * 0.34,
                empty_fs,
                Color::from_rgba(108, 134, 118, 175),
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
    let div_x = start_x + max_tal as f32 * (tile_w + gap) + 3.0;
    draw_line(div_x, start_y + 4.0, div_x, start_y + tile_h - 4.0, 2.0, Color::from_rgba(164, 150, 118, 140));

    // 2..=3 Rule Seal slots
    let seal_x0 = div_x + 11.0;
    let mut sell_seal_idx: Option<usize> = None;
    let mut seal_rects = [Rect::default(); 3];
    for slot in 0..max_seal {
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
                let s_val = seal.sell_value() + sell_bonus;
                let sb = Rect::new(x, start_y + tile_h + 4.0, tile_w, sell_h);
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
                let sd = measure_text(&sl, None, sell_fs as u16, 1.0);
                draw_text(&sl, sb.x + (sb.w - sd.width) * 0.5, sb.y + sell_ty, sell_fs, WHITE);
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
            let sd = measure_text("S", None, empty_fs as u16, 1.0);
            draw_text(
                "S",
                x + (tile_w - sd.width) * 0.5,
                start_y + tile_h * 0.5 + empty_fs * 0.34,
                empty_fs,
                Color::from_rgba(168, 134, 178, 175),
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
            TriggerSource::Talisman(i) if i < 5 => tal_rects[i],
            TriggerSource::Seal(i) if i < 3 => seal_rects[i],
            TriggerSource::Triplet => Rect::new(seal_x0 + tile_w * 0.5, start_y + tile_h * 0.4, tile_w, 24.0),
            _ => continue,
        };
        let bd = measure_text(badge, None, 19, 1.0);
        let bw = bd.width + 14.0;
        let bx = anchor_rect.x + (anchor_rect.w - bw) * 0.5;
        let by = anchor_rect.y + anchor_rect.h + 4.0 + float_y;
        draw_rectangle(bx, by, bw, 26.0, Color::new(0.06, 0.08, 0.07, 0.92 * alpha));
        draw_rectangle_lines(bx, by, bw, 26.0, 1.8, Color::new(col.r, col.g, col.b, alpha));
        draw_text(badge, bx + 7.0, by + 19.0, 19.0, Color::new(col.r, col.g, col.b, alpha));
    }

    if let Some(idx) = sell_talisman_idx {
        // Strategic trade-in replacement if a new Talisman shop card is pending
        let replaced = if let Some(shop_idx) = ascension.pending_replace_shop_idx {
            if let Some(item) = ascension.shop_items.get(shop_idx).copied() {
                if let ShopOffer::Talisman(new_t, 1) = item.offer {
                    let (old_tal, old_lv) = ascension.talismans[idx];
                    let trade_in = old_tal.sell_value(old_lv) + sell_bonus;
                    if !item.sold && ascension.coins + trade_in >= item.price {
                        ascension.coins = ascension.coins + trade_in - item.price;
                        ascension.talismans[idx] = (new_t, 1);
                        ascension.talisman_pops[idx] = 1.0;
                        ascension.shop_items[shop_idx].sold = true;
                        ascension.pending_replace_shop_idx = None;
                        sounds.play_shop_buy();
                        sold_any = true;
                        true
                    } else {
                        false
                    }
                } else {
                    false
                }
            } else {
                false
            }
        } else {
            false
        };
        if !replaced {
            let (tal, lvl) = ascension.talismans.remove(idx);
            let gain = tal.sell_value(lvl) + sell_bonus;
            ascension.coins += gain;
            ascension.pending_replace_shop_idx = None;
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
        }
    } else if let Some(idx) = sell_seal_idx {
        let replaced = if let Some(shop_idx) = ascension.pending_replace_shop_idx {
            if let Some(item) = ascension.shop_items.get(shop_idx).copied() {
                if let ShopOffer::RuleSeal(new_s) = item.offer {
                    let old_seal = ascension.seals[idx];
                    let trade_in = old_seal.sell_value() + sell_bonus;
                    if !item.sold && ascension.coins + trade_in >= item.price {
                        ascension.coins = ascension.coins + trade_in - item.price;
                        ascension.seals[idx] = new_s;
                        ascension.seal_pops[idx] = 1.0;
                        ascension.shop_items[shop_idx].sold = true;
                        ascension.pending_replace_shop_idx = None;
                        sounds.play_shop_buy();
                        sold_any = true;
                        true
                    } else {
                        false
                    }
                } else {
                    false
                }
            } else {
                false
            }
        } else {
            false
        };
        if !replaced {
            let seal = ascension.seals.remove(idx);
            let gain = seal.sell_value() + sell_bonus;
            ascension.coins += gain;
            ascension.pending_replace_shop_idx = None;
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
    }

    (tooltip, sold_any)
}

/// Draws the personified Boss portrait panel on the left flank during Boss fights.
fn draw_boss_side_panel(
    assets: &TileAssets,
    boss: BossKind,
    ascension: &AscensionRun,
    meta: &MetaProgress,
    top_h: f32,
    bottom_h: f32,
    t_now: f32,
) {
    let sh = screen_height();
    let px = 14.0;
    let py = top_h + 10.0;
    let pw = 214.0;
    let ph = (sh - top_h - bottom_h - 20.0).max(340.0);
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
    let boss_id = MetaProgress::boss_id(boss);
    assets.draw_boss_emblem(boss_id, Rect::new(ex, ey, em_sz, em_sz), tint);
    let defeats = meta.boss_defeats(boss_id);
    let best_boss = meta.boss_best_score(boss_id);
    if defeats > 0 {
        draw_star_5(
            ex + em_sz - 6.0,
            ey + 10.0,
            12.0,
            5.4,
            Color::from_rgba(255, 220, 68, 255),
        );
    }

    draw_centered_wrapped_text(
        boss.persona_name(),
        px + pw * 0.5,
        py + 150.0,
        pw - 18.0,
        24.0,
        26.0,
        Color::from_rgba(255, 230, 152, 255),
    );
    draw_centered_wrapped_text(
        boss.persona_role(),
        px + pw * 0.5,
        py + 174.0,
        pw - 18.0,
        17.0,
        20.0,
        Color::from_rgba(232, 186, 174, 235),
    );
    if defeats > 0 {
        let rec_lbl = format!("Vaincu x{defeats} | Rec: {}", format_compact_score(best_boss));
        let mut rfs = 14.0f32;
        while rfs > 10.0 && measure_text(&rec_lbl, None, rfs as u16, 1.0).width > pw - 22.0 {
            rfs -= 1.0;
        }
        let rd = measure_text(&rec_lbl, None, rfs as u16, 1.0);
        draw_text(
            &rec_lbl,
            px + (pw - rd.width) * 0.5,
            py + 195.0,
            rfs,
            Color::from_rgba(255, 224, 112, 248),
        );
    }

    // Boss HP bar (drains as score approaches target)
    let hp_ratio = (1.0 - ascension.displayed_score as f32 / ascension.target.max(1) as f32).clamp(0.0, 1.0);
    let hp_y = py + if defeats > 0 { 214.0 } else { 202.0 };
    let hp_w = pw - 26.0;
    let hp_x = px + 13.0;
    draw_text("PV du Boss", hp_x, hp_y, 16.0, Color::from_rgba(242, 214, 208, 235));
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
    let hp_lbl = if ascension.boss_phase2_triggered {
        format!("P2! {hp_left} rest.")
    } else {
        format!("{hp_left} restants")
    };
    let hd = measure_text(&hp_lbl, None, 16, 1.0);
    draw_text(
        &hp_lbl,
        px + (pw - hd.width) * 0.5,
        hp_y + 38.0,
        16.0,
        if ascension.boss_phase2_triggered {
            Color::from_rgba(255, 118, 92, 255)
        } else {
            Color::from_rgba(255, 206, 142, 245)
        },
    );

    // Rule summary box
    let ry = hp_y + 48.0;
    draw_rectangle(px + 10.0, ry, pw - 20.0, 84.0, Color::from_rgba(40, 18, 20, 225));
    draw_rectangle_lines(px + 10.0, ry, pw - 20.0, 84.0, 1.2, Color::new(ac.r, ac.g, ac.b, 0.7));
    draw_centered_wrapped_text(
        &boss.description(),
        px + pw * 0.5,
        ry + 24.0,
        pw - 28.0,
        17.0,
        21.0,
        Color::from_rgba(255, 228, 212, 245),
    );

    // Reactive taunt bubble
    let by = ry + 94.0;
    let bh = (py + ph - by - 12.0).clamp(72.0, 155.0);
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
            pw - 28.0,
            16.0,
            20.0,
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

#[derive(Clone, Copy, Debug)]
struct LayoutProfile {
    portrait: bool,
    is_touch: bool,
    is_pwa: bool,
    phone_mode: bool,
}

impl LayoutProfile {
    fn detect(sw: f32, sh: f32, flags: u32) -> Self {
        let is_touch = (flags & 1) != 0;
        let is_mobile_ua = (flags & 2) != 0;
        let is_pwa = (flags & 4) != 0;
        let portrait = sh > sw * 1.05;
        let compact_w = sw < 920.0;
        let compact_h = sh < 500.0;
        let phone_mode =
            portrait || compact_w || compact_h || (is_mobile_ua && sw < 1060.0) || (is_touch && sh < 620.0);
        Self {
            portrait,
            is_touch,
            is_pwa,
            phone_mode,
        }
    }

    fn device_label(&self) -> &'static str {
        if self.phone_mode {
            if self.is_pwa && self.portrait {
                "Mobile Portrait (PWA)"
            } else if self.is_pwa {
                "Mobile Paysage (PWA)"
            } else if self.portrait {
                "Mobile Portrait"
            } else {
                "Mobile Paysage"
            }
        } else if self.is_touch && self.is_pwa {
            "Tablette / Tactile (PWA)"
        } else if self.is_touch {
            "Tactile / Hybride"
        } else if self.is_pwa {
            "Bureau / Chromebook (PWA)"
        } else {
            "Bureau / Chromebook"
        }
    }
}

const APP_VERSION: &str = "v0.27.0";

/// Draws a subtle version watermark along the bottom edge of every screen.
fn draw_version_watermark(sw: f32, sh: f32, state: GameState, layout: LayoutProfile) {
    let label = format!("Mahjatro {APP_VERSION}");
    let fs = if layout.phone_mode || sw < 920.0 {
        13.0
    } else {
        15.0
    };
    let dims = measure_text(&label, None, fs as u16, 1.0);
    let (x, y) = match state {
        GameState::Classic => {
            if layout.portrait {
                (sw - dims.width - 10.0, sh - 102.0 - 6.0)
            } else if layout.phone_mode || sw < 980.0 || sh < 480.0 {
                (sw - dims.width - 10.0, sh - 48.0 - 6.0)
            } else {
                (sw - dims.width - 12.0, sh - 7.0)
            }
        }
        GameState::Ascension => {
            if layout.portrait {
                (sw - dims.width - 10.0, sh - 90.0 - 68.0 - 6.0)
            } else if layout.phone_mode || sw < 1040.0 || sh < 520.0 {
                (sw - 98.0 - dims.width - 8.0, sh - 48.0 - 6.0)
            } else {
                (sw - dims.width - 12.0, sh - 7.0)
            }
        }
        GameState::Menu
        | GameState::ClassicSelect
        | GameState::AscensionSelect
        | GameState::Shop => (sw - dims.width - 10.0, sh - 6.0),
    };
    draw_text(&label, x + 1.0, y + 1.0, fs, Color::from_rgba(0, 0, 0, 78));
    draw_text(&label, x, y, fs, Color::from_rgba(232, 244, 236, 110));
}

#[macroquad::main(window_conf)]
async fn main() {
    let assets = TileAssets::load();
    let mut sounds = SoundBank::init().await;
    let loaded_save = save::load_state();
    let (mut settings, saved_sound, mut meta, migrated_from) = match loaded_save {
        Some(ls) => (ls.settings, ls.sound_enabled, ls.meta, ls.migrated_from),
        None => (VisualSettings::default(), true, MetaProgress::default(), None),
    };
    sounds.set_enabled(saved_sound);

    let seed = (macroquad::miniquad::date::now() * 1000.0) as u64 ^ 0x517C_C1B7_2722_0A95;
    let mut ui_rng = Rng::new(seed);

    let mut state = GameState::Menu;
    let mut modal = ActiveModal::None;
    let mut last_online_pill_visible: Option<bool> = None;
    let mut tutorial_step: usize = 0;
    let mut selected_info_suit: Option<Suit> = None;
    let mut selected_workshop_digit: Option<u8> = None;
    let mut selected_collection_item: Option<CollectionItem> = None;
    let mut collection_tab = CollectionTab::Talismans;
    let mut collection_page: usize = 0;
    let mut talisman_filter: Option<TalismanCategory> = None;
    let mut pending_unlock_recap: Vec<UnlockRecapItem> = Vec::new();
    let mut recap_active = false;
    let mut recap_index: usize = 0;
    let mut recap_anim_t: f32 = 0.0;
    let mut recap_grace: f32 = 0.0;
    let mut recap_after_exit: Option<GameState> = None;
    let mut unlock_banner: Option<(String, f32)> = migrated_from.map(|v| {
        (
            format!("Sauvegarde migree (v{v} -> v{}) : historique conserve !", save::CURRENT_SAVE_VERSION),
            4.5,
        )
    });
    let mut settings_save_feedback: Option<String> = None;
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
    let mut classic_replay_actions: Vec<mahjatro_core::ReplayAction> = Vec::new();
    let mut classic_last_action_secs: f32 = 0.0;
    let mut drag_talisman: Option<usize> = None;
    let mut drag_seal: Option<usize> = None;

    let mut view_zoom: f32 = 1.0;
    let mut view_pan: Vec2 = Vec2::ZERO;
    let mut pan_drag_prev: Option<Vec2> = None;
    let mut pinch_prev_dist: Option<f32> = None;
    let mut pinch_prev_mid: Option<Vec2> = None;
    let mut touch_gesture_cooldown: f32 = 0.0;
    let mut modal_grace: f32 = 0.0;

    let (mut board, mut classic_title) =
        new_classic_board_for_mode(selected_classic_mode, classic_board_seed);
    let mut ascension = AscensionRun::new(AscensionStarter::Equilibre, &mut ui_rng, &meta);
    let mut architect_board = ArchitectBoard::new(&ascension.bag, ui_rng.next_u64());
    let mut saved_run_summary: Option<save::SavedRunSummary> =
        save::load_active_run().map(|r| r.summary());
    let mut selected: Option<usize> = None;
    let mut selected_hand: Option<usize> = None;
    let mut hint_pair: Option<(usize, usize)> = None;
    let mut floating_texts: Vec<FloatingText> = Vec::new();
    let mut flying_tokens: Vec<FlyingToken> = Vec::new();
    let mut particles: Vec<Particle> = Vec::new();
    let mut shockwaves: Vec<Shockwave> = Vec::new();
    let mut screen_shake: f32 = 0.0;
    let mut score_climax: Option<ScoreClimaxEffect> = None;

    loop {
        let dt = get_frame_time().min(0.05);
        let sw = screen_width();
        let sh = screen_height();
        let layout = LayoutProfile::detect(sw, sh, save::device_info_flags());
        if touch_gesture_cooldown > 0.0 {
            touch_gesture_cooldown = (touch_gesture_cooldown - dt).max(0.0);
        }

        if modal_grace > 0.0 {
            modal_grace = (modal_grace - dt).max(0.0);
        }
        if recap_grace > 0.0 {
            recap_grace = (recap_grace - dt).max(0.0);
        }
        if recap_active && recap_anim_t < 1.0 {
            recap_anim_t = (recap_anim_t + dt * 3.8).min(1.0);
        }
        if let Some((_, ref mut life)) = unlock_banner {
            *life -= dt;
            if *life <= 0.0 {
                unlock_banner = None;
            }
        }
        if let Some(import_res) = save::poll_imported_save() {
            match import_res {
                Ok(loaded) => {
                    settings = loaded.settings;
                    sounds.set_enabled(loaded.sound_enabled);
                    meta = loaded.meta;
                    sounds.play_gong();
                    settings_save_feedback = Some("Sauvegarde importee avec succes !".to_string());
                    unlock_banner = Some(("Sauvegarde restauree !".to_string(), 3.8));
                }
                Err(err) => {
                    sounds.play_error();
                    settings_save_feedback = Some(err.to_string());
                }
            }
        }

        if let Some(cloud_meta) = save::poll_cloud_merge_save() {
            meta = save::merge_meta_progress(&meta, &cloud_meta);
            save::save_state(&settings, sounds.enabled, &meta);
            sounds.play_gong();
            unlock_banner = Some(("Sauvegarde Cloud fusionnee !".to_string(), 3.8));
        }

        // Camera Zoom & Pan active during board play (mouse wheel + middle drag + 2-finger touch pinch)
        if modal == ActiveModal::None && !recap_active && matches!(state, GameState::Classic | GameState::Ascension) {
            let active_touches = touches();
            if active_touches.len() >= 2 {
                let dpi = screen_dpi_scale().max(1.0);
                let p0 = active_touches[0].position / dpi;
                let p1 = active_touches[1].position / dpi;
                let dist = p0.distance(p1).max(1.0);
                let mid = (p0 + p1) * 0.5;
                if let (Some(prev_d), Some(prev_m)) = (pinch_prev_dist, pinch_prev_mid) {
                    let old_zoom = view_zoom;
                    let new_zoom = (old_zoom * (dist / prev_d)).clamp(0.45, 2.40);
                    let ratio = new_zoom / old_zoom;
                    let anchor = vec2(sw * 0.5, sh * 0.5);
                    view_pan = (mid - anchor) - (prev_m - anchor - view_pan) * ratio;
                    view_zoom = new_zoom;
                }
                pinch_prev_dist = Some(dist);
                pinch_prev_mid = Some(mid);
                touch_gesture_cooldown = 0.22;
            } else {
                pinch_prev_dist = None;
                pinch_prev_mid = None;
            }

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
            let (fire_win, fire_tier, fire_boss_p2) = ascension.update_animations(
                dt,
                settings.fast_scoring,
                &meta,
                &sounds,
                &mut particles,
            );
            if fire_boss_p2 {
                sounds.play_boss_phase2();
                screen_shake = screen_shake.max(0.95);
                shockwaves.push(Shockwave::new(
                    sw * 0.5,
                    sh * 0.46,
                    sw * 0.44,
                    Color::from_rgba(255, 76, 56, 255),
                ));
                floating_texts.push(FloatingText::new(
                    "PHASE 2 - BOSS EBRANLE !",
                    sw * 0.5,
                    sh * 0.28,
                    Color::from_rgba(255, 118, 86, 255),
                    34.0,
                ));
            }
            if let Some(tier) = fire_tier {
                if !fire_win {
                    trigger_score_climax(
                        tier,
                        sw,
                        sh,
                        &sounds,
                        &mut screen_shake,
                        &mut shockwaves,
                        &mut particles,
                        &mut floating_texts,
                        &mut score_climax,
                    );
                }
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
                let before_u = UnlockSnapshot::capture(&meta);
                meta.best_coins = meta.best_coins.max(ascension.coins);
                if let Some(boss) = ascension.boss {
                    meta.record_boss_defeat(boss, ascension.score);
                }
                if ascension.act == 4 && ascension.round_in_act == 3 && !ascension.endless_mode {
                    ascension.run_complete_modal = true;
                    meta.ascension_wins += 1;
                }
                collect_new_unlocks(&before_u, &meta, &mut pending_unlock_recap, &mut unlock_banner);
                save::save_state(&settings, sounds.enabled, &meta);
                saved_run_summary = persist_ascension_run(
                    save::SavedAscensionPhase::Playing,
                    &ascension,
                    &board,
                    &architect_board,
                );
                if ascension.run_complete_modal && !pending_unlock_recap.is_empty() && !recap_active {
                    recap_active = true;
                    recap_index = 0;
                    recap_anim_t = 0.0;
                    recap_grace = 0.55;
                    recap_after_exit = None;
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

        let input_blocked = modal != ActiveModal::None || recap_active;
        let show_online_pill = state == GameState::Menu && !input_blocked;
        if last_online_pill_visible != Some(show_online_pill) {
            save::set_online_pill_visible(show_online_pill);
            last_online_pill_visible = Some(show_online_pill);
        }
        let mut pending_tooltip: Option<(f32, f32, String, String, String, Color)> = None;

        match state {
            GameState::Menu => {
                // Animated Mahjong tile spirals gracefully following each other in the background
                {
                    let spiral_kinds = [
                        tiles::TileKind::Bamboo(1),
                        tiles::TileKind::Circle(5),
                        tiles::TileKind::Character(9),
                        tiles::TileKind::Dragon(tiles::DragonKind::Red),
                        tiles::TileKind::Wind(tiles::WindDir::East),
                        tiles::TileKind::Bamboo(7),
                        tiles::TileKind::Circle(2),
                        tiles::TileKind::Character(3),
                        tiles::TileKind::Dragon(tiles::DragonKind::Green),
                        tiles::TileKind::Wind(tiles::WindDir::West),
                        tiles::TileKind::Bamboo(4),
                        tiles::TileKind::Circle(8),
                        tiles::TileKind::Dragon(tiles::DragonKind::Blue),
                        tiles::TileKind::Season(1),
                    ];
                    let spiral_mats = [
                        TileMaterial::Normal,
                        TileMaterial::Gold,
                        TileMaterial::Normal,
                        TileMaterial::Jade,
                        TileMaterial::Normal,
                        TileMaterial::Glass,
                        TileMaterial::Normal,
                        TileMaterial::Prism,
                        TileMaterial::Normal,
                        TileMaterial::Bomb,
                    ];
                    let cx = sw * 0.5;
                    let cy = sh * 0.52;
                    let max_r = sw.hypot(sh) * 0.56;
                    let base_tw = (sw.min(sh) * 0.062).clamp(28.0, 48.0);
                    let arms = 2usize;
                    let per_arm = 11usize;
                    for arm in 0..arms {
                        let arm_offset = arm as f32 * std::f32::consts::PI;
                        for k in 0..per_arm {
                            // Continuous phase flowing outward along the spiral arm so tiles follow each other
                            let phase = ((t_now * 0.085) + (k as f32 / per_arm as f32)) % 1.0;
                            let r = max_r * (0.12 + 0.88 * phase);
                            let angle = arm_offset + phase * 8.2 - t_now * 0.22;
                            let px = cx + angle.cos() * r * 1.12;
                            let py = cy + angle.sin() * r * 0.78;
                            let scale = 0.55 + 0.60 * (phase * (1.0 - phase) * 4.0).sqrt();
                            let tw = base_tw * scale;
                            let th = tw * 1.28;
                            let rect = Rect::new(px - tw * 0.5, py - th * 0.5, tw, th);
                            let kind = spiral_kinds[(k + arm * 5) % spiral_kinds.len()];
                            let mat = spiral_mats[(k + arm * 3) % spiral_mats.len()];
                            draw_tile_25d(
                                &assets,
                                &settings,
                                kind,
                                mat,
                                false,
                                rect,
                                (tw * 0.12).clamp(2.5, 6.0),
                                true,
                                false,
                                false,
                                false,
                            );
                        }
                    }
                    // Subtle emerald veil so title and cards stay super crisp and readable
                    draw_rectangle(0.0, 0.0, sw, sh, Color::from_rgba(12, 34, 24, 152));
                }

                let (mx, my) = mouse_position();
                let stacked = layout.portrait || (sw < 740.0 && sh >= sw * 0.85);
                let compact_land = !stacked && sh < 480.0;

                let hero_y = if stacked {
                    (sh * 0.11).clamp(58.0, 96.0)
                } else if compact_land {
                    (sh * 0.16).clamp(48.0, 68.0)
                } else {
                    sh * 0.17
                };
                let title = "MAHJATRO";
                let title_fs = if stacked {
                    (sw * 0.14).clamp(44.0, 72.0)
                } else if compact_land {
                    (sh * 0.13).clamp(42.0, 56.0)
                } else {
                    (sh * 0.125).clamp(54.0, 96.0)
                };
                let t_dims = measure_text(title, None, title_fs as u16, 1.0);
                let tx = (sw - t_dims.width) * 0.5;
                draw_text(title, tx + 4.0, hero_y + 5.0, title_fs, Color::from_rgba(4, 14, 10, 200));
                draw_text(title, tx, hero_y, title_fs, Color::from_rgba(255, 218, 98, 255));

                let sub = if stacked {
                    "Mahjong Solitaire 2.5D - Roguelite"
                } else {
                    "Mahjong Solitaire 2.5D Zen  -  Edition Roguelite"
                };
                let sub_fs = if stacked { 19.0 } else if compact_land { 20.0 } else { 26.0 };
                draw_centered_wrapped_text(
                    sub,
                    sw * 0.5,
                    hero_y + if compact_land { 26.0 } else { 34.0 },
                    sw - 32.0,
                    sub_fs,
                    sub_fs + 4.0,
                    Color::from_rgba(218, 236, 224, 240),
                );

                // Mode Cards: stacked vertically on portrait/narrow, side-by-side otherwise
                let (c1, c2, card_y_end) = if stacked {
                    let card_w = (sw - 36.0).clamp(260.0, 500.0);
                    let avail_h = (sh - (hero_y + 58.0) - 182.0).max(160.0);
                    let card_gap = 16.0;
                    let card_h = ((avail_h - card_gap) * 0.5).clamp(115.0, 235.0);
                    let cx = (sw - card_w) * 0.5;
                    let cy1 = hero_y + 58.0;
                    let cy2 = cy1 + card_h + card_gap;
                    (
                        Rect::new(cx, cy1, card_w, card_h),
                        Rect::new(cx, cy2, card_w, card_h),
                        cy2 + card_h,
                    )
                } else {
                    let card_gap = if compact_land { 18.0 } else { 28.0 };
                    let card_w = ((sw - 64.0 - card_gap) * 0.5).min((sw * 0.36).clamp(320.0, 470.0));
                    let card_h = if compact_land {
                        (sh - (hero_y + 44.0) - 96.0).clamp(155.0, 198.0)
                    } else {
                        (sh * 0.38).clamp(245.0, 295.0)
                    };
                    let total_cw = card_w * 2.0 + card_gap;
                    let cx1 = (sw - total_cw) * 0.5;
                    let cx2 = cx1 + card_w + card_gap;
                    let cy = if compact_land {
                        hero_y + 44.0
                    } else {
                        (hero_y + 68.0).min(sh * 0.33)
                    };
                    (
                        Rect::new(cx1, cy, card_w, card_h),
                        Rect::new(cx2, cy, card_w, card_h),
                        cy + card_h,
                    )
                };

                let hov1 = !input_blocked && c1.contains(Vec2::new(mx, my));
                let hov2 = !input_blocked && c2.contains(Vec2::new(mx, my));
                let compact_card = c1.h < 210.0;

                // Classic Card
                draw_rectangle(c1.x + 6.0, c1.y + 7.0, c1.w, c1.h, Color::from_rgba(4, 12, 8, 155));
                draw_rectangle(c1.x, c1.y, c1.w, c1.h, if hov1 { Color::from_rgba(32, 74, 54, 252) } else { Color::from_rgba(22, 52, 38, 245) });
                draw_rectangle(c1.x, c1.y, c1.w, if compact_card { 7.0 } else { 10.0 }, Color::from_rgba(78, 218, 132, 255));
                draw_rectangle_lines(c1.x, c1.y, c1.w, c1.h, if hov1 { 3.5 } else { 2.0 }, if hov1 { Color::from_rgba(255, 224, 106, 255) } else { Color::from_rgba(148, 206, 168, 200) });
                draw_centered_wrapped_text("ZEN & PROGRESSION", c1.x + c1.w * 0.5, c1.y + if compact_card { 25.0 } else { 38.0 }, c1.w - 24.0, if compact_card { 14.0 } else { 18.0 }, 18.0, Color::from_rgba(154, 236, 186, 235));
                draw_centered_wrapped_text("Mode Classique", c1.x + c1.w * 0.5, c1.y + if compact_card { 54.0 } else { 78.0 }, c1.w - 24.0, if compact_card { 26.0 } else { 34.0 }, 34.0, Color::from_rgba(255, 242, 196, 255));
                draw_centered_wrapped_text(
                    "Parcours infini, Defi du Jour et 12 formes solvables avec chronometre et records.",
                    c1.x + c1.w * 0.5,
                    c1.y + if compact_card { 78.0 } else { 122.0 },
                    c1.w - 28.0,
                    if compact_card { 15.0 } else { 20.0 },
                    if compact_card { 18.0 } else { 25.0 },
                    Color::from_rgba(218, 236, 224, 240),
                );
                let pill_h = if compact_card { 34.0 } else { 44.0 };
                let pill_y = c1.y + c1.h - pill_h - if compact_card { 10.0 } else { 18.0 };
                draw_rectangle(c1.x + 14.0, pill_y, c1.w - 28.0, pill_h, Color::from_rgba(14, 34, 26, 210));
                draw_centered_wrapped_text(
                    &format!(
                        "Niv. {}  |  {} vict.  |  {} * Puriste",
                        meta.classic_journey_level, meta.classic_wins, meta.classic_purist_stars
                    ),
                    c1.x + c1.w * 0.5,
                    pill_y + pill_h * 0.65,
                    c1.w - 36.0,
                    if compact_card { 16.0 } else { 19.0 },
                    20.0,
                    Color::from_rgba(132, 238, 174, 245),
                );

                // Ascension Card
                draw_rectangle(c2.x + 6.0, c2.y + 7.0, c2.w, c2.h, Color::from_rgba(4, 12, 8, 155));
                draw_rectangle(c2.x, c2.y, c2.w, c2.h, if hov2 { Color::from_rgba(88, 36, 36, 252) } else { Color::from_rgba(58, 26, 26, 245) });
                draw_rectangle(c2.x, c2.y, c2.w, if compact_card { 7.0 } else { 10.0 }, Color::from_rgba(238, 128, 72, 255));
                draw_rectangle_lines(c2.x, c2.y, c2.w, c2.h, if hov2 { 3.5 } else { 2.0 }, if hov2 { Color::from_rgba(255, 224, 106, 255) } else { Color::from_rgba(224, 158, 134, 200) });
                draw_centered_wrapped_text("ROGUELITE & COMBOS", c2.x + c2.w * 0.5, c2.y + if compact_card { 25.0 } else { 38.0 }, c2.w - 24.0, if compact_card { 14.0 } else { 18.0 }, 18.0, Color::from_rgba(255, 198, 156, 235));
                draw_centered_wrapped_text("Mode Ascension", c2.x + c2.w * 0.5, c2.y + if compact_card { 54.0 } else { 78.0 }, c2.w - 24.0, if compact_card { 26.0 } else { 34.0 }, 34.0, Color::from_rgba(255, 242, 196, 255));
                draw_centered_wrapped_text(
                    "6 starters, 34 Talismans, 14 Sceaux, 12 Sorts, 6 Effets et 6 Boss.",
                    c2.x + c2.w * 0.5,
                    c2.y + if compact_card { 84.0 } else { 122.0 },
                    c2.w - 28.0,
                    if compact_card { 16.0 } else { 20.0 },
                    if compact_card { 19.0 } else { 25.0 },
                    Color::from_rgba(242, 226, 220, 240),
                );
                let pill_y2 = c2.y + c2.h - pill_h - if compact_card { 10.0 } else { 18.0 };
                draw_rectangle(c2.x + 14.0, pill_y2, c2.w - 28.0, pill_h, Color::from_rgba(34, 14, 16, 210));
                let asc_pill_txt = if let Some(ref sum) = saved_run_summary {
                    let inf_tag = if sum.endless_mode { "INF " } else { "" };
                    let phase_tag = if sum.phase == save::SavedAscensionPhase::Shop {
                        " (Boutique)"
                    } else {
                        ""
                    };
                    format!(
                        "En cours : {inf_tag}A{} M{}/3{phase_tag}",
                        sum.act, sum.round_in_act
                    )
                } else {
                    format!(
                        "Acte max {}  |  {} vict.  |  Codex {}/{}",
                        meta.best_act,
                        meta.ascension_wins,
                        meta.total_codex_seen(),
                        MetaProgress::total_codex_count()
                    )
                };
                draw_centered_wrapped_text(
                    &asc_pill_txt,
                    c2.x + c2.w * 0.5,
                    pill_y2 + pill_h * 0.65,
                    c2.w - 36.0,
                    if compact_card { 16.0 } else { 19.0 },
                    20.0,
                    if saved_run_summary.is_some() {
                        Color::from_rgba(136, 244, 178, 250)
                    } else {
                        Color::from_rgba(255, 208, 118, 245)
                    },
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

                // Utility bar: 2x2 grid on portrait/narrow, 1x4 row otherwise
                let (util_rects, _) = if stacked {
                    let g = 12.0;
                    let w = ((c1.w - g) * 0.5).clamp(120.0, 240.0);
                    let h = 48.0;
                    let x0 = (sw - (w * 2.0 + g)) * 0.5;
                    let y0 = (card_y_end + 22.0).min(sh - 154.0);
                    (
                        [
                            Rect::new(x0, y0, w, h),
                            Rect::new(x0 + w + g, y0, w, h),
                            Rect::new(x0, y0 + h + g, w, h),
                            Rect::new(x0 + w + g, y0 + h + g, w, h),
                        ],
                        true,
                    )
                } else {
                    let total_cw = c2.x + c2.w - c1.x;
                    let g = 12.0;
                    let w = ((total_cw - g * 3.0) / 4.0)
                        .clamp(96.0, 220.0)
                        .min(((sw - 24.0 - g * 3.0) / 4.0).max(64.0));
                    let h = if compact_land { 42.0 } else { 50.0 };
                    let total_uw = w * 4.0 + g * 3.0;
                    let x0 = (sw - total_uw) * 0.5;
                    let y0 = (card_y_end + if compact_land { 14.0 } else { 28.0 }).min(sh - h - 38.0);
                    (
                        [
                            Rect::new(x0, y0, w, h),
                            Rect::new(x0 + w + g, y0, w, h),
                            Rect::new(x0 + (w + g) * 2.0, y0, w, h),
                            Rect::new(x0 + (w + g) * 3.0, y0, w, h),
                        ],
                        false,
                    )
                };

                let info_btn = Button::new(util_rects[0], "Familles", Color::from_rgba(44, 86, 108, 255));
                let coll_btn = Button::new(
                    util_rects[1],
                    format!("Codex ({}/{})", meta.total_codex_seen(), MetaProgress::total_codex_count()),
                    Color::from_rgba(112, 62, 134, 255),
                );
                let set_btn = Button::new(util_rects[2], "Parametres", Color::from_rgba(88, 78, 54, 255));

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

                draw_radio_button(util_rects[3], &mut sounds, !input_blocked);

                let footer = if stacked {
                    format!(
                        "Save v{} | {} Unlock | {}",
                        save::CURRENT_SAVE_VERSION,
                        UnlockCondition::all().len(),
                        layout.device_label()
                    )
                } else {
                    format!(
                        "Sauvegarde locale v{}  |  {} Defis Unlock  |  {}",
                        save::CURRENT_SAVE_VERSION,
                        UnlockCondition::all().len(),
                        layout.device_label()
                    )
                };
                draw_centered_wrapped_text(
                    &footer,
                    sw * 0.5,
                    sh - 24.0,
                    sw - 24.0,
                    if stacked { 14.0 } else { 18.0 },
                    20.0,
                    Color::from_rgba(196, 218, 202, 220),
                );
            }

            GameState::ClassicSelect => {
                let compact_cs = layout.phone_mode || sw < 920.0 || sh < 480.0;
                let portrait_cs = layout.portrait;
                let margin_x = if compact_cs { 14.0 } else { 48.0 };
                let top_h = if portrait_cs { 72.0 } else if compact_cs { 56.0 } else { 74.0 };
                draw_top_bar_bg(sw, top_h);
                draw_text(
                    if portrait_cs {
                        "Mode Classique"
                    } else {
                        "Mode Classique - Choisissez votre chemin"
                    },
                    margin_x,
                    if compact_cs && !portrait_cs { 25.0 } else { 32.0 },
                    if compact_cs { 21.0 } else { 28.0 },
                    Color::from_rgba(255, 222, 108, 255),
                );
                let unlocked_presets_cnt = ClassicBoardPreset::all()
                    .iter()
                    .filter(|p| meta.classic_wins >= p.required_wins())
                    .count();
                draw_text(
                    &if portrait_cs {
                        format!(
                            "V: {} | *: {} | Serie: {}j | {}/12",
                            meta.classic_wins, meta.classic_purist_stars, meta.daily_streak, unlocked_presets_cnt
                        )
                    } else {
                        format!(
                            "Vict.: {}  |  Etoiles Puriste: {} *  |  Serie: {} j  |  Plateaux: {}/12",
                            meta.classic_wins, meta.classic_purist_stars, meta.daily_streak, unlocked_presets_cnt
                        )
                    },
                    margin_x,
                    if compact_cs && !portrait_cs { 46.0 } else { 58.0 },
                    if compact_cs { 15.0 } else { 19.0 },
                    Color::from_rgba(214, 236, 220, 245),
                );

                // Top-right progress bar up to 15 wins
                if !portrait_cs {
                    let mb_w = if compact_cs { 160.0 } else { 252.0 };
                    let mb_x = sw - mb_w - margin_x;
                    let mb_y = if compact_cs { 12.0 } else { 20.0 };
                    let mb_h = if compact_cs { 14.0 } else { 18.0 };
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
                        &format!("Palier: {}/15", meta.classic_wins.min(15)),
                        mb_x + if compact_cs { 30.0 } else { 56.0 },
                        mb_y + if compact_cs { 30.0 } else { 40.0 },
                        if compact_cs { 14.0 } else { 18.0 },
                        Color::from_rgba(255, 226, 124, 245),
                    );
                }

                // 3 unmistakable Path Tabs
                let tab_y = top_h + if compact_cs { 8.0 } else { 14.0 };
                let tab_h = if compact_cs { 40.0 } else { 56.0 };
                let tab_gap = if compact_cs { 8.0 } else { 16.0 };
                let tab_w = (sw - margin_x * 2.0 - tab_gap * 2.0) / 3.0;
                let tabs_info = if portrait_cs || sw < 760.0 {
                    [
                        (ClassicSelectTab::Journey, "1. Parcours", Color::from_rgba(44, 134, 82, 255)),
                        (ClassicSelectTab::Daily, "2. Jour", Color::from_rgba(122, 66, 158, 255)),
                        (ClassicSelectTab::Presets, "3. Plateaux", Color::from_rgba(54, 102, 136, 255)),
                    ]
                } else {
                    [
                        (ClassicSelectTab::Journey, "1. Parcours Infini", Color::from_rgba(44, 134, 82, 255)),
                        (ClassicSelectTab::Daily, "2. Defi du Jour", Color::from_rgba(122, 66, 158, 255)),
                        (ClassicSelectTab::Presets, "3. Plateaux Libres (12)", Color::from_rgba(54, 102, 136, 255)),
                    ]
                };
                let (mx, my) = mouse_position();
                for (i, (t_kind, t_lbl, t_col)) in tabs_info.iter().enumerate() {
                    let rect = Rect::new(margin_x + i as f32 * (tab_w + tab_gap), tab_y, tab_w, tab_h);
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
                        if active { 3.0 } else { 1.6 },
                        if active { Color::from_rgba(255, 224, 106, 255) } else { Color::from_rgba(136, 158, 142, 180) },
                    );
                    let t_fs = if compact_cs { 16.0 } else { 24.0 };
                    let ld = measure_text(t_lbl, None, t_fs as u16, 1.0);
                    draw_text(
                        t_lbl,
                        rect.x + (rect.w - ld.width) * 0.5,
                        rect.y + tab_h * 0.65,
                        t_fs,
                        if active { WHITE } else { Color::from_rgba(208, 226, 214, 235) },
                    );
                    if hov && is_mouse_button_pressed(MouseButton::Left) {
                        sounds.play_ui_click();
                        classic_select_tab = *t_kind;
                    }
                }

                let body_top = tab_y + tab_h + if compact_cs { 10.0 } else { 18.0 };
                let body_h = (sh - body_top - if compact_cs { 54.0 } else { 78.0 }).max(180.0);

                match classic_select_tab {
                    ClassicSelectTab::Journey => {
                        let (j_play, j_stones, _jt, j_name) =
                            classic_journey_config(meta.classic_journey_level);
                        let card_h = if portrait_cs { 200.0 } else if compact_cs { 108.0 } else { 168.0 };
                        draw_rectangle(margin_x, body_top, sw - margin_x * 2.0, card_h, Color::from_rgba(20, 52, 40, 246));
                        draw_rectangle(margin_x, body_top, 8.0, card_h, Color::from_rgba(88, 226, 138, 255));
                        draw_rectangle_lines(margin_x, body_top, sw - margin_x * 2.0, card_h, 2.2, Color::from_rgba(222, 198, 106, 235));
                        let text_x = margin_x + 20.0;
                        draw_text(
                            &format!("NIVEAU {} - {}", meta.classic_journey_level, j_name),
                            text_x,
                            body_top + if compact_cs { 30.0 } else { 42.0 },
                            if portrait_cs { 22.0 } else if compact_cs { 21.0 } else { 29.0 },
                            Color::from_rgba(255, 228, 118, 255),
                        );
                        draw_text(
                            &format!(
                                "{} tuiles | {} beton | 2 melanges max",
                                j_play.len(),
                                j_stones.len()
                            ),
                            text_x,
                            body_top + if portrait_cs { 62.0 } else if compact_cs { 58.0 } else { 84.0 },
                            if compact_cs { 16.0 } else { 21.0 },
                            Color::from_rgba(222, 240, 228, 245),
                        );
                        draw_text(
                            &format!(
                                "Record : {} | 0 mel.+ind. = Etoile *",
                                format_duration(meta.classic_journey_best_secs)
                            ),
                            text_x,
                            body_top + if portrait_cs { 92.0 } else if compact_cs { 84.0 } else { 124.0 },
                            if compact_cs { 15.0 } else { 20.0 },
                            Color::from_rgba(154, 240, 192, 240),
                        );
                        let jb_rect = if portrait_cs {
                            Rect::new(margin_x + 18.0, body_top + card_h - 68.0, sw - margin_x * 2.0 - 36.0, 50.0)
                        } else if compact_cs {
                            Rect::new(sw - margin_x - 188.0, body_top + 28.0, 170.0, 52.0)
                        } else {
                            Rect::new(sw - 294.0, body_top + 44.0, 220.0, 64.0)
                        };
                        let mut b_journey = Button::new(
                            jb_rect,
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

                        // Visual Roadmap below (5 nodes on portrait, 10 on landscape/desktop)
                        let map_y = body_top + card_h + if compact_cs { 10.0 } else { 26.0 };
                        let map_h = (body_h - card_h - if compact_cs { 10.0 } else { 26.0 }).max(100.0);
                        draw_rectangle(margin_x, map_y, sw - margin_x * 2.0, map_h, Color::from_rgba(14, 30, 24, 232));
                        draw_rectangle_lines(margin_x, map_y, sw - margin_x * 2.0, map_h, 1.8, Color::from_rgba(132, 162, 144, 175));
                        draw_text(
                            if portrait_cs {
                                "Feuille de route (etapes)"
                            } else {
                                "Feuille de route du Parcours (cliquez une etape debloquee pour la jouer)"
                            },
                            margin_x + 16.0,
                            map_y + if compact_cs { 22.0 } else { 32.0 },
                            if compact_cs { 15.0 } else { 22.0 },
                            Color::from_rgba(255, 224, 128, 245),
                        );

                        let node_count = if portrait_cs { 5usize } else { 10usize };
                        let start_lv = meta
                            .classic_journey_level
                            .saturating_sub(if portrait_cs { 1 } else { 3 })
                            .max(1);
                        let path_left = margin_x + if portrait_cs { 32.0 } else { 38.0 };
                        let path_right = sw - margin_x - if portrait_cs { 32.0 } else { 38.0 };
                        let path_cy = map_y + map_h * 0.56;
                        let step_x = (path_right - path_left) / (node_count - 1).max(1) as f32;
                        draw_line(path_left, path_cy, path_right, path_cy, 4.0, Color::from_rgba(88, 122, 102, 220));

                        for i in 0..node_count {
                            let lv = start_lv + i;
                            let nx = path_left + i as f32 * step_x;
                            let done = lv < meta.classic_journey_level;
                            let current = lv == meta.classic_journey_level;
                            let is_milestone = lv.is_multiple_of(5);
                            let radius = if compact_cs && !portrait_cs {
                                if current { 20.0 } else { 16.0 }
                            } else if current {
                                28.0
                            } else if is_milestone {
                                24.0
                            } else {
                                21.0
                            };
                            let (_, stones, _, lname) = classic_journey_config(lv);
                            let hov = !input_blocked
                                && lv <= meta.classic_journey_level
                                && Vec2::new(mx, my).distance(Vec2::new(nx, path_cy)) <= radius + 8.0;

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
                            let n_fs = if compact_cs && !portrait_cs { 16.0 } else { 21.0 };
                            let nd = measure_text(&num, None, n_fs as u16, 1.0);
                            draw_text(
                                &num,
                                nx - nd.width * 0.5,
                                path_cy + 6.0,
                                n_fs,
                                if current { Color::from_rgba(20, 22, 16, 255) } else { WHITE },
                            );
                            let ly = if i % 2 == 0 {
                                path_cy - radius - if compact_cs && !portrait_cs { 10.0 } else { 18.0 }
                            } else {
                                path_cy + radius + if compact_cs && !portrait_cs { 14.0 } else { 22.0 }
                            };
                            let short_lbl = if !stones.is_empty() {
                                format!("{lname} ({}p)", stones.len())
                            } else {
                                lname.to_string()
                            };
                            draw_centered_wrapped_text(
                                &short_lbl,
                                nx,
                                ly,
                                if compact_cs { 84.0 } else { 130.0 },
                                if compact_cs { 12.0 } else { 15.0 },
                                if compact_cs { 14.0 } else { 18.0 },
                                if lv <= meta.classic_journey_level { WHITE } else { GRAY },
                            );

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
                        let dw = (sw - margin_x * 2.0).min(860.0);
                        let dh = (body_h * if compact_cs { 0.94 } else { 0.80 }).clamp(176.0, 360.0);
                        let dx = (sw - dw) * 0.5;
                        let dy = body_top + (body_h - dh) * 0.5;
                        draw_rectangle(dx, dy, dw, dh, Color::from_rgba(42, 28, 54, 248));
                        draw_rectangle(dx, dy, dw, 8.0, Color::from_rgba(218, 152, 255, 255));
                        draw_rectangle_lines(dx, dy, dw, dh, 2.8, Color::from_rgba(226, 188, 252, 240));
                        draw_centered_wrapped_text("DEFI DU JOUR", dx + dw * 0.5, dy + if compact_cs && !portrait_cs { 32.0 } else { 52.0 }, dw - 32.0, if compact_cs { 26.0 } else { 36.0 }, 38.0, Color::from_rgba(244, 206, 255, 255));
                        draw_centered_wrapped_text(
                            "Une grille unique identique pour tous aujourd'hui.",
                            dx + dw * 0.5,
                            dy + if compact_cs && !portrait_cs { 58.0 } else { 96.0 },
                            dw - 32.0,
                            if compact_cs { 17.0 } else { 22.0 },
                            24.0,
                            Color::from_rgba(232, 224, 242, 240),
                        );
                        draw_centered_wrapped_text(
                            &format!(
                                "Serie : {} j  |  Record : {}",
                                meta.daily_streak,
                                format_duration(meta.daily_best_secs)
                            ),
                            dx + dw * 0.5,
                            dy + if compact_cs && !portrait_cs { 86.0 } else { 142.0 },
                            dw - 32.0,
                            if compact_cs { 19.0 } else { 24.0 },
                            26.0,
                            Color::from_rgba(255, 224, 118, 255),
                        );
                        draw_centered_wrapped_text(
                            if daily_done {
                                "Defi complete ! Rejouez pour battre votre record."
                            } else {
                                "Terminez avec 2 melanges max pour garder votre serie."
                            },
                            dx + dw * 0.5,
                            dy + if compact_cs && !portrait_cs { 112.0 } else { 188.0 },
                            dw - 40.0,
                            if compact_cs { 15.0 } else { 20.0 },
                            22.0,
                            if daily_done { Color::from_rgba(148, 242, 188, 245) } else { Color::from_rgba(236, 228, 242, 240) },
                        );
                        let bdw = (dw - 40.0).min(260.0);
                        let bdh = if compact_cs && !portrait_cs { 40.0 } else { 54.0 };
                        let mut b_daily = Button::new(
                            Rect::new(dx + (dw - bdw) * 0.5, dy + dh - bdh - 16.0, bdw, bdh),
                            if daily_done { "Rejouer le Defi" } else { "Lancer le Defi" },
                            Color::from_rgba(128, 66, 168, 255),
                        );
                        b_daily.enabled = !input_blocked;
                        if b_daily.draw_and_check() {
                            sounds.play_shuffle();
                            selected_classic_mode = ClassicModeKind::Daily(today);
                            classic_board_seed = today;
                            let (nb, nt) = new_classic_board_for_mode(selected_classic_mode, classic_board_seed);
                            classic_replay_actions.clear();
                            classic_last_action_secs = 0.0;
                            if let Ok(mj) = serde_json::to_string(&mahjatro_core::GameMode::ClassicDaily { day_index: today }) {
                                save::notify_online_run_start(&mj);
                            }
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
                        let gap = if compact_cs { 8.0 } else { 16.0 };
                        let cols = if portrait_cs { 2usize } else { 3usize };
                        let rows = 6 / cols;
                        let card_w = (sw - margin_x * 2.0 - gap * (cols - 1) as f32) / cols as f32;
                        let pager_h = if compact_cs { 38.0 } else { 48.0 };
                        let card_h = ((body_h - pager_h - gap * (rows - 1) as f32) / rows as f32).clamp(78.0, 180.0);
                        let start_x = margin_x;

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
                            draw_rectangle(rect.x, rect.y, 7.0, rect.h, accent);
                            draw_rectangle_lines(
                                rect.x,
                                rect.y,
                                rect.w,
                                rect.h,
                                if hov { 3.0 } else { 1.6 },
                                if hov {
                                    Color::from_rgba(255, 218, 92, 255)
                                } else if unlocked {
                                    Color::from_rgba(176, 166, 132, 195)
                                } else {
                                    Color::from_rgba(90, 94, 92, 175)
                                },
                            );

                            let tight_card = card_h < 115.0;
                            if unlocked {
                                let wins = meta.classic_preset_wins[preset.index()];
                                let best_s = meta.classic_preset_best_secs[preset.index()];
                                draw_text(
                                    &format!("{} ({})", preset.title(), preset.tile_count()),
                                    rect.x + 13.0,
                                    rect.y + if tight_card { 22.0 } else { 32.0 },
                                    if tight_card { 15.0 } else if portrait_cs { 17.0 } else { 22.0 },
                                    Color::from_rgba(255, 244, 214, 255),
                                );
                                draw_text(
                                    preset.size_tag(),
                                    rect.x + 13.0,
                                    rect.y + if tight_card { 40.0 } else { 56.0 },
                                    if tight_card { 13.0 } else { 17.0 },
                                    accent,
                                );
                                if !tight_card {
                                    draw_wrapped_text(
                                        preset.description(),
                                        rect.x + 13.0,
                                        rect.y + 80.0,
                                        rect.w - 22.0,
                                        if portrait_cs { 14.0 } else { 18.0 },
                                        if portrait_cs { 17.0 } else { 21.0 },
                                        Color::from_rgba(218, 232, 222, 238),
                                    );
                                }
                                let f_h = if tight_card { 22.0 } else { 28.0 };
                                draw_rectangle(rect.x + 10.0, rect.y + rect.h - f_h - 6.0, rect.w - 18.0, f_h, Color::from_rgba(12, 28, 22, 210));
                                draw_text(
                                    &format!("V:{wins} | {}", format_duration(best_s)),
                                    rect.x + 16.0,
                                    rect.y + rect.h - 12.0,
                                    if tight_card { 13.0 } else { 16.0 },
                                    Color::from_rgba(255, 224, 118, 245),
                                );
                                if hov && is_mouse_button_pressed(MouseButton::Left) {
                                    sounds.play_shuffle();
                                    selected_classic_mode = ClassicModeKind::Preset(preset);
                                    settings.large_classic_board = preset == ClassicBoardPreset::PetitJardin;
                                    classic_board_seed = ui_rng.next_u64();
                                    let (nb, nt) = new_classic_board_for_mode(selected_classic_mode, classic_board_seed);
                                    classic_replay_actions.clear();
                                    classic_last_action_secs = 0.0;
                                    if let Ok(mj) = serde_json::to_string(&mahjatro_core::GameMode::ClassicPreset { preset_id: preset.index() as u8 }) {
                                        save::notify_online_run_start(&mj);
                                    }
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
                                    &format!("??? ({} t.)", preset.tile_count()),
                                    rect.x + 13.0,
                                    rect.y + if tight_card { 28.0 } else { 40.0 },
                                    if tight_card { 16.0 } else { 21.0 },
                                    Color::from_rgba(136, 144, 140, 225),
                                );
                                draw_text(
                                    &format!("{} vict. req.", preset.required_wins()),
                                    rect.x + 13.0,
                                    rect.y + if tight_card { 52.0 } else { 78.0 },
                                    if tight_card { 14.0 } else { 18.0 },
                                    Color::from_rgba(232, 168, 114, 245),
                                );
                            }
                        }

                        // Page switcher
                        let py_ctl = body_top + rows as f32 * (card_h + gap) + 2.0;
                        let pbtn_w = if compact_cs { 104.0 } else { 130.0 };
                        let mut b_prev = Button::new(
                            Rect::new(sw * 0.5 - pbtn_w - 42.0, py_ctl, pbtn_w, 34.0),
                            "< Page 1",
                            Color::from_rgba(44, 82, 98, 255),
                        );
                        let mut b_next = Button::new(
                            Rect::new(sw * 0.5 + 42.0, py_ctl, pbtn_w, 34.0),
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
                        let pd = measure_text(&pg_lbl, None, 20, 1.0);
                        draw_text(&pg_lbl, sw * 0.5 - pd.width * 0.5, py_ctl + 24.0, 20.0, Color::from_rgba(255, 224, 128, 245));
                    }
                }

                let bh = if compact_cs { 38.0 } else { 46.0 };
                let bw = if compact_cs { 200.0 } else { 280.0 };
                let back_btn = Button::new(
                    Rect::new(sw * 0.5 - bw * 0.5, sh - bh - 8.0, bw, bh),
                    "Retour au Menu",
                    Color::from_rgba(104, 52, 52, 255),
                );
                if back_btn.draw_and_check() && !input_blocked {
                    sounds.play_ui_click();
                    state = GameState::Menu;
                }
            }

            GameState::AscensionSelect => {
                let compact_as = layout.phone_mode || sw < 920.0 || sh < 500.0;
                let portrait_as = layout.portrait;
                let top_h = if portrait_as { 66.0 } else if compact_as { 54.0 } else { 84.0 };
                draw_top_bar_bg(sw, top_h);
                draw_text(
                    if compact_as {
                        "Ascension - 6 Sets"
                    } else {
                        "Mode Ascension - 6 Sets de depart"
                    },
                    if compact_as { 14.0 } else { 24.0 },
                    if compact_as && !portrait_as { 24.0 } else { 32.0 },
                    if compact_as { 21.0 } else { 29.0 },
                    Color::from_rgba(255, 220, 108, 255),
                );
                let cw = if compact_as { 142.0 } else { 192.0 };
                let ch = if compact_as { 34.0 } else { 44.0 };
                let prog_txt = if compact_as {
                    format!(
                        "Acte {} | Vict: {} | Boss: {}/6",
                        meta.best_act,
                        meta.ascension_wins,
                        meta.unique_bosses_defeated()
                    )
                } else {
                    format!(
                        "Objectif: Vaincre le Boss Final (Acte 4) puis Infini  |  Acte max: {}  |  Vict.: {}  |  Boss: {}/6",
                        meta.best_act,
                        meta.ascension_wins,
                        meta.unique_bosses_defeated()
                    )
                };
                let prog_x = if compact_as { 14.0 } else { 24.0 };
                let prog_max_w = (sw - cw - prog_x - if compact_as { 20.0 } else { 36.0 }).max(100.0);
                let mut prog_fs = if compact_as { 15.0f32 } else { 20.0f32 };
                while prog_fs > 11.0
                    && measure_text(&prog_txt, None, prog_fs as u16, 1.0).width > prog_max_w
                {
                    prog_fs -= 1.0;
                }
                draw_text(
                    &prog_txt,
                    prog_x,
                    if compact_as && !portrait_as { 44.0 } else { 56.0 },
                    prog_fs,
                    Color::from_rgba(214, 236, 220, 245),
                );
                let b_asc_coll = Button::new(
                    Rect::new(sw - cw - if compact_as { 12.0 } else { 24.0 }, (top_h - ch) * 0.5, cw, ch),
                    format!("Codex ({}/{})", meta.total_codex_seen(), MetaProgress::total_codex_count()),
                    Color::from_rgba(112, 62, 134, 255),
                );
                if b_asc_coll.draw_and_check() && !input_blocked {
                    sounds.play_ui_click();
                    selected_collection_item = None;
                    modal = ActiveModal::Collection;
                }

                let starters = AscensionStarter::all();
                let cols = if portrait_as { 2usize } else { 4usize };
                let rows = starters.len().div_ceil(cols);
                let margin_x = if compact_as { 14.0 } else { 48.0 };
                let gap_x = if compact_as { 10.0 } else { 18.0 };
                let gap_y = if compact_as { 8.0 } else { 16.0 };
                let banner_x = margin_x;
                let banner_w = sw - margin_x * 2.0;

                let mut want_resume = false;
                let start_y = if let Some(ref sum) = saved_run_summary {
                    let inf_tag = if sum.endless_mode { "INF " } else { "" };
                    let phase_tag = if sum.phase == save::SavedAscensionPhase::Shop {
                        " (Boutique)"
                    } else {
                        ""
                    };
                    if portrait_as {
                        let by = top_h + 6.0;
                        let bh_ban = 56.0;
                        draw_rectangle(banner_x, by, banner_w, bh_ban, Color::from_rgba(20, 48, 36, 244));
                        draw_rectangle_lines(banner_x, by, banner_w, bh_ban, 2.0, Color::from_rgba(88, 224, 148, 235));
                        let info = format!(
                            "En cours : {} - {inf_tag}A{} M{}/3{phase_tag} ({} P)",
                            sum.starter.title(),
                            sum.act,
                            sum.round_in_act,
                            sum.coins
                        );
                        let mut ifs = 14.0f32;
                        while ifs > 10.0 && measure_text(&info, None, ifs as u16, 1.0).width > banner_w - 16.0 {
                            ifs -= 1.0;
                        }
                        draw_text(&info, banner_x + 8.0, by + 18.0, ifs, Color::from_rgba(224, 250, 232, 255));
                        let bg = 6.0;
                        let rw = (banner_w - 16.0 - bg) * 0.62;
                        let tw = (banner_w - 16.0 - bg) * 0.38;
                        let b_res = Button::new(
                            Rect::new(banner_x + 8.0, by + 24.0, rw, 26.0),
                            "Reprendre",
                            Color::from_rgba(32, 134, 82, 255),
                        );
                        let b_end = Button::new(
                            Rect::new(banner_x + 8.0 + rw + bg, by + 24.0, tw, 26.0),
                            "Terminer",
                            Color::from_rgba(148, 46, 46, 255),
                        );
                        if b_res.draw_and_check() && !input_blocked {
                            want_resume = true;
                        }
                        if b_end.draw_and_check() && !input_blocked {
                            sounds.play_ui_click();
                            modal = ActiveModal::Confirm(ConfirmAction::EndAscensionRun);
                        }
                        let ty = by + bh_ban + 6.0;
                        let th = 42.0;
                        let tip = draw_boss_trophy_strip(
                            &assets,
                            &meta,
                            Rect::new(banner_x, ty, banner_w, th),
                            true,
                            !input_blocked,
                        );
                        if tip.is_some() {
                            pending_tooltip = tip;
                        }
                        ty + th + 6.0
                    } else if compact_as {
                        let by = top_h + 5.0;
                        let bh_ban = 44.0;
                        let bg = 8.0;
                        let res_w = (banner_w - bg) * 0.56;
                        let strip_w = (banner_w - bg) * 0.44;
                        draw_rectangle(banner_x, by, res_w, bh_ban, Color::from_rgba(20, 48, 36, 244));
                        draw_rectangle_lines(banner_x, by, res_w, bh_ban, 2.0, Color::from_rgba(88, 224, 148, 235));
                        let b_res_w = 88.0f32.min(res_w * 0.30);
                        let b_end_w = 78.0f32.min(res_w * 0.27);
                        let txt_w = (res_w - b_res_w - b_end_w - 22.0).max(40.0);
                        let info = format!(
                            "{inf_tag}A{} M{}/3{phase_tag} | {}P",
                            sum.act, sum.round_in_act, sum.coins
                        );
                        let mut ifs = 14.0f32;
                        while ifs > 10.0 && measure_text(&info, None, ifs as u16, 1.0).width > txt_w {
                            ifs -= 1.0;
                        }
                        draw_text(&info, banner_x + 8.0, by + 27.0, ifs, Color::from_rgba(224, 250, 232, 255));
                        let bx_end = banner_x + res_w - b_end_w - 6.0;
                        let bx_res = bx_end - b_res_w - 5.0;
                        let b_res = Button::new(
                            Rect::new(bx_res, by + 8.0, b_res_w, bh_ban - 16.0),
                            "Reprendre",
                            Color::from_rgba(32, 134, 82, 255),
                        );
                        let b_end = Button::new(
                            Rect::new(bx_end, by + 8.0, b_end_w, bh_ban - 16.0),
                            "Terminer",
                            Color::from_rgba(148, 46, 46, 255),
                        );
                        if b_res.draw_and_check() && !input_blocked {
                            want_resume = true;
                        }
                        if b_end.draw_and_check() && !input_blocked {
                            sounds.play_ui_click();
                            modal = ActiveModal::Confirm(ConfirmAction::EndAscensionRun);
                        }
                        let tip = draw_boss_trophy_strip(
                            &assets,
                            &meta,
                            Rect::new(banner_x + res_w + bg, by, strip_w, bh_ban),
                            true,
                            !input_blocked,
                        );
                        if tip.is_some() {
                            pending_tooltip = tip;
                        }
                        by + bh_ban + 6.0
                    } else {
                        let by = top_h + 10.0;
                        let bh_ban = 54.0;
                        draw_rectangle(banner_x, by, banner_w, bh_ban, Color::from_rgba(20, 48, 36, 244));
                        draw_rectangle_lines(banner_x, by, banner_w, bh_ban, 2.2, Color::from_rgba(88, 224, 148, 235));
                        draw_text(
                            "PARTIE EN COURS",
                            banner_x + 16.0,
                            by + 23.0,
                            15.0,
                            Color::from_rgba(128, 242, 174, 255),
                        );
                        let info = format!(
                            "{}  -  {inf_tag}Acte {} Manche {}/3{phase_tag}  |  Score {}/{}  |  {} P",
                            sum.starter.title(),
                            sum.act,
                            sum.round_in_act,
                            sum.score,
                            sum.target,
                            sum.coins
                        );
                        draw_text(&info, banner_x + 16.0, by + 44.0, 18.0, Color::from_rgba(238, 248, 240, 255));
                        let b_end = Button::new(
                            Rect::new(banner_x + banner_w - 150.0, by + 9.0, 136.0, 36.0),
                            "Terminer",
                            Color::from_rgba(148, 46, 46, 255),
                        );
                        let b_res = Button::new(
                            Rect::new(banner_x + banner_w - 318.0, by + 9.0, 156.0, 36.0),
                            "Reprendre",
                            Color::from_rgba(32, 134, 82, 255),
                        );
                        if b_res.draw_and_check() && !input_blocked {
                            want_resume = true;
                        }
                        if b_end.draw_and_check() && !input_blocked {
                            sounds.play_ui_click();
                            modal = ActiveModal::Confirm(ConfirmAction::EndAscensionRun);
                        }
                        let ty = by + bh_ban + 8.0;
                        let th = 48.0;
                        let tip = draw_boss_trophy_strip(
                            &assets,
                            &meta,
                            Rect::new(banner_x, ty, banner_w, th),
                            false,
                            !input_blocked,
                        );
                        if tip.is_some() {
                            pending_tooltip = tip;
                        }
                        ty + th + 12.0
                    }
                } else {
                    let by = top_h + if compact_as { 6.0 } else { 12.0 };
                    let th = if portrait_as {
                        42.0
                    } else if compact_as {
                        40.0
                    } else {
                        50.0
                    };
                    let tip = draw_boss_trophy_strip(
                        &assets,
                        &meta,
                        Rect::new(banner_x, by, banner_w, th),
                        compact_as,
                        !input_blocked,
                    );
                    if tip.is_some() {
                        pending_tooltip = tip;
                    }
                    by + th + if compact_as { 6.0 } else { 12.0 }
                };

                if want_resume {
                    if let Some(saved) = save::load_active_run() {
                        let (r, b, ab, next_st) = restore_saved_run(saved, &mut ui_rng);
                        ascension = r;
                        board = b;
                        architect_board = ab;
                        selected_hand = if ascension.starter == AscensionStarter::Architecte
                            && !architect_board.hand.is_empty()
                        {
                            Some(0)
                        } else {
                            None
                        };
                        view_zoom = 1.0;
                        view_pan = Vec2::ZERO;
                        modal_grace = 0.0;
                        selected = None;
                        hint_pair = None;
                        floating_texts.clear();
                        flying_tokens.clear();
                        particles.clear();
                        shockwaves.clear();
                        sounds.play_shuffle();
                        state = next_st;
                    } else {
                        saved_run_summary = None;
                        sounds.play_error();
                    }
                }

                let card_w = ((sw - margin_x * 2.0 - gap_x * (cols - 1) as f32) / cols as f32).clamp(100.0, 380.0);
                let footer_h = if compact_as { 50.0 } else { 74.0 };
                let min_ch = if compact_as && !portrait_as && sh < 340.0 {
                    62.0
                } else {
                    78.0
                };
                let card_h = ((sh - start_y - footer_h - gap_y * (rows - 1) as f32) / rows as f32)
                    .clamp(min_ch, 232.0);
                let total_w = card_w * cols as f32 + gap_x * (cols - 1) as f32;
                let start_x = (sw - total_w) * 0.5;
                let (mx, my) = mouse_position();
                let tight_s = card_h < 155.0;

                for (i, &starter) in starters.iter().enumerate() {
                    let c = i % cols;
                    let r = i / cols;
                    let unlocked = starter.is_unlocked(
                        meta.best_act,
                        meta.ascension_wins,
                        meta.total_spells_cast,
                    );
                    let rect = Rect::new(
                        start_x + c as f32 * (card_w + gap_x),
                        start_y + r as f32 * (card_h + gap_y),
                        card_w,
                        card_h,
                    );
                    let hov = !input_blocked && unlocked && rect.contains(Vec2::new(mx, my));

                    draw_rectangle(rect.x + 4.0, rect.y + 5.0, rect.w, rect.h, Color::from_rgba(4, 10, 8, 150));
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
                            AscensionStarter::Arcaniste => Color::from_rgba(128, 136, 252, 255),
                            AscensionStarter::Reserve => Color::from_rgba(68, 214, 174, 255),
                        }
                    };
                    draw_rectangle(rect.x, rect.y, rect.w, if tight_s { 6.0 } else { 10.0 }, accent);
                    draw_rectangle_lines(
                        rect.x,
                        rect.y,
                        rect.w,
                        rect.h,
                        if hov { 3.0 } else { 2.0 },
                        if hov {
                            Color::from_rgba(255, 218, 92, 255)
                        } else if unlocked {
                            Color::from_rgba(182, 172, 138, 200)
                        } else {
                            Color::from_rgba(92, 96, 94, 180)
                        },
                    );

                    if unlocked {
                        if !tight_s {
                            draw_centered_wrapped_text(
                                starter.subtitle(),
                                rect.x + rect.w * 0.5,
                                rect.y + 30.0,
                                rect.w - 16.0,
                                if compact_as { 14.0 } else { 17.0 },
                                18.0,
                                Color::from_rgba(196, 224, 210, 235),
                            );
                        }
                        draw_centered_wrapped_text(
                            starter.title(),
                            rect.x + rect.w * 0.5,
                            rect.y + if tight_s { 26.0 } else { 58.0 },
                            rect.w - 14.0,
                            if tight_s { 17.0 } else if compact_as { 20.0 } else { 24.0 },
                            23.0,
                            Color::from_rgba(255, 246, 220, 255),
                        );
                        let box_top = if tight_s { 38.0 } else { 74.0 };
                        let box_bot = if tight_s { 22.0 } else { 36.0 };
                        draw_rectangle(
                            rect.x + 8.0,
                            rect.y + box_top,
                            rect.w - 16.0,
                            (rect.h - box_top - box_bot).max(38.0),
                            Color::from_rgba(14, 26, 20, 205),
                        );
                        draw_centered_wrapped_text(
                            starter.description(),
                            rect.x + rect.w * 0.5,
                            rect.y + box_top + if tight_s { 15.0 } else { 24.0 },
                            rect.w - 24.0,
                            if tight_s { 13.0 } else if compact_as { 14.0 } else { 17.0 },
                            if tight_s { 15.0 } else { 20.0 },
                            Color::from_rgba(242, 232, 198, 248),
                        );
                        draw_centered_wrapped_text(
                            if hov { "Lancer !" } else { "Disponible" },
                            rect.x + rect.w * 0.5,
                            rect.y + rect.h - if tight_s { 7.0 } else { 13.0 },
                            rect.w - 16.0,
                            if tight_s { 13.0 } else { 18.0 },
                            18.0,
                            Color::from_rgba(148, 238, 188, 245),
                        );

                        if hov && is_mouse_button_pressed(MouseButton::Left) {
                            if saved_run_summary.is_some() {
                                sounds.play_ui_click();
                                modal = ActiveModal::Confirm(ConfirmAction::OverwriteWithStarter(
                                    starter,
                                ));
                            } else {
                                state = start_new_ascension_run(
                                    starter,
                                    &mut ui_rng,
                                    &mut meta,
                                    &settings,
                                    sounds.enabled,
                                    &sounds,
                                    &mut ascension,
                                    &mut board,
                                    &mut architect_board,
                                    &mut saved_run_summary,
                                    &mut selected_hand,
                                    &mut view_zoom,
                                    &mut view_pan,
                                    &mut modal_grace,
                                    &mut selected,
                                    &mut hint_pair,
                                    &mut floating_texts,
                                    &mut flying_tokens,
                                    &mut particles,
                                    &mut shockwaves,
                                );
                                if !meta.ascension_tutorial_done {
                                    tutorial_step = 0;
                                    modal = ActiveModal::AscensionTutorial;
                                }
                            }
                        }
                    } else {
                        draw_centered_wrapped_text(
                            "???",
                            rect.x + rect.w * 0.5,
                            rect.y + if tight_s { 42.0 } else { 78.0 },
                            rect.w - 16.0,
                            if tight_s { 28.0 } else { 42.0 },
                            32.0,
                            Color::from_rgba(130, 138, 134, 220),
                        );
                        draw_centered_wrapped_text(
                            starter.unlock_hint(),
                            rect.x + rect.w * 0.5,
                            rect.y + if tight_s { 72.0 } else { 126.0 },
                            rect.w - 18.0,
                            if tight_s { 13.0 } else { 18.0 },
                            if tight_s { 15.0 } else { 22.0 },
                            Color::from_rgba(232, 168, 112, 240),
                        );
                    }
                }

                let bh = if compact_as { 36.0 } else { 50.0 };
                let bw = if compact_as { 200.0 } else { 280.0 };
                let back_btn = Button::new(
                    Rect::new(sw * 0.5 - bw * 0.5, sh - bh - 8.0, bw, bh),
                    "Retour au Menu",
                    Color::from_rgba(104, 52, 52, 255),
                );
                if back_btn.draw_and_check() && !input_blocked {
                    sounds.play_ui_click();
                    state = GameState::Menu;
                }
            }

            GameState::Classic => {
                let compact_cl = layout.phone_mode || sw < 980.0 || sh < 480.0;
                let portrait_cl = layout.portrait;
                let top_h = if portrait_cl { 94.0 } else if compact_cl { 48.0 } else { 62.0 };
                let bottom_h = if portrait_cl { 102.0 } else if compact_cl { 48.0 } else { 78.0 };
                draw_top_bar_bg(sw, top_h);

                let rem = board.remaining_count();
                let avail = board.available_pairs().len();
                if !input_blocked
                    && !board.is_cleared()
                    && !(avail == 0 && classic_shuffles_left == 0)
                {
                    classic_elapsed_secs += dt;
                }

                if portrait_cl {
                    let short_title = classic_title.replace("Parcours ", "");
                    let disp_title = if short_title.chars().count() > 20 {
                        let mut s: String = short_title.chars().take(19).collect();
                        s.push('.');
                        s
                    } else {
                        short_title
                    };
                    draw_text(
                        &disp_title,
                        12.0,
                        28.0,
                        18.0,
                        Color::from_rgba(255, 218, 104, 255),
                    );
                    let b_coll = Button::new(Rect::new(sw - 178.0, 8.0, 52.0, 32.0), "Cod.", Color::from_rgba(108, 62, 128, 255));
                    let b_info = Button::new(Rect::new(sw - 122.0, 8.0, 52.0, 32.0), "Fam.", Color::from_rgba(42, 86, 108, 255));
                    let b_set = Button::new(Rect::new(sw - 66.0, 8.0, 56.0, 32.0), "Param.", Color::from_rgba(88, 78, 54, 255));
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
                    let info = format!(
                        "T:{rem} P:{avail} M:{classic_shuffles_left}/2 {}",
                        format_duration(classic_elapsed_secs.floor() as u32)
                    );
                    draw_text(&info, 12.0, 74.0, 16.0, Color::from_rgba(232, 240, 232, 248));
                    draw_zoom_controls(sw - 150.0, 50.0, &mut view_zoom, &mut view_pan, !input_blocked);
                } else if compact_cl {
                    let w_btn = if sw < 680.0 { 48.0 } else { 58.0 };
                    let w_set = if sw < 680.0 { 52.0 } else { 66.0 };
                    let bgap = 4.0;
                    let x_set = sw - 8.0 - w_set;
                    let x_info = x_set - bgap - w_btn;
                    let x_coll = x_info - bgap - w_btn;
                    let show_zoom = sw >= 640.0;
                    let right_edge = if show_zoom { x_coll - 148.0 } else { x_coll - 8.0 };
                    let short_title = classic_title.replace("Parcours ", "");
                    let mut title_fs = 17.0f32;
                    while title_fs > 12.0 && 12.0 + measure_text(&short_title, None, title_fs as u16, 1.0).width > right_edge - 80.0 {
                        title_fs -= 1.0;
                    }
                    draw_text(&short_title, 12.0, 30.0, title_fs, Color::from_rgba(255, 218, 104, 255));
                    let tw = measure_text(&short_title, None, title_fs as u16, 1.0).width;
                    let info = format!(
                        "T:{rem} P:{avail} M:{classic_shuffles_left}/2 {}",
                        format_duration(classic_elapsed_secs.floor() as u32)
                    );
                    let info_x = 12.0 + tw + 12.0;
                    let max_info_w = (right_edge - info_x - 6.0).max(40.0);
                    let mut info_fs = 15.0f32;
                    while info_fs > 11.0 && measure_text(&info, None, info_fs as u16, 1.0).width > max_info_w {
                        info_fs -= 1.0;
                    }
                    if max_info_w >= 64.0 {
                        draw_text(&info, info_x, 30.0, info_fs, Color::from_rgba(232, 240, 232, 248));
                    }
                    if show_zoom {
                        draw_zoom_controls(x_coll - 144.0, 7.0, &mut view_zoom, &mut view_pan, !input_blocked);
                    }
                    let b_coll = Button::new(Rect::new(x_coll, 7.0, w_btn, 34.0), "Cod.", Color::from_rgba(108, 62, 128, 255));
                    let b_info = Button::new(Rect::new(x_info, 7.0, w_btn, 34.0), "Fam.", Color::from_rgba(42, 86, 108, 255));
                    let b_set = Button::new(Rect::new(x_set, 7.0, w_set, 34.0), if sw < 680.0 { "Par." } else { "Param." }, Color::from_rgba(88, 78, 54, 255));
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
                } else {
                    draw_text(
                        &classic_title,
                        18.0,
                        41.0,
                        25.0,
                        Color::from_rgba(255, 218, 104, 255),
                    );
                    let info = format!(
                        "Tuiles: {rem} | Paires: {avail} | Mel: {classic_shuffles_left}/2 | {}",
                        format_duration(classic_elapsed_secs.floor() as u32)
                    );
                    let title_w = measure_text(&classic_title, None, 25, 1.0).width;
                    let info_dims = measure_text(&info, None, 21, 1.0);
                    let mid_l = 28.0 + title_w;
                    let mid_r = sw - 578.0;
                    let info_x = (mid_l + (mid_r - mid_l - info_dims.width) * 0.5).max(mid_l);
                    draw_text(
                        &info,
                        info_x,
                        40.0,
                        21.0,
                        Color::from_rgba(232, 240, 232, 248),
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
                }

                let metrics = compute_board_metrics(
                    &board,
                    0.0,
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
                    && touch_gesture_cooldown <= 0.0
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
                                        let dt_ms = ((classic_elapsed_secs - classic_last_action_secs).max(0.0) * 1000.0).round() as u32;
                                        classic_last_action_secs = classic_elapsed_secs;
                                        classic_replay_actions.push(mahjatro_core::ReplayAction::MatchPair {
                                            dt_ms: dt_ms.max(1),
                                            tile_a: prev as u16,
                                            tile_b: idx as u16,
                                        });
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
                                                let before_u = UnlockSnapshot::capture(&meta);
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
                                                collect_new_unlocks(&before_u, &meta, &mut pending_unlock_recap, &mut unlock_banner);
                                                save::save_state(&settings, sounds.enabled, &meta);
                                                let replay_mode = match selected_classic_mode {
                                                    ClassicModeKind::Preset(p) => Some(mahjatro_core::GameMode::ClassicPreset {
                                                        preset_id: p.index() as u8,
                                                    }),
                                                    ClassicModeKind::Daily(day) => Some(mahjatro_core::GameMode::ClassicDaily {
                                                        day_index: day,
                                                    }),
                                                    ClassicModeKind::Journey(_) => None,
                                                };
                                                if let Some(rmode) = replay_mode {
                                                    let payload = mahjatro_core::ReplayPayload {
                                                        format_version: mahjatro_core::REPLAY_FORMAT_VERSION,
                                                        engine_version: mahjatro_core::ENGINE_VERSION,
                                                        seed: classic_board_seed,
                                                        mode: rmode,
                                                        actions: classic_replay_actions.clone(),
                                                    };
                                                    if let Ok(rj) = serde_json::to_string(&payload) {
                                                        save::notify_online_run_submit(&rj);
                                                    }
                                                }
                                                if !pending_unlock_recap.is_empty() && !recap_active {
                                                    recap_active = true;
                                                    recap_index = 0;
                                                    recap_anim_t = 0.0;
                                                    recap_grace = 0.55;
                                                    recap_after_exit = None;
                                                }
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

                let cl_rects = if portrait_cl {
                    let g = 8.0;
                    let w = (sw - 24.0 - g * 2.0) / 3.0;
                    let h = 40.0;
                    let x0 = 12.0;
                    let y0 = sh - bottom_h + 10.0;
                    [
                        Rect::new(x0, y0, w, h),
                        Rect::new(x0 + w + g, y0, w, h),
                        Rect::new(x0 + (w + g) * 2.0, y0, w, h),
                        Rect::new(x0, y0 + h + 8.0, w, h),
                        Rect::new(x0 + w + g, y0 + h + 8.0, w, h),
                        Rect::new(x0 + (w + g) * 2.0, y0 + h + 8.0, w, h),
                    ]
                } else {
                    let gap = if compact_cl { 8.0 } else { 12.0 };
                    let btn_w = ((sw - if compact_cl { 24.0 } else { 60.0 } - gap * 5.0) / 6.0)
                        .clamp(62.0, 185.0);
                    let total_bw = btn_w * 6.0 + gap * 5.0;
                    let start_x = (sw - total_bw) * 0.5;
                    let bh = if compact_cl { 34.0 } else { 52.0 };
                    let by = sh - bottom_h + (bottom_h - bh) * 0.5;
                    [
                        Rect::new(start_x, by, btn_w, bh),
                        Rect::new(start_x + (btn_w + gap), by, btn_w, bh),
                        Rect::new(start_x + (btn_w + gap) * 2.0, by, btn_w, bh),
                        Rect::new(start_x + (btn_w + gap) * 3.0, by, btn_w, bh),
                        Rect::new(start_x + (btn_w + gap) * 4.0, by, btn_w, bh),
                        Rect::new(start_x + (btn_w + gap) * 5.0, by, btn_w, bh),
                    ]
                };

                let mut b_hint = Button::new(cl_rects[0], "Indice", Color::from_rgba(38, 108, 118, 255));
                b_hint.enabled = avail > 0 && !input_blocked && !board.is_cleared();
                if b_hint.draw_and_check() {
                    classic_used_shuffle_or_hint = true;
                    sounds.play_ui_click();
                    hint_pair = board.find_hint();
                }

                let mut b_undo = Button::new(cl_rects[1], "Annuler", Color::from_rgba(74, 92, 118, 255));
                b_undo.enabled = board.can_undo() && !input_blocked && !board.is_cleared();
                if b_undo.draw_and_check() {
                    sounds.play_ui_click();
                    board.undo();
                    selected = None;
                    hint_pair = None;
                }

                let mut b_shuffle = Button::new(
                    cl_rects[2],
                    format!("Mel. ({classic_shuffles_left})"),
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

                let mut b_boards = Button::new(cl_rects[3], "Plateaux", Color::from_rgba(36, 112, 72, 255));
                b_boards.enabled = !input_blocked;
                if b_boards.draw_and_check() {
                    sounds.play_ui_click();
                    state = GameState::ClassicSelect;
                }

                draw_radio_button(cl_rects[4], &mut sounds, !input_blocked);

                let mut b_menu = Button::new(cl_rects[5], "Menu", Color::from_rgba(104, 52, 52, 255));
                b_menu.enabled = !input_blocked;
                if b_menu.draw_and_check() {
                    sounds.play_ui_click();
                    if !pending_unlock_recap.is_empty() {
                        recap_active = true;
                        recap_index = 0;
                        recap_anim_t = 0.0;
                        recap_grace = 0.35;
                        recap_after_exit = Some(GameState::Menu);
                    } else {
                        state = GameState::Menu;
                    }
                }

                if board.is_cleared() && !input_blocked {
                    let mw = (sw - 28.0).min(680.0);
                    let mh = if sh < 440.0 { 264.0 } else { 312.0 };
                    let my_box = (sh - mh) * 0.5;
                    let mx_box = (sw - mw) * 0.5;
                    let ready = modal_grace <= 0.0;
                    draw_rectangle(mx_box, my_box, mw, mh, Color::from_rgba(16, 36, 26, 248));
                    draw_rectangle_lines(mx_box, my_box, mw, mh, 3.5, Color::from_rgba(255, 214, 92, 255));
                    draw_centered_wrapped_text(
                        "Bravo ! Plateau termine !",
                        sw * 0.5,
                        my_box + 44.0,
                        mw - 32.0,
                        if mw < 420.0 { 26.0 } else { 34.0 },
                        36.0,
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
                            "Temps : {}  |  Record : {}{}",
                            format_duration(run_secs),
                            format_duration(rec_secs),
                            if classic_new_record { "  [RECORD !]" } else { "" }
                        ),
                        sw * 0.5,
                        my_box + 88.0,
                        mw - 28.0,
                        if mw < 420.0 { 18.0 } else { 23.0 },
                        24.0,
                        if classic_new_record {
                            Color::from_rgba(255, 232, 92, 255)
                        } else {
                            Color::from_rgba(218, 240, 228, 248)
                        },
                    );
                    if classic_got_purist_star {
                        draw_centered_wrapped_text(
                            "ETOILE PURISTE OBTENUE !",
                            sw * 0.5,
                            my_box + 124.0,
                            mw - 28.0,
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
                        my_box + 160.0,
                        mw - 28.0,
                        if mw < 420.0 { 18.0 } else { 22.0 },
                        24.0,
                        Color::from_rgba(156, 240, 192, 255),
                    );

                    let gap_b = 12.0;
                    let bw = ((mw - 48.0 - gap_b) * 0.5).min(220.0);
                    let bx = sw * 0.5 - bw - gap_b * 0.5;
                    let next_lbl = match selected_classic_mode {
                        ClassicModeKind::Journey(_) => {
                            format!("Niveau {}", meta.classic_journey_level)
                        }
                        _ => "Rejouer".to_string(),
                    };
                    let mut replay = Button::new(
                        Rect::new(bx, my_box + mh - 68.0, bw, 48.0),
                        next_lbl,
                        Color::from_rgba(36, 116, 74, 255),
                    );
                    let mut choose = Button::new(
                        Rect::new(bx + bw + gap_b, my_box + mh - 68.0, bw, 48.0),
                        "Plateaux",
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
                    let mw = (sw - 28.0).min(680.0);
                    let my_box = (sh - 232.0) * 0.5;
                    let mx_box = (sw - mw) * 0.5;
                    draw_rectangle(mx_box, my_box, mw, 232.0, Color::from_rgba(40, 20, 20, 246));
                    draw_rectangle_lines(mx_box, my_box, mw, 232.0, 3.0, Color::from_rgba(228, 92, 82, 255));
                    draw_centered_wrapped_text(
                        "Impasse ! (0 melange restant)",
                        sw * 0.5,
                        my_box + 48.0,
                        mw - 28.0,
                        if mw < 420.0 { 24.0 } else { 32.0 },
                        32.0,
                        Color::from_rgba(255, 198, 186, 255),
                    );
                    draw_centered_wrapped_text(
                        "Annulez un coup ou recommencez cette meme grille (100% resolvable sans melange).",
                        sw * 0.5,
                        my_box + 96.0,
                        mw - 28.0,
                        if mw < 420.0 { 17.0 } else { 21.0 },
                        23.0,
                        Color::from_rgba(232, 224, 220, 245),
                    );
                    let gap_b = 12.0;
                    let bw = ((mw - 44.0 - gap_b) * 0.5).min(220.0);
                    let bx = sw * 0.5 - bw - gap_b * 0.5;
                    let mut b_und = Button::new(
                        Rect::new(bx, my_box + 158.0, bw, 48.0),
                        "Annuler coup",
                        Color::from_rgba(68, 92, 128, 255),
                    );
                    b_und.enabled = board.can_undo();
                    let b_rst = Button::new(
                        Rect::new(bx + bw + gap_b, my_box + 158.0, bw, 48.0),
                        "Recommencer",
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
                let compact_asc = layout.phone_mode || sw < 1040.0 || sh < 520.0;
                let portrait_asc = layout.portrait;
                let top_h = if portrait_asc { 164.0 } else if compact_asc { 76.0 } else { 118.0 };
                let show_boss_side = ascension.boss.is_some() && sw >= 1060.0 && !compact_asc;
                let boss_strip_h = if ascension.boss.is_some() && !show_boss_side {
                    if portrait_asc { 42.0 } else { 36.0 }
                } else {
                    0.0
                };
                let boss_left_margin = if show_boss_side { 234.0 } else { 0.0 };
                let spell_strip_h = if portrait_asc { 68.0 } else { 0.0 };
                let spell_dock_w = if portrait_asc {
                    0.0
                } else if compact_asc {
                    88.0
                } else {
                    122.0
                };
                let spell_right_margin = if portrait_asc {
                    0.0
                } else if compact_asc {
                    spell_dock_w + 10.0
                } else {
                    144.0
                };
                let bottom_h = if portrait_asc { 90.0 } else if compact_asc { 48.0 } else { 74.0 };
                let is_architect = ascension.starter == AscensionStarter::Architecte;
                let silenced_count = ascension.silenced_talisman_count();
                let jokers_disabled = ascension.jokers_disabled();
                let mirror_on = ascension.mirror_active();
                let vortex_on = ascension.vortex_active();
                let trio_on = ascension.has_seal(RuleSealKind::Trio);

                // Per-Boss ambient VFX behind the tiles + pulsing aura frame
                if let Some(boss) = ascension.active_boss() {
                    draw_boss_ambient_vfx(boss, sw, sh, top_h, bottom_h + spell_strip_h, t_now);
                    let pulse = (t_now * 3.2).sin() * 0.5 + 0.5;
                    let ac = boss.aura_color();
                    let aura = Color::new(ac.r, ac.g, ac.b, 0.24 + pulse * 0.26);
                    draw_rectangle_lines(2.0, top_h + 1.0, sw - 4.0, sh - top_h - bottom_h - spell_strip_h - 2.0, 5.0, aura);
                }

                draw_top_bar_bg(sw, top_h);

                let round_lbl = if ascension.endless_mode {
                    if ascension.boss.is_some() {
                        format!("INF BOSS A{}", ascension.act)
                    } else {
                        format!("INF A{} M{}/3", ascension.act, ascension.round_in_act)
                    }
                } else if ascension.act == 4 && ascension.boss.is_some() {
                    "BOSS FINAL !".to_string()
                } else if ascension.boss.is_some() {
                    format!("BOSS A{}", ascension.act)
                } else {
                    format!("Acte {} M{}/3", ascension.act, ascension.round_in_act)
                };
                let round_col = if ascension.boss.is_some() {
                    Color::from_rgba(255, 112, 102, 255)
                } else if ascension.endless_mode {
                    Color::from_rgba(218, 152, 255, 255)
                } else {
                    Color::from_rgba(255, 214, 92, 255)
                };

                let tallying = ascension.is_tallying();
                let is_big = tallying && ascension.last_move_total >= 400;
                let score_jitter = if is_big { (t_now * 58.0).sin() * 2.5 } else { 0.0 };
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
                let pct = (ascension.displayed_score / ascension.target.max(1) as f64).clamp(0.0, 1.0) as f32;
                let active_jade = if is_architect {
                    architect_board.active_jade_count()
                } else {
                    board.active_jade_count()
                };
                let combo_suit = ascension.last_suit.map(|s| s.label()).unwrap_or("Aucune");
                let combo_col = ascension.last_suit.map(|s| s.color()).unwrap_or(LIGHTGRAY);
                let rem_display = if is_architect {
                    format!("Pioche: {}", architect_board.remaining_to_place())
                } else {
                    let rem = board.remaining_count();
                    let avail = board
                        .available_pairs_ext(mirror_on, vortex_on, jokers_disabled)
                        .len();
                    format!("T:{rem} | P:{avail}")
                };
                let (mx, my) = mouse_position();

                if portrait_asc {
                    // Row 1: Round + Coins + Compact nav buttons
                    let b_coll = Button::new(Rect::new(sw - 178.0, 8.0, 52.0, 30.0), "Cod.", Color::from_rgba(108, 62, 128, 255));
                    let b_info = Button::new(Rect::new(sw - 122.0, 8.0, 52.0, 30.0), "Fam.", Color::from_rgba(42, 86, 108, 255));
                    let b_set = Button::new(Rect::new(sw - 66.0, 8.0, 56.0, 30.0), "Param.", Color::from_rgba(88, 78, 54, 255));
                    let mut r_fs = 19.0f32;
                    while r_fs > 12.0 && measure_text(&round_lbl, None, r_fs as u16, 1.0).width > sw - 196.0 {
                        r_fs -= 1.0;
                    }
                    draw_text(&round_lbl, 12.0, 24.0, r_fs, round_col);
                    draw_text(
                        &format!("{} P", ascension.coins),
                        12.0,
                        46.0,
                        18.0,
                        Color::from_rgba(255, 214, 78, 255),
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
                    let rd = measure_text(&rem_display, None, 15, 1.0);
                    draw_text(&rem_display, sw - rd.width - 12.0, 50.0, 15.0, Color::from_rgba(220, 234, 224, 245));

                    // Row 2: Score / Bar / Formula / Combo
                    draw_text(&score_str, 12.0 + score_jitter, 68.0, if is_big { 22.0 } else { 19.0 }, score_col);
                    draw_text(
                        &format!("x{} ({})", ascension.combo_mult, combo_suit),
                        sw * 0.44,
                        68.0,
                        16.0,
                        Color::new(combo_col.r.max(0.5), combo_col.g.max(0.5), combo_col.b.max(0.5), 1.0),
                    );
                    let bar_w = sw - 24.0;
                    draw_rectangle(12.0, 74.0, bar_w, 12.0, Color::from_rgba(28, 42, 36, 255));
                    draw_rectangle(
                        14.0,
                        76.0,
                        (bar_w - 4.0) * pct,
                        8.0,
                        if ascension.level_won {
                            Color::from_rgba(72, 220, 124, 255)
                        } else if is_big {
                            Color::from_rgba(255, 128, 212, 255)
                        } else {
                            Color::from_rgba(238, 184, 54, 255)
                        },
                    );
                    draw_rectangle_lines(12.0, 74.0, bar_w, 12.0, 1.5, Color::from_rgba(180, 168, 130, 220));

                    // Row 3: Centered compact Power Tray (4..=5 Talismans + 2..=3 Seals)
                    let max_tal = ascension.max_talisman_slots();
                    let max_seal = ascension.max_seal_slots();
                    let power_slots = max_tal + max_seal;
                    let p_gap = 4.0;
                    let p_tw = ((sw - 28.0 - power_slots.saturating_sub(1) as f32 * p_gap - 14.0)
                        / power_slots as f32)
                        .clamp(26.0, 44.0);
                    let p_th = (p_tw * 1.18).clamp(32.0, 52.0);
                    let p_total = power_tray_width(max_tal, max_seal, p_tw, p_gap);
                    let p_x = ((sw - p_total) * 0.5).max(8.0);
                    let (tray_tip, _) = draw_power_tray(
                        &assets,
                        &mut ascension,
                        &sounds,
                        p_x,
                        107.0,
                        p_tw,
                        p_th,
                        p_gap,
                        !input_blocked,
                        false,
                        silenced_count,
                        &mut drag_talisman,
                        &mut drag_seal,
                        &mut flying_tokens,
                    );
                    if tray_tip.is_some() {
                        pending_tooltip = tray_tip;
                    }
                } else if compact_asc {
                    // Compact Landscape (dynamic spacing so zoomed/narrow landscape never overlaps)
                    let rb_w = if sw < 760.0 { 48.0 } else { 56.0 };
                    let rb_g = 4.0;
                    let right_x0 = sw - (rb_w * 3.0 + rb_g * 2.0 + 8.0);
                    let left_w = (sw * 0.165).clamp(112.0, 140.0);
                    let bar_x = left_w + 8.0;
                    let bar_w = (sw * 0.175).clamp(108.0, 148.0);

                    let mut r_fs = 17.0f32;
                    while r_fs > 12.0 && measure_text(&round_lbl, None, r_fs as u16, 1.0).width > left_w - 6.0 {
                        r_fs -= 1.0;
                    }
                    draw_text(&round_lbl, 10.0, 21.0, r_fs, round_col);
                    let mut s_fs = if is_big { 19.0f32 } else { 16.0f32 };
                    while s_fs > 11.0 && measure_text(&score_str, None, s_fs as u16, 1.0).width > left_w - 6.0 {
                        s_fs -= 1.0;
                    }
                    draw_text(&score_str, 10.0 + score_jitter, 42.0, s_fs, score_col);
                    draw_text(&format!("{} P", ascension.coins), 10.0, 64.0, 16.0, Color::from_rgba(255, 214, 78, 255));

                    let mut f_fs = 14.0f32 + ascension.formula_pop * 3.0;
                    while f_fs > 10.0 && measure_text(&ascension.last_formula, None, f_fs as u16, 1.0).width > bar_w {
                        f_fs -= 1.0;
                    }
                    draw_text(&ascension.last_formula, bar_x, 20.0, f_fs, Color::from_rgba(255, 228, 128, 255));
                    draw_rectangle(bar_x, 26.0, bar_w, 12.0, Color::from_rgba(28, 42, 36, 255));
                    draw_rectangle(
                        bar_x + 2.0,
                        28.0,
                        (bar_w - 4.0) * pct,
                        8.0,
                        if ascension.level_won { Color::from_rgba(72, 220, 124, 255) } else { Color::from_rgba(238, 184, 54, 255) },
                    );
                    draw_rectangle_lines(bar_x, 26.0, bar_w, 12.0, 1.4, Color::from_rgba(180, 168, 130, 220));
                    draw_text(
                        &format!("x{} ({})", ascension.combo_mult, combo_suit),
                        bar_x,
                        56.0,
                        13.0,
                        Color::new(combo_col.r.max(0.5), combo_col.g.max(0.5), combo_col.b.max(0.5), 1.0),
                    );
                    if ascension.uses_speed_timer() {
                        let st = format!("{:.1}s", ascension.speed_timer);
                        let sd = measure_text(&st, None, 13, 1.0);
                        draw_text(
                            &st,
                            bar_x + bar_w - sd.width,
                            56.0,
                            13.0,
                            Color::from_rgba(136, 236, 230, 245),
                        );
                    }

                    let max_tal = ascension.max_talisman_slots();
                    let max_seal = ascension.max_seal_slots();
                    let power_slots = max_tal + max_seal;
                    let tray_x0 = bar_x + bar_w + 10.0;
                    let tray_avail = (right_x0 - 8.0 - tray_x0).max(150.0);
                    let tray_gap = 3.0;
                    let tray_tw = ((tray_avail - 14.0 - power_slots.saturating_sub(1) as f32 * tray_gap)
                        / power_slots as f32)
                        .clamp(20.0, 38.0);
                    let tray_th = (tray_tw * 1.24).min(46.0);
                    let tray_exact_w = power_tray_width(max_tal, max_seal, tray_tw, tray_gap);
                    let tray_x = tray_x0 + ((tray_avail - tray_exact_w) * 0.5).max(0.0);
                    let (tray_tip, _) = draw_power_tray(
                        &assets,
                        &mut ascension,
                        &sounds,
                        tray_x,
                        21.0,
                        tray_tw,
                        tray_th,
                        tray_gap,
                        !input_blocked,
                        false,
                        silenced_count,
                        &mut drag_talisman,
                        &mut drag_seal,
                        &mut flying_tokens,
                    );
                    if tray_tip.is_some() {
                        pending_tooltip = tray_tip;
                    }

                    let b_coll = Button::new(Rect::new(right_x0, 8.0, rb_w, 30.0), "Cod.", Color::from_rgba(108, 62, 128, 255));
                    let b_info = Button::new(Rect::new(right_x0 + rb_w + rb_g, 8.0, rb_w, 30.0), "Fam.", Color::from_rgba(42, 86, 108, 255));
                    let b_set = Button::new(Rect::new(right_x0 + (rb_w + rb_g) * 2.0, 8.0, rb_w, 30.0), if sw < 760.0 { "Par." } else { "Param." }, Color::from_rgba(88, 78, 54, 255));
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
                    let rd = measure_text(&rem_display, None, 15, 1.0);
                    draw_text(&rem_display, sw - rd.width - 10.0, 60.0, 15.0, Color::from_rgba(220, 234, 224, 245));
                } else {
                    // Desktop full HUD
                    draw_text(&round_lbl, 18.0, 29.0, 24.0, round_col);
                    let score_fs = if is_big {
                        24.0 + ((t_now * 28.0).sin() * 0.5 + 0.5) * 6.5
                    } else if tallying {
                        23.0 + ((t_now * 22.0).sin() * 0.5 + 0.5) * 3.0
                    } else {
                        22.0
                    };
                    draw_text(&score_str, 18.0 + score_jitter, 59.0, score_fs, score_col);
                    draw_text(
                        &format!("Pieces : {} P", ascension.coins),
                        18.0,
                        88.0,
                        22.0,
                        Color::from_rgba(255, 214, 78, 255),
                    );

                    let bar_x = 236.0;
                    let bar_w = 212.0;
                    let f_fs = 22.0 + ascension.formula_pop * 6.0;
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
                            96.0,
                            17.0,
                            Color::from_rgba(136, 236, 230, 245),
                        );
                    } else {
                        let jade_note = if active_jade > 0 {
                            format!("Jade actif: +{active_jade} Mult")
                        } else {
                            format!("Boss: {}", ascension.upcoming_boss.persona_name())
                        };
                        draw_text(
                            &jade_note,
                            bar_x,
                            88.0,
                            19.0,
                            if active_jade > 0 {
                                Color::from_rgba(116, 238, 166, 245)
                            } else {
                                Color::from_rgba(228, 194, 164, 225)
                            },
                        );
                    }

                    if let Some(s) = ascension.last_suit {
                        draw_mini_suit_tile(
                            &assets,
                            s,
                            TileMaterial::Normal,
                            Rect::new(466.0, 4.0, 20.0, 26.0),
                        );
                    }
                    let combo_tx = if ascension.last_suit.is_some() { 494.0 } else { 466.0 };
                    draw_text(
                        &format!("Combo: x{} ({})", ascension.combo_mult, combo_suit),
                        combo_tx,
                        24.0,
                        21.0,
                        Color::new(
                            combo_col.r.max(0.48),
                            combo_col.g.max(0.48),
                            combo_col.b.max(0.48),
                            1.0,
                        ),
                    );
                    let max_tal = ascension.max_talisman_slots();
                    let max_seal = ascension.max_seal_slots();
                    let power_slots = max_tal + max_seal;
                    let desk_tray_avail = (sw - 404.0 - 466.0).max(160.0);
                    let desk_tray_gap = if desk_tray_avail < 320.0 { 3.0 } else { 6.0 };
                    let desk_tray_tw = ((desk_tray_avail
                        - 14.0
                        - power_slots.saturating_sub(1) as f32 * desk_tray_gap)
                        / power_slots as f32)
                        .clamp(26.0, 52.0);
                    let desk_tray_th = (desk_tray_tw * 1.154).clamp(40.0, 60.0);
                    let (tray_tip, _) = draw_power_tray(
                        &assets,
                        &mut ascension,
                        &sounds,
                        466.0,
                        48.0,
                        desk_tray_tw,
                        desk_tray_th,
                        desk_tray_gap,
                        !input_blocked,
                        false,
                        silenced_count,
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

                    draw_text(
                        &rem_display,
                        sw - 294.0,
                        78.0,
                        21.0,
                        Color::from_rgba(220, 234, 224, 245),
                    );
                    let speed_btn_lbl = if settings.fast_scoring {
                        "Score: Rapide"
                    } else {
                        "Score: Lent"
                    };
                    let speed_btn = Button::new(
                        Rect::new(sw - 144.0, 52.0, 130.0, 34.0),
                        speed_btn_lbl,
                        if settings.fast_scoring {
                            Color::from_rgba(168, 92, 42, 255)
                        } else {
                            Color::from_rgba(48, 92, 138, 255)
                        },
                    );
                    if speed_btn.draw_and_check() && !input_blocked {
                        settings.fast_scoring = !settings.fast_scoring;
                        sounds.play_ui_click();
                        save::save_state(&settings, sounds.enabled, &meta);
                    }
                }

                // Quick Lent/Rapide pill on mobile Ascension screens
                if portrait_asc || compact_asc {
                    let sp_rect = if portrait_asc {
                        Rect::new(84.0, 30.0, 74.0, 22.0)
                    } else {
                        Rect::new(sw - 252.0, 44.0, 74.0, 22.0)
                    };
                    let b_sp_mob = Button::new(
                        sp_rect,
                        if settings.fast_scoring { "Rapide" } else { "Lent" },
                        if settings.fast_scoring {
                            Color::from_rgba(168, 92, 42, 255)
                        } else {
                            Color::from_rgba(48, 92, 138, 255)
                        },
                    );
                    if b_sp_mob.draw_and_check() && !input_blocked {
                        settings.fast_scoring = !settings.fast_scoring;
                        sounds.play_ui_click();
                        save::save_state(&settings, sounds.enabled, &meta);
                    }
                }

                // Personified Boss Portrait Panel on left flank (wide desktop) or compact HP banner (mobile/narrow)
                if let Some(boss) = ascension.boss {
                    if show_boss_side {
                        draw_boss_side_panel(
                            &assets,
                            boss,
                            &ascension,
                            &meta,
                            top_h,
                            bottom_h,
                            t_now,
                        );
                    } else {
                        let boss_id = MetaProgress::boss_id(boss);
                        let b_defeats = meta.boss_defeats(boss_id);
                        let b_best = meta.boss_best_score(boss_id);
                        let def_tag = if b_defeats > 0 {
                            format!(" [x{b_defeats}]")
                        } else {
                            String::new()
                        };
                        let b_txt = if portrait_asc {
                            format!("{} : {}{def_tag}", boss.persona_name(), boss.title())
                        } else {
                            format!(
                                "{} - {} : {}{def_tag}",
                                boss.persona_name(),
                                boss.title(),
                                boss.description()
                            )
                        };
                        let banner_w = (sw - spell_right_margin - 16.0).min(760.0);
                        let bx = 8.0;
                        let by = top_h + 3.0;
                        let bh = boss_strip_h - 6.0;
                        let b_rect = Rect::new(bx, by, banner_w, bh);
                        draw_rectangle(bx, by, banner_w, bh, Color::from_rgba(98, 22, 22, 242));
                        draw_rectangle_lines(bx, by, banner_w, bh, 2.0, boss.aura_color());
                        assets.draw_boss_emblem(
                            boss_id,
                            Rect::new(bx + 6.0, by + 2.0, bh - 4.0, bh - 4.0),
                            WHITE,
                        );
                        if b_defeats > 0 {
                            draw_star_5(
                                bx + bh - 2.0,
                                by + 8.0,
                                6.0,
                                2.7,
                                Color::from_rgba(255, 220, 68, 255),
                            );
                        }
                        let max_btxt_w = (banner_w - bh - 16.0).max(60.0);
                        let mut bfs = if portrait_asc { 14.0f32 } else { 15.0f32 };
                        while bfs > 10.0
                            && measure_text(&b_txt, None, bfs as u16, 1.0).width > max_btxt_w
                        {
                            bfs -= 1.0;
                        }
                        draw_text(
                            &b_txt,
                            bx + bh + 8.0,
                            by + bh * 0.56,
                            bfs,
                            Color::from_rgba(255, 238, 212, 255),
                        );
                        // Inline Boss HP bar along bottom edge of strip
                        let hp_ratio = (1.0 - (ascension.displayed_score / ascension.target.max(1) as f64)).clamp(0.0, 1.0) as f32;
                        draw_rectangle(bx + bh + 8.0, by + bh - 8.0, (banner_w - bh - 18.0).max(40.0), 5.0, Color::from_rgba(32, 12, 12, 235));
                        draw_rectangle(
                            bx + bh + 8.0,
                            by + bh - 8.0,
                            (banner_w - bh - 18.0).max(40.0) * hp_ratio,
                            5.0,
                            if ascension.boss_phase2_triggered {
                                Color::from_rgba(255, 86, 56, 255)
                            } else {
                                boss.aura_color()
                            },
                        );
                        if !input_blocked && b_rect.contains(Vec2::new(mx, my)) {
                            let tip_sub = if b_defeats > 0 {
                                format!("{} | Vaincu x{b_defeats} (Rec: {b_best})", boss.title())
                            } else {
                                boss.title().to_string()
                            };
                            pending_tooltip = Some((
                                bx + banner_w * 0.5,
                                by + bh + 4.0,
                                format!("{} - {}", boss.persona_name(), boss.persona_role()),
                                tip_sub,
                                format!("{}  {}", boss.description(), boss.taunt_intro()),
                                boss.aura_color(),
                            ));
                        }
                    }
                }

                // Ordered 3-step combo quest strip ("Sequence Imperiale")
                {
                    let seq_compact = compact_asc || portrait_asc;
                    let seq_w = (sw - spell_right_margin - boss_left_margin - 24.0)
                        .clamp(210.0, if seq_compact { 290.0 } else { 360.0 });
                    let seq_h = if seq_compact { 30.0 } else { 38.0 };
                    let seq_x = boss_left_margin
                        + ((sw - boss_left_margin - spell_right_margin - seq_w) * 0.5).max(8.0);
                    let seq_y = top_h + boss_strip_h + 4.0;
                    draw_sequence_strip(
                        &assets,
                        &ascension.active_sequence,
                        Rect::new(seq_x, seq_y, seq_w, seq_h),
                        seq_compact,
                    );
                }

                // ===== GAMEPLAY AREA: Architecte Inverse Mode OR Standard 2.5D Pyramid =====
                let avail_pairs_count: usize;
                let rem_count: usize;

                if is_architect {
                    // 6x4 Zen Courtyard placement grid + 4-tile Hand at bottom
                    let grid_top = top_h + boss_strip_h + 16.0;
                    let hand_h = 112.0;
                    let avail_h = (sh - grid_top - bottom_h - spell_strip_h - hand_h - 14.0).max(120.0);
                    let avail_w_arch = (sw - boss_left_margin - spell_right_margin - 44.0).max(200.0);
                    let gap_g = if compact_asc { 6.0 } else { 12.0 };
                    let max_cw = (avail_w_arch - (ARCHITECT_COLS - 1) as f32 * gap_g) / ARCHITECT_COLS as f32;
                    let cell_h = (avail_h / ARCHITECT_ROWS as f32).min(max_cw / 0.86).clamp(38.0, 96.0);
                    let cell_w = cell_h * 0.86;
                    let total_gw = ARCHITECT_COLS as f32 * cell_w + (ARCHITECT_COLS - 1) as f32 * gap_g;
                    let total_gh = ARCHITECT_ROWS as f32 * cell_h + (ARCHITECT_ROWS - 1) as f32 * gap_g;
                    let gx0 = boss_left_margin
                        + (sw - boss_left_margin - spell_right_margin - total_gw) * 0.5
                        + shake_x;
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
                                    architect_board.would_match_at_ext(
                                        spec,
                                        idx,
                                        mirror_on,
                                        vortex_on,
                                        jokers_disabled,
                                    )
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

                    // Draw 4-tile Hand centered above bottom bar (or spell strip on portrait)
                    let hand_y = sh - bottom_h - spell_strip_h - hand_h + 10.0;
                    let hw = 66.0;
                    let hh = 86.0;
                    let hgap = 20.0;
                    let hlen = architect_board.hand.len();
                    let h_total = hlen as f32 * hw + (hlen.saturating_sub(1)) as f32 * hgap;
                    let hx0 = boss_left_margin
                        + (sw - boss_left_margin - spell_right_margin - h_total) * 0.5;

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
                        if let Some(res) = architect_board.place_tile_ext(
                            hi,
                            slot_idx,
                            mirror_on,
                            vortex_on,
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
                                let (_base, mult, total, coins_gained, penalty, speed_ok, forge_hit, seq_done) =
                                    ascension.score_move(&mv, jade_rem, res.same_suit_neighbors as i64, bag_j, &meta);
                                if seq_done {
                                    sounds.play_sequence_complete();
                                    ascension.active_sequence = AscensionRun::roll_sequence(&mut ui_rng, ascension.act);
                                    floating_texts.push(FloatingText::new(
                                        "SEQUENCE IMPERIALE !",
                                        px,
                                        py - 32.0,
                                        Color::from_rgba(255, 224, 78, 255),
                                        26.0,
                                    ));
                                }
                                for spec in &mv.specs {
                                    if spec.material == TileMaterial::Glass && ui_rng.gen_range(4) == 0 {
                                        ascension.bag.shatter_glass_pair(spec.kind);
                                        sounds.play_glass_shatter();
                                        floating_texts.push(FloatingText::new(
                                            "VERRE BRISE !",
                                            px,
                                            py - 10.0,
                                            Color::from_rgba(128, 234, 255, 255),
                                            22.0,
                                        ));
                                    }
                                }
                                if forge_hit {
                                    let _ = architect_board.transform_hand_tiles(TileMaterial::Gold, 1);
                                }
                                let before_u = UnlockSnapshot::capture(&meta);
                                meta.best_combo = meta.best_combo.max(ascension.combo_mult);
                                meta.best_single_move = meta.best_single_move.max(total);
                                meta.best_coins = meta.best_coins.max(ascension.coins);
                                meta.best_jade_held = meta.best_jade_held.max(jade_rem as usize);
                                if mv.specs.iter().any(|s| s.material == TileMaterial::Gold) {
                                    meta.total_gold_pairs += 1;
                                }
                                if !jokers_disabled && mv.specs.iter().any(|s| s.material == TileMaterial::Joker) {
                                    meta.total_joker_pairs += 1;
                                }
                                if mv.is_triplet || mv.specs.len() >= 3 {
                                    meta.total_triplets += 1;
                                }
                                if speed_ok {
                                    meta.total_speed_pairs += 1;
                                }
                                if collect_new_unlocks(&before_u, &meta, &mut pending_unlock_recap, &mut unlock_banner) {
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
                                ascension.loss_reason =
                                    "Impasse - Grille Architecte bloquee".to_string();
                                modal_grace = 0.75;
                                sounds.play_error();
                                save::clear_active_run();
                                saved_run_summary = None;
                                if !pending_unlock_recap.is_empty() && !recap_active {
                                    recap_active = true;
                                    recap_index = 0;
                                    recap_anim_t = 0.0;
                                    recap_grace = 0.55;
                                    recap_after_exit = None;
                                }
                            } else if !ascension.run_lost {
                                saved_run_summary = persist_ascension_run(
                                    save::SavedAscensionPhase::Playing,
                                    &ascension,
                                    &board,
                                    &architect_board,
                                );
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
                        spell_right_margin,
                        top_h + boss_strip_h,
                        bottom_h + spell_strip_h,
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

                    // Compute AOE preview targets when hovering or selecting a free Bomb or Prism tile
                    let aoe_source_idx = hovered_idx
                        .filter(|&i| {
                            board.is_free(i)
                                && matches!(
                                    board.tiles[i].material,
                                    TileMaterial::Bomb | TileMaterial::Prism
                                )
                        })
                        .or_else(|| {
                            selected.filter(|&i| {
                                i < board.tiles.len()
                                    && board.tiles[i].active
                                    && matches!(
                                        board.tiles[i].material,
                                        TileMaterial::Bomb | TileMaterial::Prism
                                    )
                            })
                        });
                    let (aoe_preview_mat, aoe_preview_indices): (Option<TileMaterial>, Vec<usize>) =
                        if let Some(src_i) = aoe_source_idx {
                            let t = board.tiles[src_i];
                            (Some(t.material), board.aoe_neighbor_indices(t.pos, 3))
                        } else {
                            (None, Vec::new())
                        };

                    let fog_boss = matches!(ascension.active_boss(), Some(BossKind::BrouillardJade));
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
                        if aoe_preview_indices.contains(&idx) {
                            let pulse = (t_now * 7.5).sin() * 0.5 + 0.5;
                            let (fill_c, rim_c) = match aoe_preview_mat {
                                Some(TileMaterial::Bomb) => (
                                    Color::new(1.0, 0.42, 0.14, 0.22 + pulse * 0.16),
                                    Color::new(1.0, 0.58, 0.18, 0.85 + pulse * 0.15),
                                ),
                                _ => (
                                    Color::new(0.74, 0.42, 1.0, 0.22 + pulse * 0.16),
                                    Color::new(0.84, 0.58, 1.0, 0.85 + pulse * 0.15),
                                ),
                            };
                            draw_rectangle(rect.x, rect.y, rect.w, rect.h, fill_c);
                            draw_rectangle_lines(rect.x - 1.0, rect.y - 1.0, rect.w + 2.0, rect.h + 2.0, 2.5, rim_c);
                        }
                    }

                    if !input_blocked
                        && !ascension.level_won
                        && !ascension.pending_win_celebration
                        && !ascension.run_lost
                        && touch_gesture_cooldown <= 0.0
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
                                        if let Some(mv) = board.remove_pair_ext(
                                            prev,
                                            idx,
                                            mirror_on,
                                            vortex_on,
                                            trio_on,
                                            jokers_disabled,
                                        ) {
                                            // Special AOE: Bomb & Prism zone effects!
                                            let bomb_centers: Vec<board::TilePos> = mv
                                                .positions
                                                .iter()
                                                .zip(mv.specs.iter())
                                                .filter(|(_, s)| s.material == TileMaterial::Bomb)
                                                .map(|(&p, _)| p)
                                                .collect();
                                            let prism_centers: Vec<board::TilePos> = mv
                                                .positions
                                                .iter()
                                                .zip(mv.specs.iter())
                                                .filter(|(_, s)| s.material == TileMaterial::Prism)
                                                .map(|(&p, _)| p)
                                                .collect();
                                            let mut bomb_aoe_base = 0i64;
                                            if !bomb_centers.is_empty() {
                                                let (hits, golds) = board.blast_scorch_neighbors(
                                                    &bomb_centers,
                                                    3,
                                                    2 * bomb_centers.len(),
                                                );
                                                bomb_aoe_base = (hits.len() as i64) * 25;
                                                sounds.play_blast();
                                                screen_shake = screen_shake.max(8.0);
                                                for bp in &bomb_centers {
                                                    let br = metrics.face_rect(bp.x, bp.y, bp.z);
                                                    shockwaves.push(Shockwave::new(
                                                        br.x + br.w * 0.5,
                                                        br.y + br.h * 0.5,
                                                        metrics.tile_w * 2.4,
                                                        Color::from_rgba(255, 118, 42, 240),
                                                    ));
                                                }
                                                for hp in &hits {
                                                    let hr = metrics.face_rect(hp.x, hp.y, hp.z);
                                                    Particle::spawn_burst(
                                                        &mut particles,
                                                        hr.x + hr.w * 0.5,
                                                        hr.y + hr.h * 0.5,
                                                        8,
                                                        Color::from_rgba(255, 138, 48, 255),
                                                        0.9,
                                                    );
                                                }
                                                for gp in &golds {
                                                    let gr = metrics.face_rect(gp.x, gp.y, gp.z);
                                                    Particle::spawn_burst(
                                                        &mut particles,
                                                        gr.x + gr.w * 0.5,
                                                        gr.y + gr.h * 0.5,
                                                        14,
                                                        Color::from_rgba(255, 218, 64, 255),
                                                        1.05,
                                                    );
                                                }
                                            }
                                            let mut prism_aoe_mult = 0i64;
                                            if !prism_centers.is_empty() {
                                                let ref_suit = mv
                                                    .specs
                                                    .iter()
                                                    .find(|s| s.material != TileMaterial::Joker)
                                                    .map(|s| s.kind.suit())
                                                    .unwrap_or(mv.specs[0].kind.suit());
                                                let (hits, same_suit) = board.prism_resonance_neighbors(
                                                    &prism_centers,
                                                    ref_suit,
                                                    3,
                                                );
                                                prism_aoe_mult = (hits.len() + same_suit) as i64;
                                                sounds.play_blast();
                                                for pp in &prism_centers {
                                                    let pr = metrics.face_rect(pp.x, pp.y, pp.z);
                                                    shockwaves.push(Shockwave::new(
                                                        pr.x + pr.w * 0.5,
                                                        pr.y + pr.h * 0.5,
                                                        metrics.tile_w * 2.4,
                                                        Color::from_rgba(196, 122, 255, 240),
                                                    ));
                                                }
                                                for hp in &hits {
                                                    let hr = metrics.face_rect(hp.x, hp.y, hp.z);
                                                    Particle::spawn_burst(
                                                        &mut particles,
                                                        hr.x + hr.w * 0.5,
                                                        hr.y + hr.h * 0.5,
                                                        8,
                                                        Color::from_rgba(196, 126, 255, 255),
                                                        0.9,
                                                    );
                                                }
                                            }

                                            let jade_rem = board.active_jade_count();
                                            let bag_j = ascension.bag.joker_count();
                                            let (_base, mult, total, coins_gained, penalty, speed_ok, forge_hit, seq_done) =
                                                ascension.score_move_ext(
                                                    &mv,
                                                    jade_rem,
                                                    0,
                                                    bomb_aoe_base,
                                                    prism_aoe_mult,
                                                    bag_j,
                                                    &meta,
                                                );
                                            if seq_done {
                                                sounds.play_sequence_complete();
                                                ascension.active_sequence =
                                                    AscensionRun::roll_sequence(&mut ui_rng, ascension.act);
                                                let p_mid = mv.positions[1];
                                                let rm = metrics.face_rect(p_mid.x, p_mid.y, p_mid.z);
                                                floating_texts.push(FloatingText::new(
                                                    "SEQUENCE IMPERIALE !",
                                                    rm.x + rm.w * 0.5,
                                                    rm.y - 24.0,
                                                    Color::from_rgba(255, 224, 78, 255),
                                                    26.0,
                                                ));
                                            }
                                            // Special Tile: Glass 25% shatter roll after scoring!
                                            for (pos, spec) in mv.positions.iter().zip(mv.specs.iter()) {
                                                if spec.material == TileMaterial::Glass
                                                    && ui_rng.gen_range(4) == 0
                                                {
                                                    ascension.bag.shatter_glass_pair(spec.kind);
                                                    ascension.run_glass_shattered += 1;
                                                    sounds.play_glass_shatter();
                                                    let gr = metrics.face_rect(pos.x, pos.y, pos.z);
                                                    Particle::spawn_burst(
                                                        &mut particles,
                                                        gr.x + gr.w * 0.5,
                                                        gr.y + gr.h * 0.5,
                                                        22,
                                                        Color::from_rgba(138, 238, 255, 255),
                                                        1.25,
                                                    );
                                                    floating_texts.push(FloatingText::new(
                                                        "VERRE BRISE !",
                                                        gr.x + gr.w * 0.5,
                                                        gr.y - 10.0,
                                                        Color::from_rgba(138, 238, 255, 255),
                                                        22.0,
                                                    ));
                                                }
                                            }
                                            if forge_hit {
                                                let changed = board.transform_free_tiles(TileMaterial::Gold, 1, None);
                                                for gp in changed {
                                                    let gr = metrics.face_rect(gp.x, gp.y, gp.z);
                                                    Particle::spawn_burst(
                                                        &mut particles,
                                                        gr.x + gr.w * 0.5,
                                                        gr.y + gr.h * 0.5,
                                                        14,
                                                        Color::from_rgba(255, 214, 62, 255),
                                                        1.0,
                                                    );
                                                }
                                            }
                                            // Boss Kuro le Devoreur: destroys a random suit pair every 3 moves (2 in Phase 2)!
                                            if matches!(ascension.active_boss(), Some(BossKind::DevoreurFamille)) {
                                                let cadence = if ascension.boss_phase2_triggered { 2 } else { 3 };
                                                if ascension.round_pairs_played.is_multiple_of(cadence) {
                                                    if let Some((dev_suit, dev_pos)) = board.devour_random_suit_pair() {
                                                        ascension.boss_taunt = BossKind::DevoreurFamille.taunt_trigger().to_string();
                                                        ascension.boss_flash = 1.0;
                                                        sounds.play_blast();
                                                        screen_shake = screen_shake.max(7.0);
                                                        for dp in &dev_pos {
                                                            let dr = metrics.face_rect(dp.x, dp.y, dp.z);
                                                            Particle::spawn_burst(
                                                                &mut particles,
                                                                dr.x + dr.w * 0.5,
                                                                dr.y + dr.h * 0.5,
                                                                18,
                                                                Color::from_rgba(236, 62, 82, 255),
                                                                1.15,
                                                            );
                                                        }
                                                        if let Some(dp0) = dev_pos.first() {
                                                            let dr = metrics.face_rect(dp0.x, dp0.y, dp0.z);
                                                            floating_texts.push(FloatingText::new(
                                                                format!("DEVORE ({}) !", dev_suit.label()),
                                                                dr.x + dr.w * 0.5,
                                                                dr.y - 12.0,
                                                                Color::from_rgba(255, 92, 108, 255),
                                                                22.0,
                                                            ));
                                                        }
                                                    }
                                                }
                                            }
                                            let before_u = UnlockSnapshot::capture(&meta);
                                            meta.best_combo = meta.best_combo.max(ascension.combo_mult);
                                            meta.best_single_move = meta.best_single_move.max(total);
                                            meta.best_coins = meta.best_coins.max(ascension.coins);
                                            meta.best_jade_held = meta.best_jade_held.max(jade_rem as usize);
                                            if mv.specs.iter().any(|s| s.material == TileMaterial::Gold) {
                                                meta.total_gold_pairs += 1;
                                            }
                                            if !jokers_disabled && mv.specs.iter().any(|s| s.material == TileMaterial::Joker) {
                                                meta.total_joker_pairs += 1;
                                            }
                                            if mv.is_triplet || mv.specs.len() >= 3 {
                                                meta.total_triplets += 1;
                                            }
                                            if speed_ok {
                                                meta.total_speed_pairs += 1;
                                            }
                                            if collect_new_unlocks(&before_u, &meta, &mut pending_unlock_recap, &mut unlock_banner) {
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
                                            if let Some(reason) =
                                                ascension.check_board_deadlock_reason(&board)
                                            {
                                                ascension.run_lost = true;
                                                ascension.loss_reason = reason.to_string();
                                                modal_grace = 0.75;
                                                sounds.play_error();
                                                save::clear_active_run();
                                                saved_run_summary = None;
                                                if !pending_unlock_recap.is_empty() && !recap_active
                                                {
                                                    recap_active = true;
                                                    recap_index = 0;
                                                    recap_anim_t = 0.0;
                                                    recap_grace = 0.55;
                                                    recap_after_exit = None;
                                                }
                                            } else {
                                                saved_run_summary = persist_ascension_run(
                                                    save::SavedAscensionPhase::Playing,
                                                    &ascension,
                                                    &board,
                                                    &architect_board,
                                                );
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

                    // Interactive Reserve Stash Bar (Set La Reserve: 4..=6 tile buffer)
                    if ascension.starter == AscensionStarter::Reserve
                        && !ascension.level_won
                        && !ascension.pending_win_celebration
                        && !ascension.run_lost
                    {
                        let cap = ascension.max_stash_slots();
                        let st_tw = if compact_asc || portrait_asc { 38.0 } else { 48.0 };
                        let st_th = st_tw * 1.24;
                        let st_gap = 6.0;
                        let pad = 10.0;
                        let panel_w = cap as f32 * st_tw + (cap.saturating_sub(1)) as f32 * st_gap + pad * 2.0;
                        let panel_h = st_th + 26.0;
                        let panel_x = boss_left_margin
                            + ((sw - boss_left_margin - spell_right_margin - panel_w) * 0.5).max(8.0);
                        let panel_y = sh - bottom_h - panel_h - 6.0;
                        draw_rectangle(panel_x, panel_y, panel_w, panel_h, Color::from_rgba(14, 34, 28, 236));
                        draw_rectangle_lines(
                            panel_x,
                            panel_y,
                            panel_w,
                            panel_h,
                            2.0,
                            if selected.is_some() {
                                Color::from_rgba(92, 238, 198, 245)
                            } else {
                                Color::from_rgba(176, 194, 168, 180)
                            },
                        );
                        let st_lbl = if selected.is_some() && ascension.stash.len() < cap {
                            format!("RESERVE ({}/{}) - Cliquez un slot pour deposer/apparier", ascension.stash.len(), cap)
                        } else {
                            format!("RESERVE ({}/{})", ascension.stash.len(), cap)
                        };
                        let st_fs = if compact_asc || portrait_asc { 11.5 } else { 13.5 };
                        draw_text(&st_lbl, panel_x + pad, panel_y + 15.0, st_fs, Color::from_rgba(176, 242, 218, 245));

                        let mut stash_click: Option<usize> = None;
                        for s_i in 0..cap {
                            let sx = panel_x + pad + s_i as f32 * (st_tw + st_gap);
                            let sy = panel_y + 20.0;
                            let sr = Rect::new(sx, sy, st_tw, st_th);
                            let shov = !input_blocked && sr.contains(Vec2::new(mx, my));
                            if let Some(&spec) = ascension.stash.get(s_i) {
                                draw_tile_25d(
                                    &assets,
                                    &settings,
                                    spec.kind,
                                    spec.material,
                                    false,
                                    sr,
                                    (st_tw * 0.1).clamp(2.5, 4.5),
                                    true,
                                    false,
                                    false,
                                    shov,
                                );
                            } else {
                                draw_rectangle(
                                    sr.x,
                                    sr.y,
                                    sr.w,
                                    sr.h,
                                    if shov && selected.is_some() {
                                        Color::from_rgba(32, 86, 68, 225)
                                    } else {
                                        Color::from_rgba(18, 30, 26, 200)
                                    },
                                );
                                draw_rectangle_lines(
                                    sr.x,
                                    sr.y,
                                    sr.w,
                                    sr.h,
                                    1.4,
                                    if shov && selected.is_some() {
                                        Color::from_rgba(112, 248, 206, 255)
                                    } else {
                                        Color::from_rgba(98, 134, 118, 175)
                                    },
                                );
                            }
                            if shov && is_mouse_button_pressed(MouseButton::Left) {
                                stash_click = Some(s_i);
                            }
                        }

                        if let Some(s_i) = stash_click {
                            if let Some(sel_idx) = selected {
                                if board.is_free(sel_idx) {
                                    let sel_spec = board::TileSpec {
                                        kind: board.tiles[sel_idx].kind,
                                        material: board.tiles[sel_idx].material,
                                    };
                                    let direct_match = ascension
                                        .stash
                                        .get(s_i)
                                        .is_some_and(|other| {
                                            sel_spec.matches_ext(other, mirror_on, vortex_on, jokers_disabled)
                                        });
                                    let matched_pair = if direct_match {
                                        if let Some((pos, sp)) = board.pop_free_tile(sel_idx) {
                                            let partner = ascension.stash.remove(s_i);
                                            Some((pos, partner, sp))
                                        } else {
                                            None
                                        }
                                    } else if ascension.stash.len() < cap {
                                        if let Some((pos, sp)) = board.pop_free_tile(sel_idx) {
                                            selected = None;
                                            hint_pair = None;
                                            if let Some((a, b)) = ascension.deposit_into_stash(sp, &mut ui_rng) {
                                                Some((pos, a, b))
                                            } else {
                                                sounds.play_select();
                                                saved_run_summary = persist_ascension_run(
                                                    save::SavedAscensionPhase::Playing,
                                                    &ascension,
                                                    &board,
                                                    &architect_board,
                                                );
                                                None
                                            }
                                        } else {
                                            None
                                        }
                                    } else {
                                        sounds.play_error();
                                        None
                                    };

                                    if let Some((pos, a, b)) = matched_pair {
                                        selected = None;
                                        hint_pair = None;
                                        let mv = RemovedMove {
                                            specs: vec![a, b],
                                            positions: vec![pos, pos],
                                            is_triplet: false,
                                        };
                                        ascension.last_move_from_stash = true;
                                        let jade_rem = board.active_jade_count();
                                        let bag_j = ascension.bag.joker_count();
                                        let (_base, mult, total, coins_gained, _pen, _sp, _fh, seq_done) =
                                            ascension.score_move(&mv, jade_rem, 0, bag_j, &meta);
                                        ascension.last_move_from_stash = false;
                                        if seq_done {
                                            sounds.play_sequence_complete();
                                            ascension.active_sequence = AscensionRun::roll_sequence(&mut ui_rng, ascension.act);
                                        }
                                        sounds.play_pair_combo(ascension.combo_mult);
                                        let sx_mid = panel_x + panel_w * 0.5;
                                        Particle::spawn_burst(
                                            &mut particles,
                                            sx_mid,
                                            panel_y + panel_h * 0.5,
                                            (12 + mult as usize * 3).min(30),
                                            Color::from_rgba(92, 238, 198, 255),
                                            1.0,
                                        );
                                        floating_texts.push(FloatingText::new(
                                            format!("RESERVE +{total}"),
                                            sx_mid,
                                            panel_y - 12.0,
                                            Color::from_rgba(112, 248, 206, 255),
                                            26.0,
                                        ));
                                        if coins_gained > 0 {
                                            FlyingToken::spawn_coins(&mut flying_tokens, sx_mid, panel_y, 82.0, 74.0, (coins_gained as usize).min(6));
                                        }
                                        saved_run_summary = persist_ascension_run(
                                            save::SavedAscensionPhase::Playing,
                                            &ascension,
                                            &board,
                                            &architect_board,
                                        );
                                    }
                                }
                            }
                        }
                    }

                    rem_count = board.remaining_count();
                    avail_pairs_count = board
                        .available_pairs_ext(mirror_on, vortex_on, jokers_disabled)
                        .len();
                }

                // ===== ACTIVE SPELL DOCK (right flank on landscape/desktop, horizontal strip on portrait) =====
                let (spell_tip, cast_slot) = if portrait_asc {
                    draw_spell_strip(
                        &assets,
                        &ascension,
                        sh - bottom_h - spell_strip_h,
                        spell_strip_h,
                        !input_blocked,
                    )
                } else {
                    draw_spell_dock(
                        &assets,
                        &ascension,
                        top_h,
                        bottom_h,
                        spell_dock_w,
                        !input_blocked,
                    )
                };
                if spell_tip.is_some() {
                    pending_tooltip = spell_tip;
                }
                if let Some(slot) = cast_slot {
                    if slot < ascension.spells.len() {
                        let sp = ascension.spells.remove(slot);
                        ascension.run_spells_cast += 1;
                        ascension.spell_cast_this_round = true;
                        let before_u = UnlockSnapshot::capture(&meta);
                        meta.total_spells_cast += 1;
                        meta.mark_spell(sp);
                        sounds.play_big_score();
                        screen_shake = 0.45;
                        shockwaves.push(Shockwave::new(sw * 0.5, sh * 0.48, 220.0, sp.accent()));
                        let cast_msg = match sp {
                            SpellKind::ToucheOr => {
                                if is_architect {
                                    let n = architect_board.transform_hand_tiles(TileMaterial::Gold, 2);
                                    format!("TOUCHE D'OR (+{n} main) !")
                                } else {
                                    let pos = board.transform_free_tiles(TileMaterial::Gold, 2, selected);
                                    for p in pos {
                                        Particle::spawn_burst(&mut particles, sw * 0.5, sh * 0.45, 12, Color::from_rgba(255, 214, 58, 255), 1.0);
                                        let _ = p;
                                    }
                                    "TOUCHE D'OR (+2 tuiles) !".to_string()
                                }
                            }
                            SpellKind::SouffleJade => {
                                if is_architect {
                                    let n = architect_board.transform_hand_tiles(TileMaterial::Jade, 2);
                                    format!("SOUFFLE JADE (+{n} main) !")
                                } else {
                                    let _ = board.transform_free_tiles(TileMaterial::Jade, 2, selected);
                                    Particle::spawn_burst(&mut particles, sw * 0.5, sh * 0.45, 18, Color::from_rgba(52, 224, 134, 255), 1.0);
                                    "SOUFFLE DE JADE (+2) !".to_string()
                                }
                            }
                            SpellKind::MasqueArcane => {
                                if is_architect {
                                    let _ = architect_board.transform_hand_tiles(TileMaterial::Joker, 1);
                                } else {
                                    let _ = board.transform_free_tiles(TileMaterial::Joker, 1, selected);
                                }
                                Particle::spawn_burst(&mut particles, sw * 0.5, sh * 0.45, 22, Color::from_rgba(196, 92, 248, 255), 1.15);
                                "MASQUE ARCANE (+1 JOKER) !".to_string()
                            }
                            SpellKind::FoudreCelere => {
                                if !is_architect {
                                    if let Some((a, b)) = board.best_free_pair_ext(mirror_on, vortex_on, jokers_disabled) {
                                        if let Some(mv) = board.remove_pair_ext(a, b, mirror_on, vortex_on, trio_on, jokers_disabled) {
                                            let jade_rem = board.active_jade_count();
                                            let bag_j = ascension.bag.joker_count();
                                            let (_b, _m, total, _cg, _pen, speed_ok, forge_hit, seq_done) =
                                                ascension.score_move(&mv, jade_rem, 0, bag_j, &meta);
                                            if seq_done {
                                                sounds.play_sequence_complete();
                                                ascension.active_sequence = AscensionRun::roll_sequence(&mut ui_rng, ascension.act);
                                            }
                                            if forge_hit {
                                                let _ = board.transform_free_tiles(TileMaterial::Gold, 1, None);
                                            }
                                            meta.best_combo = meta.best_combo.max(ascension.combo_mult);
                                            meta.best_single_move = meta.best_single_move.max(total);
                                            meta.best_jade_held = meta.best_jade_held.max(jade_rem as usize);
                                            if mv.specs.iter().any(|s| s.material == TileMaterial::Gold) {
                                                meta.total_gold_pairs += 1;
                                            }
                                            if mv.is_triplet || mv.specs.len() >= 3 {
                                                meta.total_triplets += 1;
                                            }
                                            if speed_ok {
                                                meta.total_speed_pairs += 1;
                                            }
                                            selected = None;
                                            hint_pair = None;
                                            format!("FOUDRE : +{total} pts !")
                                        } else {
                                            "FOUDRE !".to_string()
                                        }
                                    } else {
                                        "Aucune paire libre !".to_string()
                                    }
                                } else {
                                    ascension.score += 180;
                                    "FOUDRE : +180 pts !".to_string()
                                }
                            }
                            SpellKind::PluiePieces => {
                                let sp_cnt = if is_architect {
                                    architect_board.special_material_count()
                                } else {
                                    board.special_material_count()
                                } as i32;
                                let gain = 3 + sp_cnt;
                                ascension.coins += gain;
                                FlyingToken::spawn_coins(&mut flying_tokens, sw * 0.5, sh * 0.48, 82.0, 74.0, (gain as usize).min(10));
                                format!("PLUIE : +{gain} Pieces !")
                            }
                            SpellKind::TempoInfini => {
                                ascension.combo_mult += 3;
                                ascension.speed_timer = ascension.speed_max;
                                meta.best_combo = meta.best_combo.max(ascension.combo_mult);
                                format!("TEMPO : Combo x{} !", ascension.combo_mult)
                            }
                            SpellKind::EclipseRouge => {
                                ascension.eclipse_next_move = true;
                                "ECLIPSE ROUGE : Prochain coup x3 !".to_string()
                            }
                            SpellKind::AlignementZen => {
                                ascension.align_zen_moves = ascension.align_zen_moves.saturating_add(3);
                                "ALIGNEMENT ZEN : Miroir 3 coups !".to_string()
                            }
                            SpellKind::BriseBoss => {
                                ascension.boss_neutralized = true;
                                ascension.boss_hurt_flash = 1.0;
                                ascension.boss_taunt = "\"Mon pouvoir... brise !\"".to_string();
                                "BOSS NEUTRALISE !".to_string()
                            }
                            SpellKind::ForgeAstrale => {
                                if let Some((_t, lv)) = ascension.talismans.iter_mut().find(|(_, lv)| *lv < 3) {
                                    *lv += 1;
                                    format!("FORGE : Talisman Niv.{} !", *lv)
                                } else {
                                    ascension.coins += 6;
                                    "FORGE : +6 Pieces (max) !".to_string()
                                }
                            }
                            SpellKind::OndeDeChoc => {
                                if !is_architect {
                                    ascension.combo_mult += 2;
                                    let mut cleared_pts = 0i64;
                                    let mut hits = 0usize;
                                    for _ in 0..2 {
                                        if let Some((a, b)) = board.best_free_pair_ext(mirror_on, vortex_on, jokers_disabled) {
                                            if let Some(mv) = board.remove_pair_ext(a, b, mirror_on, vortex_on, trio_on, jokers_disabled) {
                                                let jade_rem = board.active_jade_count();
                                                let bag_j = ascension.bag.joker_count();
                                                let (_b, _m, tot, _cg, _pen, _sp, _fh, seq_done) =
                                                    ascension.score_move(&mv, jade_rem, 0, bag_j, &meta);
                                                if seq_done {
                                                    sounds.play_sequence_complete();
                                                    ascension.active_sequence = AscensionRun::roll_sequence(&mut ui_rng, ascension.act);
                                                }
                                                cleared_pts += tot;
                                                hits += 1;
                                            }
                                        }
                                    }
                                    selected = None;
                                    hint_pair = None;
                                    format!("ONDE DE CHOC ({hits} paires) : +{cleared_pts} !")
                                } else {
                                    ascension.combo_mult += 2;
                                    ascension.score += 360;
                                    "ONDE DE CHOC : +360 pts !".to_string()
                                }
                            }
                            SpellKind::VoeuImperial => {
                                ascension.voeu_double_talismans = true;
                                "VOEU IMPERIAL : Talismans x2 !".to_string()
                            }
                        };
                        meta.best_coins = meta.best_coins.max(ascension.coins);
                        collect_new_unlocks(&before_u, &meta, &mut pending_unlock_recap, &mut unlock_banner);
                        save::save_state(&settings, sounds.enabled, &meta);
                        floating_texts.push(FloatingText::new(cast_msg, sw * 0.5, sh * 0.34, sp.accent(), 28.0));
                        if !is_architect {
                            if let Some(reason) = ascension.check_board_deadlock_reason(&board) {
                                ascension.run_lost = true;
                                ascension.loss_reason = reason.to_string();
                                modal_grace = 0.75;
                                sounds.play_error();
                                save::clear_active_run();
                                saved_run_summary = None;
                                if !pending_unlock_recap.is_empty() && !recap_active {
                                    recap_active = true;
                                    recap_index = 0;
                                    recap_anim_t = 0.0;
                                    recap_grace = 0.55;
                                    recap_after_exit = None;
                                }
                            } else {
                                saved_run_summary = persist_ascension_run(
                                    save::SavedAscensionPhase::Playing,
                                    &ascension,
                                    &board,
                                    &architect_board,
                                );
                            }
                        } else if !ascension.run_lost {
                            saved_run_summary = persist_ascension_run(
                                save::SavedAscensionPhase::Playing,
                                &ascension,
                                &board,
                                &architect_board,
                            );
                        }
                    }
                }

                // Per-frame deadlock safety net (covers resumed or edge-case states)
                if !is_architect && !input_blocked {
                    if let Some(reason) = ascension.check_board_deadlock_reason(&board) {
                        ascension.run_lost = true;
                        ascension.loss_reason = reason.to_string();
                        modal_grace = 0.75;
                        sounds.play_error();
                        save::clear_active_run();
                        saved_run_summary = None;
                        if !pending_unlock_recap.is_empty() && !recap_active {
                            recap_active = true;
                            recap_index = 0;
                            recap_anim_t = 0.0;
                            recap_grace = 0.55;
                            recap_after_exit = None;
                        }
                    }
                }

                // Live Step-by-Step Calculation Stage Banner (Mode Lent / Rapide)
                draw_calc_stage_banner(
                    &ascension,
                    settings.fast_scoring,
                    sw,
                    top_h + boss_strip_h + 6.0,
                    portrait_asc || compact_asc,
                );

                // Dramatic Boss Entrance Banner (1.8s when entering Round 3)
                if let Some(boss) = ascension.boss {
                    if ascension.boss_intro_timer > 0.0 && !input_blocked {
                        let a = (ascension.boss_intro_timer / 0.5).clamp(0.0, 1.0);
                        let bw = (sw - 40.0).min(640.0);
                        let bh = 112.0;
                        let bx = (sw - bw) * 0.5;
                        let by = (sh - bh) * 0.42;
                        draw_rectangle(bx, by, bw, bh, Color::new(0.18, 0.04, 0.04, 0.94 * a));
                        draw_rectangle_lines(bx, by, bw, bh, 3.5, Color::new(boss.aura_color().r, boss.aura_color().g, boss.aura_color().b, a));
                        assets.draw_boss_emblem(
                            MetaProgress::boss_id(boss),
                            Rect::new(bx + 18.0, by + 20.0, 72.0, 72.0),
                            Color::new(1.0, 1.0, 1.0, a),
                        );
                        draw_text(
                            &format!("BOSS : {}", boss.persona_name()),
                            bx + 106.0,
                            by + 44.0,
                            if portrait_asc { 24.0 } else { 30.0 },
                            Color::new(1.0, 0.86, 0.42, a),
                        );
                        draw_wrapped_text(
                            &boss.description(),
                            bx + 106.0,
                            by + 74.0,
                            bw - 122.0,
                            if portrait_asc { 16.0 } else { 19.0 },
                            22.0,
                            Color::new(1.0, 0.92, 0.86, a),
                        );
                    }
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

                let shuffle_tax = if matches!(ascension.active_boss(), Some(BossKind::TaxeImperiale)) {
                    3
                } else {
                    0
                };
                let shuffle_lbl = if shuffle_tax > 0 {
                    format!("Mel. ({shuffle_tax} P)")
                } else {
                    "Melanger".to_string()
                };

                let asc_btns = if portrait_asc {
                    let g = 6.0;
                    let x0 = 12.0;
                    let w = (sw - 24.0 - g * 2.0) / 3.0;
                    let y0 = sh - bottom_h + 8.0;
                    let h = 34.0;
                    draw_zoom_controls(12.0, y0 + h + 6.0, &mut view_zoom, &mut view_pan, !input_blocked && !is_architect);
                    let w2 = (sw - 168.0 - g) * 0.5;
                    [
                        Rect::new(x0, y0, w, h),
                        Rect::new(x0 + w + g, y0, w, h),
                        Rect::new(156.0, y0 + h + 6.0, w2, h),
                        Rect::new(156.0 + w2 + g, y0 + h + 6.0, w2, h),
                        Rect::new(x0 + (w + g) * 2.0, y0, w, h),
                    ]
                } else if compact_asc {
                    let y0 = sh - bottom_h + 7.0;
                    draw_zoom_controls(10.0, y0, &mut view_zoom, &mut view_pan, !input_blocked && !is_architect);
                    let gap = 6.0;
                    let left_x = 156.0;
                    let avail = sw - left_x - 10.0;
                    let w = ((avail - gap * 4.0) / 5.0).clamp(56.0, 160.0);
                    [
                        Rect::new(left_x, y0, w, 34.0),
                        Rect::new(left_x + w + gap, y0, w, 34.0),
                        Rect::new(left_x + (w + gap) * 2.0, y0, w, 34.0),
                        Rect::new(left_x + (w + gap) * 3.0, y0, w, 34.0),
                        Rect::new(left_x + (w + gap) * 4.0, y0, w, 34.0),
                    ]
                } else {
                    let by = sh - bottom_h + 11.0;
                    draw_zoom_controls(18.0, by + 8.0, &mut view_zoom, &mut view_pan, !input_blocked && !is_architect);
                    let gap = 12.0;
                    let btn_w = ((sw - 210.0 - gap * 4.0) / 5.0).clamp(112.0, 168.0);
                    let start_x = (sw - (btn_w * 5.0 + gap * 4.0)) * 0.5 + 64.0;
                    [
                        Rect::new(start_x, by, btn_w, 50.0),
                        Rect::new(start_x + btn_w + gap, by, btn_w, 50.0),
                        Rect::new(start_x + (btn_w + gap) * 2.0, by, btn_w, 50.0),
                        Rect::new(start_x + (btn_w + gap) * 3.0, by, btn_w, 50.0),
                        Rect::new(start_x + (btn_w + gap) * 4.0, by, btn_w, 50.0),
                    ]
                };

                let mut b_hint = Button::new(asc_btns[0], "Indice", Color::from_rgba(38, 108, 118, 255));
                b_hint.enabled = !is_architect
                    && avail_pairs_count > 0
                    && !ascension.level_won
                    && !ascension.pending_win_celebration
                    && !ascension.run_lost
                    && !input_blocked;
                if b_hint.draw_and_check() {
                    sounds.play_ui_click();
                    hint_pair = board.find_hint_ext(mirror_on, vortex_on, jokers_disabled);
                }

                let mut b_shuf = Button::new(asc_btns[1], shuffle_lbl, Color::from_rgba(126, 92, 36, 255));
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
                        board.shuffle_remaining_ext(mirror_on, vortex_on, jokers_disabled);
                        selected = None;
                        hint_pair = None;
                    }
                    saved_run_summary = persist_ascension_run(
                        save::SavedAscensionPhase::Playing,
                        &ascension,
                        &board,
                        &architect_board,
                    );
                }

                draw_radio_button(asc_btns[2], &mut sounds, !input_blocked);

                let mut b_menu = Button::new(asc_btns[3], "Menu", Color::from_rgba(48, 82, 98, 255));
                b_menu.enabled = !input_blocked;
                if b_menu.draw_and_check() {
                    sounds.play_ui_click();
                    if !ascension.run_lost {
                        saved_run_summary = persist_ascension_run(
                            save::SavedAscensionPhase::Playing,
                            &ascension,
                            &board,
                            &architect_board,
                        );
                        unlock_banner = Some(("Partie sauvegardee !".to_string(), 2.2));
                    }
                    if !pending_unlock_recap.is_empty() {
                        recap_active = true;
                        recap_index = 0;
                        recap_anim_t = 0.0;
                        recap_grace = 0.35;
                        recap_after_exit = Some(GameState::Menu);
                    } else {
                        state = GameState::Menu;
                    }
                }

                let mut b_end = Button::new(asc_btns[4], "Terminer", Color::from_rgba(148, 46, 46, 255));
                b_end.enabled = !input_blocked;
                if b_end.draw_and_check() {
                    sounds.play_ui_click();
                    modal = ActiveModal::Confirm(ConfirmAction::EndAscensionRun);
                }

                if ascension.run_complete_modal && !input_blocked {
                    let mw = (sw - 24.0).min(760.0);
                    let mh = if sh < 440.0 { 250.0 } else { 288.0 };
                    let my_box = (sh - mh) * 0.5;
                    let mx_box = (sw - mw) * 0.5;
                    draw_rectangle(mx_box, my_box, mw, mh, Color::from_rgba(16, 36, 26, 248));
                    draw_rectangle_lines(mx_box, my_box, mw, mh, 4.0, Color::from_rgba(255, 214, 72, 255));
                    draw_centered_wrapped_text(
                        "VICTOIRE ! Boss Final vaincu !",
                        sw * 0.5,
                        my_box + 46.0,
                        mw - 32.0,
                        if mw < 420.0 { 26.0 } else { 36.0 },
                        38.0,
                        Color::from_rgba(255, 224, 102, 255),
                    );
                    draw_centered_wrapped_text(
                        &format!("Score : {} / {}", ascension.score, ascension.target),
                        sw * 0.5,
                        my_box + 90.0,
                        mw - 32.0,
                        if mw < 420.0 { 20.0 } else { 25.0 },
                        26.0,
                        Color::from_rgba(214, 242, 220, 255),
                    );
                    draw_centered_wrapped_text(
                        "Set Trio d'Or debloque ! Pousser votre build en Mode Infini ?",
                        sw * 0.5,
                        my_box + 130.0,
                        mw - 36.0,
                        if mw < 420.0 { 17.0 } else { 22.0 },
                        24.0,
                        Color::from_rgba(222, 186, 255, 245),
                    );
                    let gap_b = 12.0;
                    let bw = ((mw - 40.0 - gap_b) * 0.5).min(262.0);
                    let bx = sw * 0.5 - bw - gap_b * 0.5;
                    let mut endless_btn = Button::new(
                        Rect::new(bx, my_box + mh - 70.0, bw, 50.0),
                        "Mode Infini",
                        Color::from_rgba(128, 56, 178, 255),
                    );
                    let mut menu_btn = Button::new(
                        Rect::new(bx + bw + gap_b, my_box + mh - 70.0, bw, 50.0),
                        "Menu",
                        Color::from_rgba(104, 52, 52, 255),
                    );
                    endless_btn.enabled = modal_grace <= 0.0;
                    menu_btn.enabled = modal_grace <= 0.0;
                    if endless_btn.draw_and_check() {
                        sounds.play_ui_click();
                        ascension.endless_mode = true;
                        ascension.run_complete_modal = false;
                        ascension.record_shop_discoveries(&mut meta);
                        save::save_state(&settings, sounds.enabled, &meta);
                        saved_run_summary = persist_ascension_run(
                            save::SavedAscensionPhase::Shop,
                            &ascension,
                            &board,
                            &architect_board,
                        );
                        state = GameState::Shop;
                    }
                    if menu_btn.draw_and_check() {
                        sounds.play_ui_click();
                        save::clear_active_run();
                        saved_run_summary = None;
                        state = GameState::Menu;
                    }
                } else if ascension.level_won && !input_blocked {
                    let mw = (sw - 24.0).min(740.0);
                    let mh = if sh < 440.0 { 232.0 } else { 262.0 };
                    let my_box = (sh - mh) * 0.5;
                    let mx_box = (sw - mw) * 0.5;
                    draw_rectangle(mx_box, my_box, mw, mh, Color::from_rgba(16, 36, 26, 245));
                    draw_rectangle_lines(mx_box, my_box, mw, mh, 3.5, Color::from_rgba(255, 214, 92, 255));
                    let msg = if ascension.boss.is_some() {
                        format!("Boss de l'Acte {} vaincu !", ascension.act)
                    } else {
                        format!("Acte {} - Manche {} reussie !", ascension.act, ascension.round_in_act)
                    };
                    draw_centered_wrapped_text(
                        &msg,
                        sw * 0.5,
                        my_box + 46.0,
                        mw - 32.0,
                        if mw < 420.0 { 24.0 } else { 34.0 },
                        36.0,
                        Color::from_rgba(255, 224, 110, 255),
                    );
                    draw_centered_wrapped_text(
                        &format!("Score : {} / {}", ascension.score, ascension.target),
                        sw * 0.5,
                        my_box + 90.0,
                        mw - 32.0,
                        if mw < 420.0 { 20.0 } else { 25.0 },
                        26.0,
                        Color::from_rgba(210, 238, 216, 255),
                    );
                    draw_centered_wrapped_text(
                        &ascension.last_payout_summary,
                        sw * 0.5,
                        my_box + 128.0,
                        mw - 32.0,
                        if mw < 420.0 { 17.0 } else { 22.0 },
                        24.0,
                        Color::from_rgba(255, 218, 86, 255),
                    );

                    let gap_b = 12.0;
                    let bw = ((mw - 40.0 - gap_b) * 0.5).min(240.0);
                    let bx = sw * 0.5 - bw - gap_b * 0.5;
                    let mut shop_btn = Button::new(
                        Rect::new(bx, my_box + mh - 68.0, bw, 50.0),
                        "Boutique",
                        Color::from_rgba(38, 124, 78, 255),
                    );
                    let mut menu_btn = Button::new(
                        Rect::new(bx + bw + gap_b, my_box + mh - 68.0, bw, 50.0),
                        "Menu",
                        Color::from_rgba(48, 82, 98, 255),
                    );
                    shop_btn.enabled = modal_grace <= 0.0;
                    menu_btn.enabled = modal_grace <= 0.0;
                    if shop_btn.draw_and_check() {
                        sounds.play_ui_click();
                        ascension.record_shop_discoveries(&mut meta);
                        save::save_state(&settings, sounds.enabled, &meta);
                        saved_run_summary = persist_ascension_run(
                            save::SavedAscensionPhase::Shop,
                            &ascension,
                            &board,
                            &architect_board,
                        );
                        state = GameState::Shop;
                    }
                    if menu_btn.draw_and_check() {
                        sounds.play_ui_click();
                        saved_run_summary = persist_ascension_run(
                            save::SavedAscensionPhase::Playing,
                            &ascension,
                            &board,
                            &architect_board,
                        );
                        unlock_banner = Some(("Partie sauvegardee !".to_string(), 2.2));
                        state = GameState::Menu;
                    }
                } else if ascension.run_lost && !input_blocked {
                    let mw = (sw - 24.0).min(660.0);
                    let my_box = (sh - 206.0) * 0.5;
                    let mx_box = (sw - mw) * 0.5;
                    draw_rectangle(mx_box, my_box, mw, 206.0, Color::from_rgba(38, 18, 18, 245));
                    draw_rectangle_lines(mx_box, my_box, mw, 206.0, 3.5, Color::from_rgba(220, 86, 76, 255));
                    let reason = if ascension.loss_reason.is_empty() {
                        "Score insuffisant"
                    } else {
                        ascension.loss_reason.as_str()
                    };
                    draw_centered_wrapped_text(
                        &format!("Fin de partie - {reason}"),
                        sw * 0.5,
                        my_box + 56.0,
                        mw - 32.0,
                        if mw < 420.0 { 20.0 } else { 28.0 },
                        30.0,
                        Color::from_rgba(255, 190, 180, 255),
                    );

                    let gap_b = 12.0;
                    let bw = ((mw - 40.0 - gap_b) * 0.5).min(210.0);
                    let bx = sw * 0.5 - bw - gap_b * 0.5;
                    let mut retry_btn = Button::new(
                        Rect::new(bx, my_box + 126.0, bw, 48.0),
                        "Rejouer",
                        Color::from_rgba(148, 58, 42, 255),
                    );
                    let mut menu_btn = Button::new(
                        Rect::new(bx + bw + gap_b, my_box + 126.0, bw, 48.0),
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
                        "Aucune paire libre - Utilisez un Sort !"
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
                let compact_sh = layout.phone_mode || sw < 1040.0 || sh < 520.0;
                let portrait_sh = layout.portrait;
                let top_h = if portrait_sh { 84.0 } else if compact_sh { 48.0 } else { 80.0 };
                draw_top_bar_bg(sw, top_h);

                let slot_info = format!(
                    "Tal: {}/4 | Sc: {}/2 | Srt: {}/{}",
                    ascension.talismans.len(),
                    ascension.seals.len(),
                    ascension.spells.len(),
                    ascension.max_spell_slots()
                );

                if portrait_sh {
                    // Row 1: Boutique title + 4 compact right-aligned nav buttons (never colliding with coins!)
                    let bgap = 4.0;
                    let bw = ((sw - 114.0 - bgap * 3.0) / 4.0).clamp(40.0, 56.0);
                    let bh = 30.0;
                    let x_m = sw - 8.0 - bw;
                    let x_s = x_m - bgap - bw;
                    let x_i = x_s - bgap - bw;
                    let x_c = x_i - bgap - bw;
                    let mut title_fs = 20.0f32;
                    while title_fs > 15.0
                        && measure_text("Boutique", None, title_fs as u16, 1.0).width > x_c - 16.0
                    {
                        title_fs -= 1.0;
                    }
                    draw_text(
                        "Boutique",
                        10.0,
                        30.0,
                        title_fs,
                        Color::from_rgba(255, 214, 92, 255),
                    );
                    let b_coll = Button::new(Rect::new(x_c, 8.0, bw, bh), "Cod.", Color::from_rgba(108, 62, 128, 255));
                    let b_info = Button::new(Rect::new(x_i, 8.0, bw, bh), "Fam.", Color::from_rgba(42, 86, 108, 255));
                    let b_set = Button::new(Rect::new(x_s, 8.0, bw, bh), "Par.", Color::from_rgba(88, 78, 54, 255));
                    let b_menu = Button::new(Rect::new(x_m, 8.0, bw, bh), "Menu", Color::from_rgba(48, 82, 98, 255));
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
                        saved_run_summary = persist_ascension_run(
                            save::SavedAscensionPhase::Shop,
                            &ascension,
                            &board,
                            &architect_board,
                        );
                        unlock_banner = Some(("Partie sauvegardee !".to_string(), 2.2));
                        if !pending_unlock_recap.is_empty() {
                            recap_active = true;
                            recap_index = 0;
                            recap_anim_t = 0.0;
                            recap_grace = 0.35;
                            recap_after_exit = Some(GameState::Menu);
                        } else {
                            state = GameState::Menu;
                        }
                    }

                    // Row 2: Prominent golden Coins badge + auto-fitted slot summary
                    let coin_txt = format!("{} P", ascension.coins);
                    let coin_fs = 18.0f32;
                    let cd = measure_text(&coin_txt, None, coin_fs as u16, 1.0);
                    let coin_w = cd.width + 32.0;
                    draw_rectangle(10.0, 46.0, coin_w, 28.0, Color::from_rgba(222, 168, 28, 250));
                    draw_rectangle_lines(10.0, 46.0, coin_w, 28.0, 1.8, Color::from_rgba(255, 232, 138, 255));
                    draw_circle(22.0, 60.0, 7.0, Color::from_rgba(148, 92, 12, 235));
                    draw_text("P", 18.5, 64.5, 13.0, Color::from_rgba(255, 232, 128, 255));
                    draw_text(&coin_txt, 33.0, 66.0, coin_fs, Color::from_rgba(18, 16, 12, 255));

                    let sx = 10.0 + coin_w + 10.0;
                    let max_sw = (sw - sx - 10.0).max(40.0);
                    let mut slot_fs = 15.0f32;
                    while slot_fs > 11.0
                        && measure_text(&slot_info, None, slot_fs as u16, 1.0).width > max_sw
                    {
                        slot_fs -= 1.0;
                    }
                    draw_text(
                        &slot_info,
                        sx,
                        65.0,
                        slot_fs,
                        Color::from_rgba(220, 236, 224, 248),
                    );
                } else if compact_sh {
                    let bh = 32.0;
                    let by = (top_h - bh) * 0.5;
                    let w_btn = if sw < 760.0 { 48.0 } else { 56.0 };
                    let g = 5.0;
                    let x_m = sw - w_btn - 8.0;
                    let x_s = x_m - g - w_btn;
                    let x_i = x_s - g - w_btn;
                    let x_c = x_i - g - w_btn;

                    let title_lbl = "Boutique";
                    let title_fs = 20.0f32;
                    draw_text(title_lbl, 10.0, 31.0, title_fs, Color::from_rgba(255, 214, 92, 255));
                    let tw = measure_text(title_lbl, None, title_fs as u16, 1.0).width;

                    let coin_txt = format!("{} P", ascension.coins);
                    let coin_fs = 17.0f32;
                    let cd = measure_text(&coin_txt, None, coin_fs as u16, 1.0);
                    let cx = 10.0 + tw + 10.0;
                    let coin_w = cd.width + 28.0;
                    draw_rectangle(cx, 11.0, coin_w, 26.0, Color::from_rgba(222, 168, 28, 250));
                    draw_rectangle_lines(cx, 11.0, coin_w, 26.0, 1.6, Color::from_rgba(255, 232, 138, 255));
                    draw_circle(cx + 11.0, 24.0, 6.0, Color::from_rgba(148, 92, 12, 235));
                    draw_text("P", cx + 7.5, 28.0, 12.0, Color::from_rgba(255, 232, 128, 255));
                    draw_text(&coin_txt, cx + 21.0, 30.0, coin_fs, Color::from_rgba(18, 16, 12, 255));

                    let sx = cx + coin_w + 10.0;
                    let max_sw = x_c - sx - 8.0;
                    if max_sw >= 90.0 {
                        let mut slot_fs = 14.0f32;
                        while slot_fs > 11.0
                            && measure_text(&slot_info, None, slot_fs as u16, 1.0).width > max_sw
                        {
                            slot_fs -= 1.0;
                        }
                        draw_text(
                            &slot_info,
                            sx,
                            30.0,
                            slot_fs,
                            Color::from_rgba(220, 236, 224, 248),
                        );
                    }

                    let b_coll = Button::new(Rect::new(x_c, by, w_btn, bh), "Cod.", Color::from_rgba(108, 62, 128, 255));
                    let b_info = Button::new(Rect::new(x_i, by, w_btn, bh), "Fam.", Color::from_rgba(42, 86, 108, 255));
                    let b_set = Button::new(Rect::new(x_s, by, w_btn, bh), if sw < 760.0 { "Par." } else { "Param." }, Color::from_rgba(88, 78, 54, 255));
                    let b_menu = Button::new(Rect::new(x_m, by, w_btn, bh), "Menu", Color::from_rgba(48, 82, 98, 255));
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
                        saved_run_summary = persist_ascension_run(
                            save::SavedAscensionPhase::Shop,
                            &ascension,
                            &board,
                            &architect_board,
                        );
                        unlock_banner = Some(("Partie sauvegardee !".to_string(), 2.2));
                        if !pending_unlock_recap.is_empty() {
                            recap_active = true;
                            recap_index = 0;
                            recap_anim_t = 0.0;
                            recap_grace = 0.35;
                            recap_after_exit = Some(GameState::Menu);
                        } else {
                            state = GameState::Menu;
                        }
                    }
                } else {
                    let title = format!("Boutique - {} P", ascension.coins);
                    draw_text(
                        &title,
                        22.0,
                        50.0,
                        30.0,
                        Color::from_rgba(255, 214, 92, 255),
                    );
                    draw_text(&slot_info, sw - 788.0, 48.0, 20.0, Color::from_rgba(220, 236, 224, 248));
                    let bh = 40.0;
                    let by = (top_h - bh) * 0.5;
                    let (w_c, w_i, w_s, w_m, g) = (110.0, 104.0, 122.0, 118.0, 10.0);
                    let x_m = sw - w_m - 12.0;
                    let x_s = x_m - g - w_s;
                    let x_i = x_s - g - w_i;
                    let x_c = x_i - g - w_c;
                    let b_coll = Button::new(Rect::new(x_c, by, w_c, bh), "Collection", Color::from_rgba(108, 62, 128, 255));
                    let b_info = Button::new(Rect::new(x_i, by, w_i, bh), "Familles", Color::from_rgba(42, 86, 108, 255));
                    let b_set = Button::new(Rect::new(x_s, by, w_s, bh), "Parametres", Color::from_rgba(88, 78, 54, 255));
                    let b_menu = Button::new(Rect::new(x_m, by, w_m, bh), "Menu", Color::from_rgba(48, 82, 98, 255));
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
                        saved_run_summary = persist_ascension_run(
                            save::SavedAscensionPhase::Shop,
                            &ascension,
                            &board,
                            &architect_board,
                        );
                        unlock_banner = Some(("Partie sauvegardee !".to_string(), 2.2));
                        if !pending_unlock_recap.is_empty() {
                            recap_active = true;
                            recap_index = 0;
                            recap_anim_t = 0.0;
                            recap_grace = 0.35;
                            recap_after_exit = Some(GameState::Menu);
                        } else {
                            state = GameState::Menu;
                        }
                    }
                }

                let (g_cnt, j_cnt, k_cnt) = ascension.bag.material_counts();
                let max_tal = ascension.max_talisman_slots();
                let max_seal = ascension.max_seal_slots();
                let power_slots = max_tal + max_seal;
                let max_sp = ascension.max_spell_slots().max(ascension.spells.len());
                let (tray_x, sp_tray_x, tray_y, tray_tw, tray_th, tray_gap, cards_top) = if portrait_sh {
                    // Compact boss line + clickable Sac button + unified auto-fitted Power & Spells trays
                    let up_id = MetaProgress::boss_id(ascension.upcoming_boss);
                    let up_def = meta.boss_defeats(up_id);
                    assets.draw_boss_emblem(
                        up_id,
                        Rect::new(10.0, top_h + 4.0, 26.0, 26.0),
                        WHITE,
                    );
                    if up_def > 0 {
                        draw_star_5(34.0, top_h + 8.0, 5.5, 2.5, Color::from_rgba(255, 220, 68, 255));
                    }
                    let boss_lbl = if up_def > 0 {
                        format!("Boss A{}: {} [x{up_def}]", ascension.act, ascension.upcoming_boss.persona_name())
                    } else {
                        format!("Boss A{}: {}", ascension.act, ascension.upcoming_boss.persona_name())
                    };
                    let max_lbl_w = (sw - 122.0).max(100.0);
                    let mut bl_fs = 14.0f32;
                    while bl_fs > 11.0 && measure_text(&boss_lbl, None, bl_fs as u16, 1.0).width > max_lbl_w {
                        bl_fs -= 1.0;
                    }
                    draw_text(
                        &boss_lbl,
                        42.0,
                        top_h + 22.0,
                        bl_fs,
                        Color::from_rgba(255, 198, 174, 245),
                    );
                    let b_sac = Button::new(
                        Rect::new(sw - 72.0, top_h + 4.0, 62.0, 28.0),
                        "Sac",
                        Color::from_rgba(32, 98, 72, 255),
                    );
                    if b_sac.draw_and_check() && !input_blocked {
                        sounds.play_ui_click();
                        selected_workshop_digit = None;
                        modal = ActiveModal::BagWorkshop;
                    }
                    let total_slots = power_slots + max_sp;
                    let gap = if total_slots >= 10 && sw < 420.0 { 2.0f32 } else { 3.0f32 };
                    let total_gaps = (power_slots.saturating_sub(1) + max_sp.saturating_sub(1)) as f32;
                    let fixed_overhead = 16.0 + 14.0 + 10.0 + total_gaps * gap;
                    let tw = ((sw - fixed_overhead) / total_slots as f32).clamp(20.0, 42.0);
                    let th = (tw * 1.24).clamp(28.0, 50.0);
                    let power_exact_w = power_tray_width(max_tal, max_seal, tw, gap);
                    let spell_exact_w = spells_tray_width(max_sp, tw, gap);
                    let combined_w = power_exact_w + 10.0 + spell_exact_w;
                    let tx = ((sw - combined_w) * 0.5).max(8.0);
                    let ty = top_h + 48.0;
                    let sell_h = if tw < 38.0 { 24.0 } else { 28.0 };
                    (tx, tx + power_exact_w + 10.0, ty, tw, th, gap, ty + th + sell_h + 6.0)
                } else if compact_sh {
                    let up_id = MetaProgress::boss_id(ascension.upcoming_boss);
                    let up_def = meta.boss_defeats(up_id);
                    assets.draw_boss_emblem(
                        up_id,
                        Rect::new(10.0, top_h + 8.0, 32.0, 32.0),
                        WHITE,
                    );
                    if up_def > 0 {
                        draw_star_5(39.0, top_h + 12.0, 6.2, 2.8, Color::from_rgba(255, 220, 68, 255));
                    }
                    let boss_lbl = if up_def > 0 {
                        format!("Boss A{}: {} [x{up_def}]", ascension.act, ascension.upcoming_boss.persona_name())
                    } else {
                        format!("Boss A{}: {}", ascension.act, ascension.upcoming_boss.persona_name())
                    };
                    let mut bl_fs = 14.0f32;
                    while bl_fs > 11.0 && measure_text(&boss_lbl, None, bl_fs as u16, 1.0).width > 186.0 {
                        bl_fs -= 1.0;
                    }
                    draw_text(
                        &boss_lbl,
                        48.0,
                        top_h + 22.0,
                        bl_fs,
                        Color::from_rgba(255, 184, 162, 245),
                    );
                    let b_sac = Button::new(
                        Rect::new(48.0, top_h + 28.0, 184.0, 24.0),
                        format!("Sac: {}Or {}Jd {}Jk", g_cnt, j_cnt, k_cnt),
                        Color::from_rgba(32, 98, 72, 255),
                    );
                    if b_sac.draw_and_check() && !input_blocked {
                        sounds.play_ui_click();
                        selected_workshop_digit = None;
                        modal = ActiveModal::BagWorkshop;
                    }
                    let tray_avail = (sw - 8.0 - 244.0).max(180.0);
                    let gap = 3.0f32;
                    let total_slots = power_slots + max_sp;
                    let total_gaps = (power_slots.saturating_sub(1) + max_sp.saturating_sub(1)) as f32;
                    let fixed_overhead = 14.0 + 10.0 + total_gaps * gap;
                    let tw = ((tray_avail - fixed_overhead) / total_slots as f32).clamp(20.0, 38.0);
                    let th = (tw * 1.18).clamp(28.0, 44.0);
                    let power_exact_w = power_tray_width(max_tal, max_seal, tw, gap);
                    let spell_exact_w = spells_tray_width(max_sp, tw, gap);
                    let combined_w = power_exact_w + 10.0 + spell_exact_w;
                    let tx = 244.0 + ((tray_avail - combined_w) * 0.5).max(0.0);
                    let ty = top_h + 16.0;
                    let sell_h = if tw < 38.0 { 24.0 } else { 28.0 };
                    (tx, tx + power_exact_w + 10.0, ty, tw, th, gap, ty + th + sell_h + 6.0)
                } else {
                    let b_sac = Button::new(
                        Rect::new(80.0, top_h + 12.0, 300.0, 32.0),
                        format!("Sac (52) : {}Or | {}Jd | {}/4 Jk", g_cnt, j_cnt, k_cnt),
                        Color::from_rgba(32, 98, 72, 255),
                    );
                    if b_sac.draw_and_check() && !input_blocked {
                        sounds.play_ui_click();
                        selected_workshop_digit = None;
                        modal = ActiveModal::BagWorkshop;
                    }
                    let min_tx = 396.0f32;
                    let tray_sep = 14.0f32;
                    let gap = 6.0f32;
                    let total_slots = power_slots + max_sp;
                    let total_gaps = (power_slots.saturating_sub(1) + max_sp.saturating_sub(1)) as f32;
                    let tray_avail = (sw - min_tx - 16.0).max(260.0);
                    let fixed_overhead = 14.0 + tray_sep + total_gaps * gap;
                    let tw = ((tray_avail - fixed_overhead) / total_slots as f32).clamp(32.0, 50.0);
                    let th = (tw * 1.32).clamp(44.0, 66.0);
                    let power_exact_w = power_tray_width(max_tal, max_seal, tw, gap);
                    let spell_exact_w = spells_tray_width(max_sp, tw, gap);
                    let combined_w = power_exact_w + tray_sep + spell_exact_w;
                    let tx = (sw - combined_w - 16.0).max(min_tx);

                    let up_id = MetaProgress::boss_id(ascension.upcoming_boss);
                    let up_def = meta.boss_defeats(up_id);
                    let up_best = meta.boss_best_score(up_id);
                    let boss_preview = if up_def > 0 {
                        format!(
                            "Boss (Acte {}) : {} [x{up_def}, Rec {}] ({})",
                            ascension.act,
                            ascension.upcoming_boss.persona_name(),
                            format_compact_score(up_best),
                            ascension.upcoming_boss.description()
                        )
                    } else {
                        format!(
                            "Boss (Acte {}) : {} ({})",
                            ascension.act,
                            ascension.upcoming_boss.persona_name(),
                            ascension.upcoming_boss.description()
                        )
                    };
                    assets.draw_boss_emblem(
                        up_id,
                        Rect::new(22.0, top_h + 14.0, 48.0, 48.0),
                        WHITE,
                    );
                    if up_def > 0 {
                        draw_star_5(66.0, top_h + 19.0, 8.2, 3.8, Color::from_rgba(255, 220, 68, 255));
                    }
                    draw_wrapped_text(
                        &boss_preview,
                        80.0,
                        top_h + 62.0,
                        (tx - 96.0).clamp(240.0, 560.0),
                        17.0,
                        21.0,
                        Color::from_rgba(255, 174, 152, 245),
                    );
                    (tx, tx + power_exact_w + tray_sep, top_h + 18.0, tw, th, gap, top_h + 128.0)
                };

                // Shop owned Power Tile Tray + Owned Spells Tray
                let (shop_tip, sold_any) = draw_power_tray(
                    &assets,
                    &mut ascension,
                    &sounds,
                    tray_x,
                    tray_y,
                    tray_tw,
                    tray_th,
                    tray_gap,
                    !input_blocked,
                    true,
                    0,
                    &mut drag_talisman,
                    &mut drag_seal,
                    &mut flying_tokens,
                );
                if shop_tip.is_some() {
                    pending_tooltip = shop_tip;
                }
                let (sp_shop_tip, sold_sp) = draw_shop_spells_tray(
                    &assets,
                    &mut ascension,
                    &sounds,
                    sp_tray_x,
                    tray_y,
                    tray_tw,
                    tray_th,
                    tray_gap,
                    !input_blocked,
                    &mut flying_tokens,
                );
                if sp_shop_tip.is_some() {
                    pending_tooltip = sp_shop_tip;
                }
                if sold_any || sold_sp {
                    let before_u = UnlockSnapshot::capture(&meta);
                    meta.best_coins = meta.best_coins.max(ascension.coins);
                    collect_new_unlocks(&before_u, &meta, &mut pending_unlock_recap, &mut unlock_banner);
                    save::save_state(&settings, sounds.enabled, &meta);
                    saved_run_summary = persist_ascension_run(
                        save::SavedAscensionPhase::Shop,
                        &ascension,
                        &board,
                        &architect_board,
                    );
                }

                // Act Roadmap strip (Wave 1 -> Wave 2 -> Wave 3 BOSS) + Skip Combat & Rollback Wave
                let roadmap_h = if portrait_sh { 54.0 } else if compact_sh { 34.0 } else { 42.0 };
                let roadmap_y = cards_top;
                let cards_top = cards_top + roadmap_h + 6.0;
                {
                    let (disp_act, cleared_in_act) = if ascension.round_in_act >= 3 {
                        (ascension.act + 1, 0usize)
                    } else {
                        (ascension.act, ascension.round_in_act)
                    };
                    let rx = if compact_sh || portrait_sh { 8.0 } else { 24.0 };
                    let rw = sw - rx * 2.0;
                    draw_rectangle(rx, roadmap_y, rw, roadmap_h, Color::from_rgba(14, 32, 24, 232));
                    draw_rectangle_lines(rx, roadmap_y, rw, roadmap_h, 1.5, Color::from_rgba(196, 174, 112, 185));

                    let (can_skip, _skip_act, skip_r, skip_reward_lbl) = ascension.skip_wave_info(&meta);
                    let can_rb = ascension.can_rollback_wave();
                    let rb_cost = ascension.rollback_wave_cost();

                    let action_w = if portrait_sh { rw - 12.0 } else { (rw * 0.44).clamp(240.0, 420.0) };
                    let nodes_w = if portrait_sh { rw - 12.0 } else { (rw - action_w - 20.0).max(200.0) };
                    let node_h = if portrait_sh { 22.0 } else { roadmap_h - 10.0 };
                    let node_y = roadmap_y + if portrait_sh { 4.0 } else { 5.0 };
                    let node_gap = 6.0;
                    let node_w = ((nodes_w - node_gap * 2.0) / 3.0).max(58.0);

                    for w_idx in 1..=3usize {
                        let nx = rx + 6.0 + (w_idx - 1) as f32 * (node_w + node_gap);
                        let nr = Rect::new(nx, node_y, node_w, node_h);
                        let is_done = w_idx <= cleared_in_act;
                        let is_next = w_idx == cleared_in_act + 1;
                        let is_boss = w_idx == 3;
                        let tgt = AscensionRun::target_for_round(disp_act, w_idx);
                        let bg = if is_done {
                            Color::from_rgba(26, 76, 48, 230)
                        } else if is_next && is_boss {
                            Color::from_rgba(116, 32, 34, 245)
                        } else if is_next {
                            Color::from_rgba(52, 68, 36, 245)
                        } else if is_boss {
                            Color::from_rgba(64, 24, 28, 215)
                        } else {
                            Color::from_rgba(24, 40, 34, 215)
                        };
                        let border = if is_next {
                            Color::from_rgba(255, 218, 86, 255)
                        } else if is_done {
                            Color::from_rgba(88, 224, 146, 220)
                        } else if is_boss {
                            Color::from_rgba(232, 92, 82, 200)
                        } else {
                            Color::from_rgba(112, 144, 126, 160)
                        };
                        draw_rectangle(nr.x, nr.y, nr.w, nr.h, bg);
                        draw_rectangle_lines(nr.x, nr.y, nr.w, nr.h, if is_next { 2.0 } else { 1.2 }, border);
                        let lbl = if is_boss {
                            format!("BOSS {}", format_compact_score(tgt))
                        } else if is_done {
                            format!("M{w_idx} OK")
                        } else {
                            format!("M{w_idx} {}", format_compact_score(tgt))
                        };
                        let mut fs = if portrait_sh || compact_sh { 12.0f32 } else { 15.0f32 };
                        while fs > 10.0 && measure_text(&lbl, None, fs as u16, 1.0).width > nr.w - 6.0 {
                            fs -= 1.0;
                        }
                        let ld = measure_text(&lbl, None, fs as u16, 1.0);
                        draw_text(
                            &lbl,
                            nr.x + (nr.w - ld.width) * 0.5,
                            nr.y + nr.h * 0.5 + fs * 0.34,
                            fs,
                            if is_boss {
                                Color::from_rgba(255, 206, 186, 255)
                            } else if is_done {
                                Color::from_rgba(144, 244, 182, 255)
                            } else {
                                WHITE
                            },
                        );
                    }

                    // Strategic buttons: Skip Combat (non-Boss trade-off) + Rollback Wave (1x/Act)
                    let act_y = if portrait_sh { roadmap_y + 28.0 } else { roadmap_y + 5.0 };
                    let act_h = if portrait_sh { 22.0 } else { roadmap_h - 10.0 };
                    let act_x0 = if portrait_sh { rx + 6.0 } else { rx + rw - action_w - 6.0 };
                    let skip_w = action_w * 0.58 - 4.0;
                    let rb_w = action_w * 0.42 - 2.0;

                    let skip_lbl = if can_skip {
                        format!("Skip M{skip_r} -> {skip_reward_lbl}")
                    } else {
                        "Boss non-skippable".to_string()
                    };
                    let mut skip_btn = Button::new(
                        Rect::new(act_x0, act_y, skip_w, act_h),
                        skip_lbl,
                        if can_skip {
                            Color::from_rgba(88, 66, 128, 255)
                        } else {
                            Color::from_rgba(58, 42, 46, 200)
                        },
                    );
                    skip_btn.enabled = !input_blocked && can_skip;
                    if skip_btn.draw_and_check() {
                        sounds.play_ui_click();
                        let before_u = UnlockSnapshot::capture(&meta);
                        if let Some(msg) = ascension.execute_skip_wave(&mut ui_rng, &mut meta) {
                            collect_new_unlocks(&before_u, &meta, &mut pending_unlock_recap, &mut unlock_banner);
                            save::save_state(&settings, sounds.enabled, &meta);
                            if ascension.starter == AscensionStarter::Architecte {
                                architect_board = ArchitectBoard::new(&ascension.bag, ui_rng.next_u64());
                                selected_hand = Some(0);
                            } else {
                                board = new_ascension_board(&ascension, &mut ui_rng);
                            }
                            saved_run_summary = persist_ascension_run(
                                save::SavedAscensionPhase::Playing,
                                &ascension,
                                &board,
                                &architect_board,
                            );
                            view_zoom = 1.0;
                            view_pan = Vec2::ZERO;
                            modal_grace = 0.0;
                            selected = None;
                            hint_pair = None;
                            floating_texts.clear();
                            flying_tokens.clear();
                            particles.clear();
                            shockwaves.clear();
                            floating_texts.push(FloatingText::new(
                                msg,
                                sw * 0.5,
                                sh * 0.34,
                                Color::from_rgba(218, 172, 255, 255),
                                26.0,
                            ));
                            state = GameState::Ascension;
                        }
                    }

                    let rb_lbl = if ascension.rollback_used_in_act {
                        "Rollback utilise".to_string()
                    } else if rb_cost == 0 {
                        format!("Rejouer M{} (Gratuit)", ascension.round_in_act)
                    } else {
                        format!("Rejouer M{} ({rb_cost}P)", ascension.round_in_act)
                    };
                    let mut rb_btn = Button::new(
                        Rect::new(act_x0 + skip_w + 6.0, act_y, rb_w, act_h),
                        rb_lbl,
                        if can_rb {
                            Color::from_rgba(38, 102, 118, 255)
                        } else {
                            Color::from_rgba(44, 52, 56, 195)
                        },
                    );
                    rb_btn.enabled = !input_blocked && can_rb;
                    if rb_btn.draw_and_check() {
                        sounds.play_shuffle();
                        if ascension.execute_rollback_wave(&mut ui_rng, &mut meta) {
                            save::save_state(&settings, sounds.enabled, &meta);
                            if ascension.starter == AscensionStarter::Architecte {
                                architect_board = ArchitectBoard::new(&ascension.bag, ui_rng.next_u64());
                                selected_hand = Some(0);
                            } else {
                                board = new_ascension_board(&ascension, &mut ui_rng);
                            }
                            saved_run_summary = persist_ascension_run(
                                save::SavedAscensionPhase::Playing,
                                &ascension,
                                &board,
                                &architect_board,
                            );
                            view_zoom = 1.0;
                            view_pan = Vec2::ZERO;
                            modal_grace = 0.0;
                            selected = None;
                            hint_pair = None;
                            floating_texts.clear();
                            flying_tokens.clear();
                            particles.clear();
                            shockwaves.clear();
                            floating_texts.push(FloatingText::new(
                                format!("ROLLBACK : Vague M{} !", ascension.round_in_act),
                                sw * 0.5,
                                sh * 0.34,
                                Color::from_rgba(124, 232, 248, 255),
                                26.0,
                            ));
                            state = GameState::Ascension;
                        }
                    }
                }

                let (bh, bottom_margin, bottom_pad) = if portrait_sh {
                    let bh = if sh < 620.0 { 42.0 } else { 48.0 };
                    let bm = 10.0;
                    (bh, bm, bh + bm + 12.0)
                } else if compact_sh {
                    (36.0, 8.0, 50.0)
                } else {
                    (52.0, 16.0, 80.0)
                };
                let card_count = ascension.shop_items.len().max(1);
                let full_talismans = ascension.talismans.len() >= ascension.max_talisman_slots();
                let full_seals = ascension.seals.len() >= ascension.max_seal_slots();
                let full_spells = ascension.spells.len() >= ascension.max_spell_slots();
                let max_tal_sell = ascension.max_talisman_sell_value();
                let max_seal_sell = ascension.max_seal_sell_value();
                let mut buy_idx: Option<usize> = None;

                if portrait_sh {
                    // 3 + 2 grid on portrait screens sized to always stay fully visible above the bottom bar
                    let card_gap = 7.0;
                    let avail_h = (sh - cards_top - bottom_pad - card_gap).max(210.0);
                    let row_h = (avail_h * 0.5).clamp(105.0, 250.0);
                    let row0_n = card_count.min(3);
                    let row0_w = (sw - 16.0 - card_gap * (row0_n - 1) as f32) / row0_n as f32;
                    let row1_n = card_count.saturating_sub(3);
                    let row1_w = row0_w;
                    let row1_total = row1_n as f32 * row1_w + row1_n.saturating_sub(1) as f32 * card_gap;
                    let row1_x0 = (sw - row1_total) * 0.5;
                    for (i, item) in ascension.shop_items.iter().enumerate() {
                        let rect = if i < 3 {
                            Rect::new(8.0 + i as f32 * (row0_w + card_gap), cards_top, row0_w, row_h)
                        } else {
                            let j = i - 3;
                            Rect::new(row1_x0 + j as f32 * (row1_w + card_gap), cards_top + row_h + card_gap, row1_w, row_h)
                        };
                        let sctx = ShopCardContext {
                            coins: ascension.coins,
                            talisman_slots_full: full_talismans,
                            seal_slots_full: full_seals,
                            spell_slots_full: full_spells,
                            max_talisman_sell: max_tal_sell,
                            max_seal_sell: max_seal_sell,
                            is_pending_replace: ascension.pending_replace_shop_idx == Some(i),
                        };
                        if item.draw_card(&assets, rect, sctx) && !input_blocked {
                            buy_idx = Some(i);
                        }
                    }
                } else {
                    let card_gap = if compact_sh { 7.0 } else { 14.0 };
                    let card_w = ((sw - if compact_sh { 16.0 } else { 48.0 } - card_gap * (card_count - 1) as f32) / card_count as f32)
                        .clamp(if compact_sh { 96.0 } else { 138.0 }, 260.0);
                    let card_h = (sh - cards_top - bottom_pad - if compact_sh { 6.0 } else { 14.0 })
                        .clamp(if compact_sh { 108.0 } else { 172.0 }, 345.0);
                    let total_cw = card_w * card_count as f32 + card_gap * (card_count - 1) as f32;
                    let start_cx = (sw - total_cw) * 0.5;
                    for (i, item) in ascension.shop_items.iter().enumerate() {
                        let rect = Rect::new(
                            start_cx + (i as f32) * (card_w + card_gap),
                            cards_top,
                            card_w,
                            card_h,
                        );
                        let sctx = ShopCardContext {
                            coins: ascension.coins,
                            talisman_slots_full: full_talismans,
                            seal_slots_full: full_seals,
                            spell_slots_full: full_spells,
                            max_talisman_sell: max_tal_sell,
                            max_seal_sell: max_seal_sell,
                            is_pending_replace: ascension.pending_replace_shop_idx == Some(i),
                        };
                        if item.draw_card(&assets, rect, sctx) && !input_blocked {
                            buy_idx = Some(i);
                        }
                    }
                }

                if let Some(i) = buy_idx {
                    let needs_replace = ascension.shop_items.get(i).is_some_and(|it| {
                        (matches!(it.offer, ShopOffer::Talisman(_, 1)) && full_talismans)
                            || (matches!(it.offer, ShopOffer::RuleSeal(_)) && full_seals)
                    });
                    if needs_replace {
                        if ascension.pending_replace_shop_idx == Some(i) {
                            ascension.pending_replace_shop_idx = None;
                        } else {
                            ascension.pending_replace_shop_idx = Some(i);
                        }
                        sounds.play_select();
                    } else if ascension.purchase_shop_item(i, &mut ui_rng) {
                        ascension.pending_replace_shop_idx = None;
                        sounds.play_shop_buy();
                        save::save_state(&settings, sounds.enabled, &meta);
                        saved_run_summary = persist_ascension_run(
                            save::SavedAscensionPhase::Shop,
                            &ascension,
                            &board,
                            &architect_board,
                        );
                    }
                }

                let gap = if compact_sh { 6.0 } else { 12.0 };
                let bw = ((sw - 20.0 - gap * 4.0) / 5.0).clamp(56.0, 190.0);
                let bx = (sw - (bw * 5.0 + gap * 4.0)) * 0.5;
                let by = sh - bh - bottom_margin;

                let reroll_lbl = if portrait_sh {
                    format!("Rel. ({} P)", ascension.reroll_cost)
                } else {
                    format!("Relancer ({} P)", ascension.reroll_cost)
                };
                let mut reroll_btn = Button::new(
                    Rect::new(bx, by, bw, bh),
                    reroll_lbl,
                    Color::from_rgba(128, 92, 36, 255),
                );
                reroll_btn.enabled = !input_blocked && ascension.coins >= ascension.reroll_cost;
                if reroll_btn.draw_and_check() {
                    ascension.coins -= ascension.reroll_cost;
                    ascension.reroll_cost += 1;
                    ascension.refresh_shop_items(&mut ui_rng, &meta);
                    ascension.record_shop_discoveries(&mut meta);
                    save::save_state(&settings, sounds.enabled, &meta);
                    saved_run_summary = persist_ascension_run(
                        save::SavedAscensionPhase::Shop,
                        &ascension,
                        &board,
                        &architect_board,
                    );
                    sounds.play_shuffle();
                }

                let mut guide_btn = Button::new(
                    Rect::new(bx + bw + gap, by, bw, bh),
                    if compact_sh || portrait_sh { "Guide ?" } else { "Guide Ascension ?" },
                    Color::from_rgba(46, 98, 128, 255),
                );
                guide_btn.enabled = !input_blocked;
                if guide_btn.draw_and_check() {
                    sounds.play_ui_click();
                    tutorial_step = 0;
                    modal = ActiveModal::AscensionTutorial;
                }

                draw_radio_button(Rect::new(bx + (bw + gap) * 2.0, by, bw, bh), &mut sounds, !input_blocked);

                let mut end_btn = Button::new(
                    Rect::new(bx + (bw + gap) * 3.0, by, bw, bh),
                    "Terminer",
                    Color::from_rgba(148, 46, 46, 255),
                );
                end_btn.enabled = !input_blocked;
                if end_btn.draw_and_check() {
                    sounds.play_ui_click();
                    modal = ActiveModal::Confirm(ConfirmAction::EndAscensionRun);
                }

                let next_lbl = if ascension.round_in_act == 2 {
                    "BOSS !"
                } else {
                    "Suivant"
                };
                let mut next_btn = Button::new(
                    Rect::new(bx + (bw + gap) * 4.0, by, bw, bh),
                    if compact_sh { next_lbl } else if ascension.round_in_act == 2 { "Affronter le BOSS !" } else { "Manche suivante" },
                    if ascension.round_in_act == 2 {
                        Color::from_rgba(164, 48, 46, 255)
                    } else {
                        Color::from_rgba(38, 122, 78, 255)
                    },
                );
                next_btn.enabled = !input_blocked;
                if next_btn.draw_and_check() {
                    sounds.play_ui_click();
                    let before_u = UnlockSnapshot::capture(&meta);
                    ascension.advance_round(&mut ui_rng, &mut meta);
                    collect_new_unlocks(&before_u, &meta, &mut pending_unlock_recap, &mut unlock_banner);
                    save::save_state(&settings, sounds.enabled, &meta);
                    if ascension.starter == AscensionStarter::Architecte {
                        architect_board = ArchitectBoard::new(&ascension.bag, ui_rng.next_u64());
                        selected_hand = Some(0);
                    } else {
                        board = new_ascension_board(&ascension, &mut ui_rng);
                    }
                    saved_run_summary = persist_ascension_run(
                        save::SavedAscensionPhase::Playing,
                        &ascension,
                        &board,
                        &architect_board,
                    );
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
                let act = draw_settings_modal(
                    &assets,
                    &mut settings,
                    &mut snd_flag,
                    settings_save_feedback.as_deref(),
                    APP_VERSION,
                    layout.device_label(),
                    cfg!(target_arch = "wasm32"),
                );
                if snd_flag != sounds.enabled {
                    sounds.set_enabled(snd_flag);
                }
                if act.test_gong {
                    sounds.play_gong();
                } else if act.open_online {
                    sounds.play_ui_click();
                    modal = ActiveModal::None;
                    save::open_online_modal();
                } else if act.export_save {
                    sounds.play_ui_click();
                    let msg = save::export_save(&settings, sounds.enabled, &meta);
                    settings_save_feedback = Some(msg.to_string());
                } else if act.import_save {
                    sounds.play_ui_click();
                    save::request_import_save();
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
                    settings_save_feedback = None;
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
                let c_act = draw_collection_modal(
                    &assets,
                    &meta,
                    &mut collection_tab,
                    &mut talisman_filter,
                    &mut collection_page,
                    &mut selected_collection_item,
                );
                if let Some(ef) = c_act.preview_effect {
                    trigger_score_climax(
                        ef,
                        sw,
                        sh,
                        &sounds,
                        &mut screen_shake,
                        &mut shockwaves,
                        &mut particles,
                        &mut floating_texts,
                        &mut score_climax,
                    );
                }
                if c_act.close {
                    sounds.play_ui_click();
                    selected_collection_item = None;
                    modal = ActiveModal::None;
                }
            }
            ActiveModal::BagWorkshop => {
                let s_counts = ascension.bag.suit_pair_counts();
                let d_counts = ascension.bag.digit_pair_counts();
                let mats = ascension.bag.material_counts_ext();
                let w_act = draw_bag_workshop_modal(
                    &assets,
                    ascension.coins,
                    ascension.bag_purge_cost,
                    &s_counts,
                    &d_counts,
                    &ascension.suit_base_bonus,
                    &ascension.suit_mult_bonus,
                    &ascension.digit_base_bonus,
                    &ascension.digit_mult_bonus,
                    mats,
                    &mut selected_workshop_digit,
                );
                if let Some(d) = w_act.purge_digit {
                    if ascension.coins >= ascension.bag_purge_cost
                        && ascension.bag.distinct_digits_remaining() >= 2
                    {
                        ascension.coins -= ascension.bag_purge_cost;
                        ascension.bag_purge_cost = (ascension.bag_purge_cost + 1).min(10);
                        ascension.bag.replace_digit(d, None, usize::MAX, &mut ui_rng);
                        selected_workshop_digit = None;
                        sounds.play_shop_buy();
                        save::save_state(&settings, sounds.enabled, &meta);
                        if state == GameState::Shop {
                            saved_run_summary = persist_ascension_run(
                                save::SavedAscensionPhase::Shop,
                                &ascension,
                                &board,
                                &architect_board,
                            );
                        }
                    }
                }
                if w_act.closed {
                    sounds.play_ui_click();
                    selected_workshop_digit = None;
                    modal = ActiveModal::None;
                }
            }
            ActiveModal::AscensionTutorial => {
                match draw_ascension_tutorial_modal(tutorial_step) {
                    TutorialModalAction::None => {}
                    TutorialModalAction::Prev => {
                        sounds.play_ui_click();
                        tutorial_step = tutorial_step.saturating_sub(1);
                    }
                    TutorialModalAction::Next => {
                        sounds.play_ui_click();
                        tutorial_step = (tutorial_step + 1).min(5);
                    }
                    TutorialModalAction::Close => {
                        sounds.play_ui_click();
                        if !meta.ascension_tutorial_done {
                            meta.ascension_tutorial_done = true;
                            save::save_state(&settings, sounds.enabled, &meta);
                        }
                        modal = ActiveModal::None;
                    }
                }
            }
            ActiveModal::Confirm(action) => {
                let (confirmed, cancelled) = draw_confirm_modal(action);
                if cancelled {
                    sounds.play_ui_click();
                    modal = ActiveModal::None;
                } else if confirmed {
                    modal = ActiveModal::None;
                    match action {
                        ConfirmAction::EndAscensionRun => {
                            sounds.play_error();
                            save::clear_active_run();
                            saved_run_summary = None;
                            ascension.run_lost = false;
                            ascension.loss_reason.clear();
                            if matches!(state, GameState::Ascension | GameState::Shop) {
                                state = GameState::Menu;
                            }
                        }
                        ConfirmAction::OverwriteWithStarter(starter) => {
                            state = start_new_ascension_run(
                                starter,
                                &mut ui_rng,
                                &mut meta,
                                &settings,
                                sounds.enabled,
                                &sounds,
                                &mut ascension,
                                &mut board,
                                &mut architect_board,
                                &mut saved_run_summary,
                                &mut selected_hand,
                                &mut view_zoom,
                                &mut view_pan,
                                &mut modal_grace,
                                &mut selected,
                                &mut hint_pair,
                                &mut floating_texts,
                                &mut flying_tokens,
                                &mut particles,
                                &mut shockwaves,
                            );
                        }
                    }
                }
            }
        }

        draw_score_climax(&mut score_climax, sw, sh, dt);

        // Crisp live top-center golden Unlock notification toast
        if let Some((ref msg, life)) = unlock_banner {
            if !recap_active {
                let alpha = (life / 0.5).clamp(0.0, 1.0);
                let bd = measure_text(msg, None, 22, 1.0);
                let bw = bd.width + 44.0;
                let bx = (sw - bw) * 0.5;
                let by = 14.0;
                draw_rectangle(bx, by, bw, 42.0, Color::new(0.07, 0.16, 0.11, 0.96 * alpha));
                draw_rectangle_lines(bx, by, bw, 42.0, 2.5, Color::new(1.0, 0.86, 0.34, alpha));
                draw_text(msg, bx + 22.0, by + 28.0, 22.0, Color::new(1.0, 0.90, 0.42, alpha));
            }
        }

        // Ceremonial 1-by-1 End-of-Game Unlock Recap Modal
        if recap_active {
            if draw_unlock_recap_modal(
                &assets,
                &pending_unlock_recap,
                recap_index,
                recap_anim_t,
                recap_grace <= 0.0,
            ) {
                sounds.play_pair_combo((recap_index + 2) as i32);
                Particle::spawn_burst(
                    &mut particles,
                    sw * 0.5,
                    sh * 0.44,
                    24,
                    Color::from_rgba(255, 224, 96, 255),
                    1.25,
                );
                if recap_index + 1 < pending_unlock_recap.len() {
                    recap_index += 1;
                    recap_anim_t = 0.0;
                    recap_grace = 0.25;
                } else {
                    recap_active = false;
                    recap_index = 0;
                    pending_unlock_recap.clear();
                    if let Some(dest) = recap_after_exit.take() {
                        state = dest;
                    }
                }
            }
        }

        draw_version_watermark(sw, sh, state, layout);

        next_frame().await;
    }
}

#[cfg(test)]
mod balance_tests {
    use super::*;
    use crate::board::TileSpec;
    use crate::tiles::TileKind;

    #[test]
    fn ascension_targets_strictly_increase() {
        let mut prev = 0i64;
        for act in 1..=6 {
            for round in 1..=3 {
                let t = AscensionRun::target_for_round(act, round);
                assert!(t > prev, "target ({act},{round})={t} should exceed {prev}");
                prev = t;
            }
        }
    }

    #[test]
    fn score_effect_tiers_respect_unlocks() {
        let mut meta = MetaProgress::default();
        assert_eq!(
            ScoreEffectTier::for_score(100, &meta),
            None
        );
        assert_eq!(
            ScoreEffectTier::for_score(500, &meta),
            Some(ScoreEffectTier::EtincelleBambou)
        );
        meta.best_single_move = 1_200;
        assert_eq!(
            ScoreEffectTier::for_score(500, &meta),
            Some(ScoreEffectTier::FlammeOr)
        );
        assert_eq!(
            ScoreEffectTier::for_score(1_100, &meta),
            Some(ScoreEffectTier::TonnerreJade)
        );
        assert_eq!(
            ScoreEffectTier::for_score(5_000, &meta),
            Some(ScoreEffectTier::TonnerreJade)
        );
    }

    #[test]
    fn digit_boost_and_purge_purchase_work() {
        let mut rng = Rng::new(77019);
        let meta = MetaProgress::default();
        let mut run = AscensionRun::new(AscensionStarter::Equilibre, &mut rng, &meta);
        run.coins = 20;

        let mv = RemovedMove {
            specs: vec![
                TileSpec::normal(TileKind::Bamboo(5)),
                TileSpec::normal(TileKind::Bamboo(5)),
            ],
            positions: vec![
                board::TilePos { x: 0, y: 0, z: 0 },
                board::TilePos { x: 2, y: 0, z: 0 },
            ],
            is_triplet: false,
        };
        let base_score = run.score_move(&mv, 0, 0, 0, &meta).2;

        run.score = 0;
        run.last_suit = None;
        run.combo_mult = 1;
        run.shop_items = vec![
            ShopItem {
                offer: ShopOffer::DigitBoost {
                    digit: 5,
                    add_base: 20,
                    add_mult: 1,
                },
                price: 4,
                sold: false,
            },
            ShopItem {
                offer: ShopOffer::PurgeDigit { digit: 2 },
                price: 5,
                sold: false,
            },
            ShopItem {
                offer: ShopOffer::SwitchDigit {
                    remove: 3,
                    focus: 9,
                },
                price: 4,
                sold: false,
            },
        ];
        assert!(run.purchase_shop_item(0, &mut rng));
        let boosted_score = run.score_move(&mv, 0, 0, 0, &meta).2;
        assert!(
            boosted_score > base_score,
            "digit boost should increase move score ({boosted_score} vs {base_score})"
        );

        let before_9 = run.bag.digit_pair_counts()[8];
        assert!(run.purchase_shop_item(1, &mut rng));
        assert_eq!(run.bag.digit_pair_counts()[1], 0);
        assert_eq!(run.bag.pairs.len(), 26);

        let before_3 = run.bag.digit_pair_counts()[2];
        assert!(run.purchase_shop_item(2, &mut rng));
        assert_eq!(run.bag.pairs.len(), 26);
        assert!(run.bag.digit_pair_counts()[8] >= before_9);
        assert!(run.bag.digit_pair_counts()[2] <= before_3);
    }

    #[test]
    fn deadlock_detection_handles_orphans_spells_and_tax() {
        let mut rng = Rng::new(4242);
        let meta = MetaProgress::default();
        let make_board = |tiles: Vec<board::BoardTile>| Board::from_saved_tiles(tiles, 99);

        // 2 unmatchable orphan tiles without rescue spell -> deadlock
        let orphan_board = make_board(vec![
            board::BoardTile {
                pos: board::TilePos { x: 0, y: 0, z: 0 },
                kind: TileKind::Bamboo(1),
                material: TileMaterial::Normal,
                active: true,
            },
            board::BoardTile {
                pos: board::TilePos { x: 4, y: 0, z: 0 },
                kind: TileKind::Circle(9),
                material: TileMaterial::Normal,
                active: true,
            },
        ]);
        let mut run = AscensionRun::new(AscensionStarter::Equilibre, &mut rng, &meta);
        run.spells.clear();
        assert!(run.check_board_deadlock_reason(&orphan_board).is_some());

        // Same orphan board with MasqueArcane (jokers enabled) -> rescuable
        run.spells.push(SpellKind::MasqueArcane);
        assert_eq!(run.check_board_deadlock_reason(&orphan_board), None);

        // Same with OeilDeVerite (disables jokers) and no BriseBoss -> deadlock
        run.boss = Some(BossKind::OeilDeVerite);
        assert!(run.check_board_deadlock_reason(&orphan_board).is_some());

        // Adding BriseBoss rescues MasqueArcane vs OeilDeVerite
        run.spells.push(SpellKind::BriseBoss);
        assert_eq!(run.check_board_deadlock_reason(&orphan_board), None);

        // 1 remaining tile -> always deadlock
        let single_board = make_board(vec![board::BoardTile {
            pos: board::TilePos { x: 0, y: 0, z: 0 },
            kind: TileKind::Bamboo(5),
            material: TileMaterial::Normal,
            active: true,
        }]);
        run.boss = None;
        run.spells = vec![SpellKind::MasqueArcane];
        assert!(run.check_board_deadlock_reason(&single_board).is_some());

        // Blocked pair with TaxeImperiale: coins < 3 (no rescue) -> deadlock; coins >= 3 -> rescuable
        let blocked_board = make_board(vec![
            board::BoardTile {
                pos: board::TilePos { x: 2, y: 0, z: 0 },
                kind: TileKind::Bamboo(3),
                material: TileMaterial::Normal,
                active: true,
            },
            board::BoardTile {
                pos: board::TilePos { x: 2, y: 0, z: 1 },
                kind: TileKind::Bamboo(3),
                material: TileMaterial::Normal,
                active: true,
            },
        ]);
        run.boss = Some(BossKind::TaxeImperiale);
        run.spells.clear();
        run.coins = 1;
        assert!(run.check_board_deadlock_reason(&blocked_board).is_some());
        run.coins = 3;
        assert_eq!(run.check_board_deadlock_reason(&blocked_board), None);
    }

    #[test]
    fn vouchers_and_pedagogical_first_shop_work() {
        let mut rng = Rng::new(7777);
        let mut meta = MetaProgress::default();
        // First-time player gets the pedagogical first shop (5 distinct categories)
        let mut run = AscensionRun::new(AscensionStarter::Equilibre, &mut rng, &meta);
        assert_eq!(run.shop_items.len(), 5);
        assert!(matches!(
            run.shop_items[0].offer,
            ShopOffer::Talisman(TalismanKind::JadePur, 1)
        ));
        assert!(matches!(
            run.shop_items[2].offer,
            ShopOffer::RuleSeal(RuleSealKind::Miroir)
        ));

        // After tutorial, RunVouchers expand slots, shop size, and sell/reroll economy
        meta.ascension_tutorial_done = true;
        assert_eq!(run.max_talisman_slots(), 4);
        assert_eq!(run.max_seal_slots(), 2);
        run.vouchers.push(RunVoucher::CeintureMaitre);
        run.vouchers.push(RunVoucher::AutelElargi);
        run.vouchers.push(RunVoucher::EtalageRoyal);
        run.vouchers.push(RunVoucher::BourseMarchand);
        assert_eq!(run.max_talisman_slots(), 5);
        assert_eq!(run.max_seal_slots(), 3);
        assert_eq!(run.base_reroll_cost(), 1);
        assert_eq!(run.sell_bonus(), 1);
        run.refresh_shop_items(&mut rng, &meta);
        assert_eq!(run.shop_items.len(), 6);
    }

    #[test]
    fn reserve_starter_stash_auto_matches_and_exclusives_filter() {
        let mut rng = Rng::new(2626);
        let mut meta = MetaProgress::default();
        meta.ascension_tutorial_done = true;

        // Non-Reserve starter has 0 stash capacity and never sees Reserve-exclusive Talismans
        let eq = AscensionRun::new(AscensionStarter::Equilibre, &mut rng, &meta);
        assert_eq!(eq.max_stash_slots(), 0);
        for item in &eq.shop_items {
            if let ShopOffer::Talisman(t, _) = item.offer {
                assert!(!t.is_reserve_exclusive());
            }
        }

        // Reserve starter has 4 stash slots (up to 6 with CoffreElargi) and auto-matches pairs
        let mut res = AscensionRun::new(AscensionStarter::Reserve, &mut rng, &meta);
        assert_eq!(res.max_stash_slots(), 4);
        res.talismans.push((TalismanKind::CoffreElargi, 2));
        assert_eq!(res.max_stash_slots(), 6);

        let t1 = board::TileSpec::normal(TileKind::Bamboo(5));
        assert!(res.deposit_into_stash(t1, &mut rng).is_none());
        assert_eq!(res.stash.len(), 1);
        let matched = res.deposit_into_stash(t1, &mut rng);
        assert!(matched.is_some());
        assert!(res.stash.is_empty());

        // Boss Devourer removes a valid pair cleanly
        let mut b = new_ascension_board(&res, &mut rng);
        assert_eq!(b.remaining_count(), 52);
        let free_start = (0..b.tiles.len()).filter(|&i| b.is_free(i)).count();
        assert_eq!(free_start, 5, "Reserve Vault layout should expose 5 top tiles initially");
        let before = b.remaining_count();
        let devoured = b.devour_random_suit_pair();
        assert!(devoured.is_some());
        assert_eq!(b.remaining_count(), before - 2);

        // Single vertical 3-tile stack: NOT a deadlock in Reserve mode with open stash slots,
        // and unstacks cleanly via shuffle_remaining_ext when stash is full / non-Reserve.
        let mut tower_board = new_ascension_board(&res, &mut rng);
        tower_board.tiles = vec![
            board::BoardTile {
                pos: board::TilePos { x: 4, y: 2, z: 0 },
                kind: TileKind::Bamboo(3),
                material: TileMaterial::Normal,
                active: true,
            },
            board::BoardTile {
                pos: board::TilePos { x: 4, y: 2, z: 1 },
                kind: TileKind::Circle(7),
                material: TileMaterial::Normal,
                active: true,
            },
            board::BoardTile {
                pos: board::TilePos { x: 4, y: 2, z: 2 },
                kind: TileKind::Bamboo(3),
                material: TileMaterial::Normal,
                active: true,
            },
        ];
        assert_eq!(res.check_board_deadlock_reason(&tower_board), None);
        tower_board.shuffle_remaining_ext(false, false, false);
        assert!(
            !tower_board.available_pairs().is_empty(),
            "Shuffling a stuck 3-tile vertical tower must unstack it into a playable pair"
        );

        // 1 remaining tile matching a stashed tile must NOT trigger deadlock
        let mut last_tile_board = new_ascension_board(&res, &mut rng);
        last_tile_board.tiles = vec![board::BoardTile {
            pos: board::TilePos { x: 4, y: 2, z: 0 },
            kind: TileKind::Bamboo(9),
            material: TileMaterial::Normal,
            active: true,
        }];
        res.stash = vec![board::TileSpec::normal(TileKind::Bamboo(9))];
        assert_eq!(res.check_board_deadlock_reason(&last_tile_board), None);
    }

    #[test]
    fn unlock_snapshot_matches_all_enum_lengths() {
        let mut meta = MetaProgress::default();
        let before = UnlockSnapshot::capture(&meta);
        meta.classic_wins = 1;
        let mut recap = Vec::new();
        let mut banner = None;
        let changed = collect_new_unlocks(&before, &meta, &mut recap, &mut banner);
        assert!(changed);
        assert!(!recap.is_empty());
    }
}

#[cfg(test)]
mod layout_tests {
    use super::*;

    #[test]
    fn zoomed_samsung_landscape_stays_landscape() {
        let lp = LayoutProfile::detect(600.0, 290.0, 3);
        assert!(!lp.portrait, "landscape screen must not trigger portrait layout");
        assert!(lp.phone_mode, "compact mobile landscape must enable phone_mode");
    }

    #[test]
    fn zoomed_samsung_portrait_detects_portrait() {
        let lp = LayoutProfile::detect(320.0, 600.0, 3);
        assert!(lp.portrait);
        assert!(lp.phone_mode);
    }

    #[test]
    fn desktop_viewport_stays_non_phone_landscape() {
        let lp = LayoutProfile::detect(1280.0, 720.0, 0);
        assert!(!lp.portrait);
        assert!(!lp.phone_mode);
    }

    #[test]
    fn power_and_spells_tray_widths_match_drawn_geometry() {
        // Default 4 talismans + 2 seals
        let w_default = power_tray_width(4, 2, 50.0, 6.0);
        // Expanded 5 talismans + 3 seals (CeintureMaitre + AutelElargi)
        let w_expanded = power_tray_width(5, 3, 50.0, 6.0);
        // Right edge of last seal in draw_power_tray:
        // div_x = max_tal * (tw + gap) + 3.0; seal_x0 = div_x + 11.0;
        // last_seal_right = seal_x0 + (max_seal - 1) * (tw + gap) + tw
        let expected_default = 4.0 * 56.0 + 14.0 + 1.0 * 56.0 + 50.0;
        let expected_expanded = 5.0 * 56.0 + 14.0 + 2.0 * 56.0 + 50.0;
        assert_eq!(w_default, expected_default);
        assert_eq!(w_expanded, expected_expanded);
        assert!(w_expanded > w_default);

        assert_eq!(spells_tray_width(2, 50.0, 6.0), 106.0);
        assert_eq!(spells_tray_width(3, 50.0, 6.0), 162.0);
    }
}
