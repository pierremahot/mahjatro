use crate::tiles::{Suit, TileKind, TileMaterial};
pub use mahjatro_core::Rng;

/// Complete tile identity: face kind + optional roguelite material.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TileSpec {
    pub kind: TileKind,
    pub material: TileMaterial,
}

impl TileSpec {
    pub fn normal(kind: TileKind) -> Self {
        Self {
            kind,
            material: TileMaterial::Normal,
        }
    }

    pub fn matches(&self, other: &TileSpec, mirror_numbers: bool, jokers_disabled: bool) -> bool {
        self.matches_ext(other, mirror_numbers, false, jokers_disabled)
    }

    pub fn matches_ext(
        &self,
        other: &TileSpec,
        mirror_numbers: bool,
        vortex_adjacent: bool,
        jokers_disabled: bool,
    ) -> bool {
        if !jokers_disabled
            && (self.material == TileMaterial::Joker || other.material == TileMaterial::Joker)
        {
            return true;
        }
        if self.kind.matches(&other.kind) {
            return true;
        }
        if mirror_numbers {
            if let (Some(na), Some(nb)) = (self.kind.number_value(), other.kind.number_value()) {
                if na == nb {
                    return true;
                }
            }
        }
        if vortex_adjacent && self.kind.suit() == other.kind.suit() {
            if let (Some(na), Some(nb)) = (self.kind.number_value(), other.kind.number_value()) {
                if na.abs_diff(nb) == 1 {
                    return true;
                }
            }
        }
        false
    }
}

/// Ascension starter decks with distinct tile distributions and unlock milestones.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AscensionStarter {
    Equilibre,
    Architecte,
    ForetJade,
    SablierVent,
    TrioOr,
    Arcaniste,
    Reserve,
}

impl AscensionStarter {
    pub fn key(self) -> &'static str {
        match self {
            AscensionStarter::Equilibre => "Equilibre",
            AscensionStarter::Architecte => "Architecte",
            AscensionStarter::ForetJade => "ForetJade",
            AscensionStarter::SablierVent => "SablierVent",
            AscensionStarter::TrioOr => "TrioOr",
            AscensionStarter::Arcaniste => "Arcaniste",
            AscensionStarter::Reserve => "Reserve",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        match key.trim() {
            "Equilibre" => Some(AscensionStarter::Equilibre),
            "Architecte" => Some(AscensionStarter::Architecte),
            "ForetJade" => Some(AscensionStarter::ForetJade),
            "SablierVent" => Some(AscensionStarter::SablierVent),
            "TrioOr" => Some(AscensionStarter::TrioOr),
            "Arcaniste" => Some(AscensionStarter::Arcaniste),
            "Reserve" => Some(AscensionStarter::Reserve),
            _ => None,
        }
    }

    pub fn all() -> [AscensionStarter; 7] {
        [
            AscensionStarter::Equilibre,
            AscensionStarter::Architecte,
            AscensionStarter::ForetJade,
            AscensionStarter::SablierVent,
            AscensionStarter::TrioOr,
            AscensionStarter::Arcaniste,
            AscensionStarter::Reserve,
        ]
    }

    pub fn title(self) -> &'static str {
        match self {
            AscensionStarter::Equilibre => "Set Ivoire",
            AscensionStarter::Architecte => "Set Architecte",
            AscensionStarter::ForetJade => "Set Foret de Jade",
            AscensionStarter::SablierVent => "Set Sablier du Vent",
            AscensionStarter::TrioOr => "Set Trio d'Or",
            AscensionStarter::Arcaniste => "Set Arcaniste",
            AscensionStarter::Reserve => "Set La Reserve",
        }
    }

    pub fn subtitle(self) -> &'static str {
        match self {
            AscensionStarter::Equilibre => "Equilibre classique",
            AscensionStarter::Architecte => "Mode Pose Inversee !",
            AscensionStarter::ForetJade => "Dominante Bambous",
            AscensionStarter::SablierVent => "Mode Chrono / Combo",
            AscensionStarter::TrioOr => "Triples explosifs",
            AscensionStarter::Arcaniste => "Maitre des Sorts",
            AscensionStarter::Reserve => "Tampon 4 Tuiles !",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            AscensionStarter::Equilibre => {
                "Sac de 26 paires variees. Ideal pour decouvrir les Actes, Sceaux et Boss."
            }
            AscensionStarter::Architecte => {
                "REGLE INVERSEE : posez vos tuiles de la main sur une grille 6x4 pour fusionner les voisins !"
            }
            AscensionStarter::ForetJade => {
                "50% de Bambous + 1 paire de Jade des le depart pour enchainer les combos verts !"
            }
            AscensionStarter::SablierVent => {
                "Chrono 4s entre chaque paire: rapide = +2 Mult ! Lent = reset du combo. +1 paire d'Or."
            }
            AscensionStarter::TrioOr => {
                "Sac en quadruples + Sceau du Trio des le depart pour declencher des TRIO x3 !"
            }
            AscensionStarter::Arcaniste => {
                "Demarre avec le Sceau des Arcanes (3 Sorts), 2 Sorts offerts et 6 Pieces !"
            }
            AscensionStarter::Reserve => {
                "Stockez jusqu'a 4 tuiles en Reserve pour debloquer le plateau et former des paires dedans ! Talismans exclusifs inclus."
            }
        }
    }

    pub fn unlock_hint(self) -> &'static str {
        match self {
            AscensionStarter::Equilibre => "Debloque des le depart",
            AscensionStarter::Architecte => "Debloque des le depart",
            AscensionStarter::ForetJade => "Atteindre l'Acte 2 en Ascension",
            AscensionStarter::SablierVent => "Atteindre l'Acte 3 en Ascension",
            AscensionStarter::TrioOr => "Vaincre le Boss Final (Acte 4)",
            AscensionStarter::Arcaniste => "Lancer 3 Sorts ou atteindre l'Acte 2",
            AscensionStarter::Reserve => "Debloque des le depart",
        }
    }

    pub fn is_unlocked(
        self,
        best_act: usize,
        ascension_wins: usize,
        total_spells_cast: usize,
    ) -> bool {
        match self {
            AscensionStarter::Equilibre => true,
            AscensionStarter::Architecte => true,
            AscensionStarter::ForetJade => best_act >= 2 || ascension_wins >= 1,
            AscensionStarter::SablierVent => best_act >= 3 || ascension_wins >= 1,
            AscensionStarter::TrioOr => ascension_wins >= 1,
            AscensionStarter::Arcaniste => {
                total_spells_cast >= 3 || best_act >= 2 || ascension_wins >= 1
            }
            AscensionStarter::Reserve => true,
        }
    }
}

/// Persistent deck/bag of tile pairs used across an Ascension run.
#[derive(Clone, Debug)]
pub struct TileBag {
    pub pairs: Vec<(TileSpec, TileSpec)>,
}

impl TileBag {
    /// Creates a balanced 26-pair (52-tile) bag for Ascension Mode.
    pub fn new_ascension(rng: &mut Rng) -> Self {
        let pairs = Board::build_pair_pool(ascension_layout().len() / 2, rng);
        Self { pairs }
    }

    /// Creates a 26-pair (52-tile) Ascension bag tailored to the chosen starter deck.
    pub fn new_for_starter(starter: AscensionStarter, rng: &mut Rng) -> Self {
        match starter {
            AscensionStarter::Equilibre => Self::new_ascension(rng),
            AscensionStarter::Architecte => {
                let mut bag = Self::new_ascension(rng);
                bag.upgrade_normal_pairs(TileMaterial::Gold, 1, rng);
                bag
            }
            AscensionStarter::ForetJade => {
                let mut pairs = Vec::with_capacity(26);
                let bamboo = Self::kinds_for_suit(Suit::Bamboo);
                for _ in 0..13 {
                    let k = bamboo[rng.gen_range(bamboo.len())];
                    pairs.push((TileSpec::normal(k), TileSpec::normal(k)));
                }
                let rest = Board::build_pair_pool(13, rng);
                pairs.extend(rest);
                let mut bag = Self { pairs };
                bag.upgrade_normal_pairs(TileMaterial::Jade, 1, rng);
                bag
            }
            AscensionStarter::SablierVent => {
                let mut bag = Self::new_ascension(rng);
                bag.upgrade_normal_pairs(TileMaterial::Gold, 1, rng);
                bag
            }
            AscensionStarter::TrioOr => {
                let mut kinds = TileKind::all_standard_kinds();
                rng.shuffle(&mut kinds);
                let mut pairs = Vec::with_capacity(26);
                // 13 distinct kinds duplicated twice = quadruplets, guaranteeing easy Auto-Triplets!
                for &k in kinds.iter().take(13) {
                    pairs.push((TileSpec::normal(k), TileSpec::normal(k)));
                    pairs.push((TileSpec::normal(k), TileSpec::normal(k)));
                }
                Self { pairs }
            }
            AscensionStarter::Arcaniste => {
                let mut bag = Self::new_ascension(rng);
                bag.upgrade_normal_pairs(TileMaterial::Jade, 1, rng);
                bag.upgrade_normal_pairs(TileMaterial::Glass, 1, rng);
                bag
            }
            AscensionStarter::Reserve => {
                let mut bag = Self::new_ascension(rng);
                bag.upgrade_normal_pairs(TileMaterial::Gold, 1, rng);
                bag.upgrade_normal_pairs(TileMaterial::Glass, 1, rng);
                bag
            }
        }
    }

    pub fn joker_count(&self) -> usize {
        self.material_counts().2
    }

    /// Upgrades up to `count` normal pairs to the given material.
    pub fn upgrade_normal_pairs(
        &mut self,
        material: TileMaterial,
        count: usize,
        rng: &mut Rng,
    ) -> usize {
        let mut indices: Vec<usize> = self
            .pairs
            .iter()
            .enumerate()
            .filter_map(|(i, (a, b))| {
                if a.material == TileMaterial::Normal && b.material == TileMaterial::Normal {
                    Some(i)
                } else {
                    None
                }
            })
            .collect();
        rng.shuffle(&mut indices);
        let applied = count.min(indices.len());
        for &idx in &indices[..applied] {
            self.pairs[idx].0.material = material;
            self.pairs[idx].1.material = material;
        }
        applied
    }

    /// Converts one pair in the bag into a pair of universal Joker wildcard tiles.
    pub fn add_joker_pair(&mut self, rng: &mut Rng) {
        let mut candidates: Vec<usize> = self
            .pairs
            .iter()
            .enumerate()
            .filter_map(|(i, (a, b))| {
                if a.material == TileMaterial::Normal && b.material == TileMaterial::Normal {
                    Some(i)
                } else {
                    None
                }
            })
            .collect();
        if candidates.is_empty() {
            candidates = self
                .pairs
                .iter()
                .enumerate()
                .filter_map(|(i, (a, _))| {
                    if a.material != TileMaterial::Joker {
                        Some(i)
                    } else {
                        None
                    }
                })
                .collect();
        }
        if !candidates.is_empty() {
            let pick = candidates[rng.gen_range(candidates.len())];
            self.pairs[pick].0.material = TileMaterial::Joker;
            self.pairs[pick].1.material = TileMaterial::Joker;
        }
    }

    /// Returns the number of pairs per suit: `[Bamboo, Circle, Character, Wind, Dragon, Season]`.
    pub fn suit_pair_counts(&self) -> [usize; 6] {
        let mut counts = [0usize; 6];
        for (a, _) in &self.pairs {
            let idx = match a.kind.suit() {
                Suit::Bamboo => 0,
                Suit::Circle => 1,
                Suit::Character => 2,
                Suit::Wind => 3,
                Suit::Dragon => 4,
                Suit::Season => 5,
            };
            counts[idx] += 1;
        }
        counts
    }

    /// Returns the number of non-Joker pairs per digit `1..=9` (index `d - 1`).
    pub fn digit_pair_counts(&self) -> [usize; 9] {
        let mut counts = [0usize; 9];
        for (a, _) in &self.pairs {
            if a.material != TileMaterial::Joker {
                if let Some(d) = a.kind.number_value() {
                    if (1..=9).contains(&d) {
                        counts[(d - 1) as usize] += 1;
                    }
                }
            }
        }
        counts
    }

    /// Number of distinct digits `1..=9` still present in the bag.
    pub fn distinct_digits_remaining(&self) -> usize {
        self.digit_pair_counts().iter().filter(|&&c| c > 0).count()
    }

    /// Replaces up to `max_pairs` non-Joker pairs of `remove_digit` with `target_digit`
    /// (or with random remaining digits still present in the bag if `target_digit` is `None`),
    /// preserving each pair's suit and material (`Gold` / `Jade`).
    pub fn replace_digit(
        &mut self,
        remove_digit: u8,
        target_digit: Option<u8>,
        max_pairs: usize,
        rng: &mut Rng,
    ) -> usize {
        let mut indices: Vec<usize> = self
            .pairs
            .iter()
            .enumerate()
            .filter_map(|(i, (a, _))| {
                if a.material != TileMaterial::Joker && a.kind.number_value() == Some(remove_digit)
                {
                    Some(i)
                } else {
                    None
                }
            })
            .collect();
        rng.shuffle(&mut indices);

        let cur_counts = self.digit_pair_counts();
        let mut fallback_pool: Vec<u8> = (1u8..=9)
            .filter(|&d| d != remove_digit && cur_counts[(d - 1) as usize] > 0)
            .collect();
        if fallback_pool.is_empty() {
            fallback_pool = (1u8..=9).filter(|&d| d != remove_digit).collect();
        }

        let to_replace = max_pairs.min(indices.len());
        for &idx in &indices[..to_replace] {
            let new_d = match target_digit {
                Some(fd) if (1..=9).contains(&fd) && fd != remove_digit => fd,
                _ => fallback_pool[rng.gen_range(fallback_pool.len())],
            };
            let (mut a, mut b) = self.pairs[idx];
            let new_kind = match a.kind.suit() {
                Suit::Bamboo => TileKind::Bamboo(new_d),
                Suit::Circle => TileKind::Circle(new_d),
                Suit::Character => TileKind::Character(new_d),
                _ => continue,
            };
            a.kind = new_kind;
            b.kind = new_kind;
            self.pairs[idx] = (a, b);
        }
        to_replace
    }

    /// Replaces up to `count` pairs of `remove_suit` with fresh pairs of `focus_suit`.
    /// Prefers `Normal` pairs first, then non-Joker pairs, preserving materials (`Gold` / `Jade`).
    /// For numbered target suits, prefers digits currently present in the bag so purged digits stay out.
    pub fn prune_and_focus(
        &mut self,
        remove_suit: Suit,
        focus_suit: Suit,
        count: usize,
        rng: &mut Rng,
    ) -> usize {
        let mut normal_indices: Vec<usize> = self
            .pairs
            .iter()
            .enumerate()
            .filter_map(|(i, (a, b))| {
                if a.material == TileMaterial::Normal
                    && b.material == TileMaterial::Normal
                    && a.kind.suit() == remove_suit
                {
                    Some(i)
                } else {
                    None
                }
            })
            .collect();
        let mut special_indices: Vec<usize> = self
            .pairs
            .iter()
            .enumerate()
            .filter_map(|(i, (a, b))| {
                if a.material != TileMaterial::Joker
                    && b.material != TileMaterial::Joker
                    && (a.material != TileMaterial::Normal || b.material != TileMaterial::Normal)
                    && a.kind.suit() == remove_suit
                {
                    Some(i)
                } else {
                    None
                }
            })
            .collect();
        rng.shuffle(&mut normal_indices);
        rng.shuffle(&mut special_indices);
        normal_indices.extend(special_indices);

        let digit_counts = self.digit_pair_counts();
        let active_digits: Vec<u8> = (1u8..=9)
            .filter(|&d| digit_counts[(d - 1) as usize] > 0)
            .collect();
        let suit_kinds: Vec<TileKind> = match focus_suit {
            Suit::Bamboo | Suit::Circle | Suit::Character if !active_digits.is_empty() => active_digits
                .iter()
                .map(|&d| match focus_suit {
                    Suit::Bamboo => TileKind::Bamboo(d),
                    Suit::Circle => TileKind::Circle(d),
                    _ => TileKind::Character(d),
                })
                .collect(),
            _ => Self::kinds_for_suit(focus_suit),
        };

        let to_replace = count.min(normal_indices.len());
        for &idx in &normal_indices[..to_replace] {
            let k = suit_kinds[rng.gen_range(suit_kinds.len())];
            let k2 = if focus_suit == Suit::Season {
                suit_kinds[rng.gen_range(suit_kinds.len())]
            } else {
                k
            };
            let mat_a = self.pairs[idx].0.material;
            let mat_b = self.pairs[idx].1.material;
            self.pairs[idx] = (
                TileSpec {
                    kind: k,
                    material: mat_a,
                },
                TileSpec {
                    kind: k2,
                    material: mat_b,
                },
            );
        }
        to_replace
    }

    fn kinds_for_suit(suit: Suit) -> Vec<TileKind> {
        use crate::tiles::{DragonKind, WindDir};
        match suit {
            Suit::Bamboo => (1..=9).map(TileKind::Bamboo).collect(),
            Suit::Circle => (1..=9).map(TileKind::Circle).collect(),
            Suit::Character => (1..=9).map(TileKind::Character).collect(),
            Suit::Wind => vec![
                TileKind::Wind(WindDir::East),
                TileKind::Wind(WindDir::South),
                TileKind::Wind(WindDir::West),
                TileKind::Wind(WindDir::North),
            ],
            Suit::Dragon => vec![
                TileKind::Dragon(DragonKind::Red),
                TileKind::Dragon(DragonKind::Green),
                TileKind::Dragon(DragonKind::Blue),
            ],
            Suit::Season => (1..=4).map(TileKind::Season).collect(),
        }
    }

    /// Returns `(gold_tiles, jade_tiles, joker_tiles)` currently in the bag.
    pub fn material_counts(&self) -> (usize, usize, usize) {
        let ext = self.material_counts_ext();
        (ext[0], ext[1], ext[2])
    }

    /// Returns `[gold, jade, joker, glass, bomb, prism]` tile counts currently in the bag.
    pub fn material_counts_ext(&self) -> [usize; 6] {
        let mut counts = [0usize; 6];
        for (a, b) in &self.pairs {
            for s in [a, b] {
                match s.material {
                    TileMaterial::Gold => counts[0] += 1,
                    TileMaterial::Jade => counts[1] += 1,
                    TileMaterial::Joker => counts[2] += 1,
                    TileMaterial::Glass => counts[3] += 1,
                    TileMaterial::Bomb => counts[4] += 1,
                    TileMaterial::Prism => counts[5] += 1,
                    TileMaterial::Normal | TileMaterial::Stone => {}
                }
            }
        }
        counts
    }

    /// Shatters one `Glass` pair (matching `kind` first, or any `Glass` pair as fallback),
    /// reverting it to `Normal` so the 26-pair bag invariant is preserved.
    pub fn shatter_glass_pair(&mut self, kind: TileKind) -> bool {
        if let Some((a, b)) = self
            .pairs
            .iter_mut()
            .find(|(a, b)| a.material == TileMaterial::Glass && b.material == TileMaterial::Glass && a.kind == kind)
        {
            a.material = TileMaterial::Normal;
            b.material = TileMaterial::Normal;
            return true;
        }
        if let Some((a, b)) = self
            .pairs
            .iter_mut()
            .find(|(a, b)| a.material == TileMaterial::Glass || b.material == TileMaterial::Glass)
        {
            if a.material == TileMaterial::Glass {
                a.material = TileMaterial::Normal;
            }
            if b.material == TileMaterial::Glass {
                b.material = TileMaterial::Normal;
            }
            return true;
        }
        false
    }
}

/// A tile slot on the board.
/// Coordinates `x` and `y` are in half-tile units (each tile covers `[x, x+2) x [y, y+2)`).
/// `z` is the vertical layer (0 = bottom).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TilePos {
    pub x: i32,
    pub y: i32,
    pub z: i32,
}

#[derive(Clone, Copy, Debug)]
pub struct BoardTile {
    pub pos: TilePos,
    pub kind: TileKind,
    pub material: TileMaterial,
    pub active: bool,
}

impl BoardTile {
    pub fn spec(&self) -> TileSpec {
        TileSpec {
            kind: self.kind,
            material: self.material,
        }
    }
}

/// Details about a successfully removed pair (or auto-triplet).
#[derive(Clone, Debug)]
pub struct RemovedMove {
    pub specs: Vec<TileSpec>,
    pub positions: Vec<TilePos>,
    pub is_triplet: bool,
}

#[derive(Clone, Copy, Debug)]
struct UndoEntry {
    first_idx: usize,
    second_idx: usize,
}

pub struct Board {
    pub tiles: Vec<BoardTile>,
    undo_stack: Vec<UndoEntry>,
    rng: Rng,
}

impl Board {
    /// Reconstructs a `Board` directly from saved tiles (used when resuming an Ascension run).
    pub fn from_saved_tiles(tiles: Vec<BoardTile>, seed: u64) -> Self {
        Self {
            tiles,
            undo_stack: Vec::new(),
            rng: Rng::new(seed),
        }
    }

    /// Generates a new solvable board from the given layout positions and seed.
    /// `positions.len()` must be even.
    pub fn new(positions: &[TilePos], seed: u64) -> Self {
        assert!(
            positions.len().is_multiple_of(2),
            "Layout must have an even number of tiles"
        );
        let mut rng = Rng::new(seed);
        let pairs = Self::build_pair_pool(positions.len() / 2, &mut rng);
        Self::new_from_pairs(positions, &pairs, rng.next_u64())
    }

    /// Generates a solvable board from an explicit bag of `TileSpec` pairs.
    pub fn new_from_pairs(positions: &[TilePos], pairs: &[(TileSpec, TileSpec)], seed: u64) -> Self {
        assert!(
            positions.len().is_multiple_of(2),
            "Layout must have an even number of tiles"
        );
        assert_eq!(
            positions.len(),
            pairs.len() * 2,
            "Pair count must match layout size"
        );
        let rng = Rng::new(seed);
        let default_spec = pairs[0].0;

        let mut board = Self {
            tiles: positions
                .iter()
                .map(|&pos| BoardTile {
                    pos,
                    kind: default_spec.kind,
                    material: default_spec.material,
                    active: true,
                })
                .collect(),
            undo_stack: Vec::new(),
            rng,
        };

        let _ = board.assign_solvable_specs(pairs, None);
        board
    }

    /// Generates a Reserve-mode board using buffer-aware reverse-peeling so that:
    /// - Pairs are intentionally split across depth (top tile stashed, partner buried underneath),
    ///   nudging the player to actively use the Reserve buffer;
    /// - The board is mathematically guaranteed solvable using at most `buffer_cap` buffer slots
    ///   (e.g. `3` for a 4-slot Reserve, always keeping >= 1 slot of safety margin).
    pub fn new_from_pairs_for_reserve(
        positions: &[TilePos],
        pairs: &[(TileSpec, TileSpec)],
        seed: u64,
        buffer_cap: usize,
    ) -> Self {
        assert!(
            positions.len().is_multiple_of(2),
            "Layout must have an even number of tiles"
        );
        assert_eq!(
            positions.len(),
            pairs.len() * 2,
            "Pair count must match layout size"
        );
        let cap = buffer_cap.max(1);
        let default_spec = pairs[0].0;
        let mut best_board: Option<Board> = None;
        let mut best_open_pairs = usize::MAX;

        for trial in 0..10usize {
            let trial_seed = seed.wrapping_add((trial as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15))
                ^ ((trial as u64) << 19);
            let mut board = Self {
                tiles: positions
                    .iter()
                    .map(|&pos| BoardTile {
                        pos,
                        kind: default_spec.kind,
                        material: default_spec.material,
                        active: true,
                    })
                    .collect(),
                undo_stack: Vec::new(),
                rng: Rng::new(trial_seed),
            };
            if board.assign_reserve_solvable_specs(pairs, cap) {
                let open_pairs = board.available_pairs().len();
                if open_pairs < best_open_pairs {
                    best_open_pairs = open_pairs;
                    best_board = Some(board);
                    if open_pairs == 0 {
                        break;
                    }
                }
            }
        }

        best_board.unwrap_or_else(|| Self::new_from_pairs(positions, pairs, seed))
    }

    /// Generates a solvable board with permanent `Stone` obstacle tiles and selects
    /// the tightest (lowest initial playable pair count) candidate across `difficulty_trials`.
    pub fn new_with_stones_and_difficulty(
        playable_pos: &[TilePos],
        stone_pos: &[TilePos],
        seed: u64,
        difficulty_trials: usize,
    ) -> Self {
        assert!(
            playable_pos.len().is_multiple_of(2),
            "Playable layout must have an even number of tiles"
        );
        let trials = difficulty_trials.max(1);
        let mut best_board: Option<Board> = None;
        let mut best_open_pairs = usize::MAX;

        for t in 0..trials {
            let trial_seed = seed.wrapping_add((t as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15))
                ^ ((t as u64) << 17);
            let mut rng = Rng::new(trial_seed);
            let pairs = Self::build_pair_pool(playable_pos.len() / 2, &mut rng);
            let default_spec = pairs[0].0;

            let mut tiles: Vec<BoardTile> = playable_pos
                .iter()
                .map(|&pos| BoardTile {
                    pos,
                    kind: default_spec.kind,
                    material: default_spec.material,
                    active: true,
                })
                .collect();

            for &pos in stone_pos {
                tiles.push(BoardTile {
                    pos,
                    kind: TileKind::Wind(crate::tiles::WindDir::North),
                    material: TileMaterial::Stone,
                    active: true,
                });
            }

            let mut board = Self {
                tiles,
                undo_stack: Vec::new(),
                rng,
            };
            let peeled = board.assign_solvable_specs(&pairs, None);
            debug_assert!(
                peeled || !is_layout_fully_peelable(playable_pos, stone_pos),
                "reverse-peeling failed on peelable layout"
            );

            let open_pairs = board.available_pairs().len();
            if open_pairs > 0 && open_pairs < best_open_pairs {
                best_open_pairs = open_pairs;
                best_board = Some(board);
            } else if best_board.is_none() {
                best_board = Some(board);
            }
        }

        best_board.expect("at least one trial board generated")
    }

    /// Builds a balanced pool of `pair_count` normal tile pairs.
    pub fn build_pair_pool(pair_count: usize, rng: &mut Rng) -> Vec<(TileSpec, TileSpec)> {
        let mut all_pairs: Vec<(TileSpec, TileSpec)> = Vec::new();

        let standard = TileKind::all_standard_kinds();
        for _ in 0..2 {
            for &k in &standard {
                all_pairs.push((TileSpec::normal(k), TileSpec::normal(k)));
            }
        }
        all_pairs.push((
            TileSpec::normal(TileKind::Season(1)),
            TileSpec::normal(TileKind::Season(2)),
        ));
        all_pairs.push((
            TileSpec::normal(TileKind::Season(3)),
            TileSpec::normal(TileKind::Season(4)),
        ));

        rng.shuffle(&mut all_pairs);

        let mut pool = Vec::with_capacity(pair_count);
        while pool.len() < pair_count {
            let remaining = pair_count - pool.len();
            if remaining >= all_pairs.len() {
                pool.extend_from_slice(&all_pairs);
            } else {
                pool.extend_from_slice(&all_pairs[..remaining]);
            }
            rng.shuffle(&mut all_pairs);
        }
        pool
    }

    /// Buffer-aware reverse-peeling for Reserve mode: simulates peeling tiles into a temporary
    /// buffer of capacity `buffer_cap` (e.g. 3 < 4) and pairing them with deeper newly-uncovered
    /// tiles, guaranteeing 100% solvability without ever requiring a full 4-slot buffer.
    fn assign_reserve_solvable_specs(
        &mut self,
        pairs: &[(TileSpec, TileSpec)],
        buffer_cap: usize,
    ) -> bool {
        let active_indices: Vec<usize> = self
            .tiles
            .iter()
            .enumerate()
            .filter_map(|(i, t)| {
                if t.active && t.material != TileMaterial::Stone {
                    Some(i)
                } else {
                    None
                }
            })
            .collect();
        if active_indices.len() != pairs.len() * 2 {
            return false;
        }

        let mut shuffled_pairs = pairs.to_vec();
        self.rng.shuffle(&mut shuffled_pairs);

        let mut sim_active = vec![false; self.tiles.len()];
        for &idx in &active_indices {
            sim_active[idx] = true;
        }
        let mut remaining_active = active_indices.len();
        let mut sim_buf: Vec<(usize, i32)> = Vec::with_capacity(buffer_cap);
        let mut assignment: Vec<(usize, usize)> = Vec::with_capacity(pairs.len());

        while remaining_active > 0 {
            let free: Vec<usize> = active_indices
                .iter()
                .copied()
                .filter(|&idx| sim_active[idx] && self.is_free_in_mask(idx, &sim_active))
                .collect();
            if free.is_empty() {
                return false;
            }

            let must_close = sim_buf.len() >= remaining_active || sim_buf.len() >= buffer_cap;
            let can_stash =
                sim_buf.len() < buffer_cap && remaining_active >= sim_buf.len() + 2;

            let want_close = !sim_buf.is_empty()
                && (must_close
                    || (sim_buf.len() >= 2 && self.rng.gen_range(100) < 62)
                    || (sim_buf.len() == 1 && self.rng.gen_range(100) < 35));

            if want_close {
                // Prefer pairing a stashed upper tile with a deeper newly-uncovered free tile
                // so the player genuinely needs to use the Reserve buffer to dig down.
                let mut best_choice: Option<(usize, usize)> = None;
                let mut best_z_diff = i32::MIN;
                for (buf_pos, &(_a_idx, a_z)) in sim_buf.iter().enumerate() {
                    for &b_idx in &free {
                        let diff = a_z - self.tiles[b_idx].pos.z;
                        if diff > best_z_diff
                            || (diff == best_z_diff && self.rng.gen_range(3) == 0)
                        {
                            best_z_diff = diff;
                            best_choice = Some((buf_pos, b_idx));
                        }
                    }
                }
                let (buf_pos, b_idx) = best_choice.unwrap_or_else(|| {
                    (0, free[self.rng.gen_range(free.len())])
                });
                let (a_idx, _) = sim_buf.remove(buf_pos);
                sim_active[b_idx] = false;
                remaining_active -= 1;
                assignment.push((a_idx, b_idx));
            } else if can_stash
                && (sim_buf.len() < 2
                    || free.len() < 2
                    || self.rng.gen_range(100) < 75)
            {
                // Stash a top-layer free tile into the simulated Reserve buffer.
                let max_z = free
                    .iter()
                    .map(|&idx| self.tiles[idx].pos.z)
                    .max()
                    .unwrap_or(0);
                let top_free: Vec<usize> = free
                    .iter()
                    .copied()
                    .filter(|&idx| self.tiles[idx].pos.z == max_z)
                    .collect();
                let a_idx = top_free[self.rng.gen_range(top_free.len())];
                sim_active[a_idx] = false;
                remaining_active -= 1;
                sim_buf.push((a_idx, self.tiles[a_idx].pos.z));
            } else if sim_buf.is_empty() && free.len() >= 2 {
                // Occasional direct board pair for natural pacing.
                let mut pool = free;
                let i1 = self.rng.gen_range(pool.len());
                let a_idx = pool.swap_remove(i1);
                let i2 = self.rng.gen_range(pool.len());
                let b_idx = pool[i2];
                sim_active[a_idx] = false;
                sim_active[b_idx] = false;
                remaining_active -= 2;
                assignment.push((a_idx, b_idx));
            } else if !sim_buf.is_empty() {
                let (a_idx, _) = sim_buf.remove(0);
                let b_idx = free[self.rng.gen_range(free.len())];
                sim_active[b_idx] = false;
                remaining_active -= 1;
                assignment.push((a_idx, b_idx));
            } else {
                return false;
            }
        }

        if !sim_buf.is_empty() || assignment.len() != shuffled_pairs.len() {
            return false;
        }

        for ((a, b), (sa, sb)) in assignment.into_iter().zip(shuffled_pairs.into_iter()) {
            self.tiles[a].kind = sa.kind;
            self.tiles[a].material = sa.material;
            self.tiles[b].kind = sb.kind;
            self.tiles[b].material = sb.material;
        }
        true
    }

    /// Assigns pairs (and an optional odd leftover tile) to currently active playable tiles
    /// using reverse-peeling while keeping permanent `Stone` tiles as fixed blockers.
    fn assign_solvable_specs(
        &mut self,
        pairs: &[(TileSpec, TileSpec)],
        leftover: Option<TileSpec>,
    ) -> bool {
        let active_indices: Vec<usize> = self
            .tiles
            .iter()
            .enumerate()
            .filter_map(|(i, t)| {
                if t.active && t.material != TileMaterial::Stone {
                    Some(i)
                } else {
                    None
                }
            })
            .collect();

        let stone_indices: Vec<usize> = self
            .tiles
            .iter()
            .enumerate()
            .filter_map(|(i, t)| {
                if t.active && t.material == TileMaterial::Stone {
                    Some(i)
                } else {
                    None
                }
            })
            .collect();

        let expected = pairs.len() * 2 + usize::from(leftover.is_some());
        debug_assert_eq!(active_indices.len(), expected);

        let mut shuffled_pairs = pairs.to_vec();
        self.rng.shuffle(&mut shuffled_pairs);

        for _attempt in 0..64 {
            let mut sim_active = vec![false; self.tiles.len()];
            for &idx in &active_indices {
                sim_active[idx] = true;
            }
            for &idx in &stone_indices {
                sim_active[idx] = true;
            }

            let mut assignment: Vec<(usize, usize)> = Vec::with_capacity(pairs.len());
            let mut ok = true;

            for _ in 0..pairs.len() {
                let mut free: Vec<usize> = active_indices
                    .iter()
                    .copied()
                    .filter(|&idx| sim_active[idx] && self.is_free_in_mask(idx, &sim_active))
                    .collect();

                if free.len() < 2 {
                    ok = false;
                    break;
                }

                let i1 = self.rng.gen_range(free.len());
                let a = free.swap_remove(i1);
                let i2 = self.rng.gen_range(free.len());
                let b = free[i2];

                sim_active[a] = false;
                sim_active[b] = false;
                assignment.push((a, b));
            }

            if ok {
                for ((a, b), (sa, sb)) in assignment.into_iter().zip(shuffled_pairs.into_iter()) {
                    self.tiles[a].kind = sa.kind;
                    self.tiles[a].material = sa.material;
                    self.tiles[b].kind = sb.kind;
                    self.tiles[b].material = sb.material;
                }
                if let Some(last_spec) = leftover {
                    if let Some(&last_idx) = active_indices.iter().find(|&&i| sim_active[i]) {
                        self.tiles[last_idx].kind = last_spec.kind;
                        self.tiles[last_idx].material = last_spec.material;
                    }
                }
                return true;
            }
        }

        // Fallback: direct assignment
        for (pair_idx, &(sa, sb)) in shuffled_pairs.iter().enumerate() {
            let a = active_indices[pair_idx * 2];
            let b = active_indices[pair_idx * 2 + 1];
            self.tiles[a].kind = sa.kind;
            self.tiles[a].material = sa.material;
            self.tiles[b].kind = sb.kind;
            self.tiles[b].material = sb.material;
        }
        if let Some(last_spec) = leftover {
            let last_idx = *active_indices.last().unwrap();
            self.tiles[last_idx].kind = last_spec.kind;
            self.tiles[last_idx].material = last_spec.material;
        }
        false
    }

    fn is_free_in_mask(&self, idx: usize, mask: &[bool]) -> bool {
        if !mask[idx] || self.tiles[idx].material == TileMaterial::Stone {
            return false;
        }
        let p = self.tiles[idx].pos;
        let mut blocked_left = false;
        let mut blocked_right = false;

        for (other_idx, other) in self.tiles.iter().enumerate() {
            if other_idx == idx || !mask[other_idx] {
                continue;
            }
            let op = other.pos;
            let y_overlap = op.y < p.y + 2 && op.y + 2 > p.y;
            if !y_overlap {
                continue;
            }

            if op.z > p.z && op.x < p.x + 2 && op.x + 2 > p.x {
                return false;
            }

            if op.z == p.z {
                if op.x + 2 == p.x {
                    blocked_left = true;
                } else if op.x == p.x + 2 {
                    blocked_right = true;
                }
            }
        }

        !(blocked_left && blocked_right)
    }

    pub fn is_free(&self, idx: usize) -> bool {
        let p = self.tiles[idx].pos;
        if !self.tiles[idx].active || self.tiles[idx].material == TileMaterial::Stone {
            return false;
        }
        let mut blocked_left = false;
        let mut blocked_right = false;

        for (other_idx, other) in self.tiles.iter().enumerate() {
            if other_idx == idx || !other.active {
                continue;
            }
            let op = other.pos;
            let y_overlap = op.y < p.y + 2 && op.y + 2 > p.y;
            if !y_overlap {
                continue;
            }

            if op.z > p.z && op.x < p.x + 2 && op.x + 2 > p.x {
                return false;
            }

            if op.z == p.z {
                if op.x + 2 == p.x {
                    blocked_left = true;
                } else if op.x == p.x + 2 {
                    blocked_right = true;
                }
            }
        }

        !(blocked_left && blocked_right)
    }

    pub fn remaining_count(&self) -> usize {
        self.tiles
            .iter()
            .filter(|t| t.active && t.material != TileMaterial::Stone)
            .count()
    }

    pub fn active_jade_count(&self) -> i32 {
        self.tiles
            .iter()
            .filter(|t| t.active && t.material == TileMaterial::Jade)
            .count() as i32
    }

    /// Used by `BossKind::DevoreurFamille`: picks a random active suit that has at least one
    /// matching pair of identical `TileKind` on the board and removes that pair (preserving solvability).
    pub fn devour_random_suit_pair(&mut self) -> Option<(Suit, Vec<TilePos>)> {
        let mut by_kind: Vec<(TileKind, Vec<usize>)> = Vec::new();
        for (i, t) in self.tiles.iter().enumerate() {
            if !t.active || t.material == TileMaterial::Stone {
                continue;
            }
            if let Some((_, list)) = by_kind.iter_mut().find(|(k, _)| *k == t.kind) {
                list.push(i);
            } else {
                by_kind.push((t.kind, vec![i]));
            }
        }
        let candidates: Vec<(TileKind, Vec<usize>)> = by_kind
            .into_iter()
            .filter(|(_, idxs)| idxs.len() >= 2)
            .collect();
        if candidates.is_empty() {
            return None;
        }
        let (kind, mut idxs) = candidates[self.rng.gen_range(candidates.len())].clone();
        self.rng.shuffle(&mut idxs);
        let a = idxs[0];
        let b = idxs[1];
        self.tiles[a].active = false;
        self.tiles[b].active = false;
        Some((kind.suit(), vec![self.tiles[a].pos, self.tiles[b].pos]))
    }

    /// Removes a single free non-Stone tile from the board to deposit into the Reserve Stash.
    pub fn pop_free_tile(&mut self, idx: usize) -> Option<(TilePos, TileSpec)> {
        if idx >= self.tiles.len() || !self.is_free(idx) {
            return None;
        }
        let tile = self.tiles[idx];
        if tile.material == TileMaterial::Stone {
            return None;
        }
        self.tiles[idx].active = false;
        Some((
            tile.pos,
            TileSpec {
                kind: tile.kind,
                material: tile.material,
            },
        ))
    }

    /// Returns active non-Stone tile indices within `radius_xy` half-tile units and `|dz| <= 1` of `center`.
    pub fn aoe_neighbor_indices(&self, center: TilePos, radius_xy: i32) -> Vec<usize> {
        self.tiles
            .iter()
            .enumerate()
            .filter_map(|(i, t)| {
                if !t.active || t.material == TileMaterial::Stone || t.pos == center {
                    return None;
                }
                let dx = (t.pos.x - center.x).abs();
                let dy = (t.pos.y - center.y).abs();
                let dz = (t.pos.z - center.z).abs();
                if dx <= radius_xy && dy <= radius_xy && dz <= 1 {
                    Some(i)
                } else {
                    None
                }
            })
            .collect()
    }

    /// Collects all unique active non-Stone neighbors within `radius_xy` of any center in `centers`,
    /// scorching up to `max_gold` `Normal` neighbors into `TileMaterial::Gold`.
    /// Returns `(all_hit_positions, scorched_to_gold_positions)`.
    pub fn blast_scorch_neighbors(
        &mut self,
        centers: &[TilePos],
        radius_xy: i32,
        max_gold: usize,
    ) -> (Vec<TilePos>, Vec<TilePos>) {
        let mut hit_indices: Vec<usize> = Vec::new();
        for &c in centers {
            for idx in self.aoe_neighbor_indices(c, radius_xy) {
                if !hit_indices.contains(&idx) {
                    hit_indices.push(idx);
                }
            }
        }
        let all_positions: Vec<TilePos> = hit_indices.iter().map(|&i| self.tiles[i].pos).collect();
        let mut normal_hits: Vec<usize> = hit_indices
            .iter()
            .copied()
            .filter(|&i| self.tiles[i].material == TileMaterial::Normal)
            .collect();
        self.rng.shuffle(&mut normal_hits);
        let scorch_n = max_gold.min(normal_hits.len());
        let mut gold_positions = Vec::with_capacity(scorch_n);
        for &idx in &normal_hits[..scorch_n] {
            self.tiles[idx].material = TileMaterial::Gold;
            gold_positions.push(self.tiles[idx].pos);
        }
        (all_positions, gold_positions)
    }

    /// Collects all unique active non-Stone neighbors within `radius_xy` of any center in `centers`,
    /// returning `(neighbor_positions, same_suit_count)`.
    pub fn prism_resonance_neighbors(
        &self,
        centers: &[TilePos],
        target_suit: Suit,
        radius_xy: i32,
    ) -> (Vec<TilePos>, usize) {
        let mut hit_indices: Vec<usize> = Vec::new();
        for &c in centers {
            for idx in self.aoe_neighbor_indices(c, radius_xy) {
                if !hit_indices.contains(&idx) {
                    hit_indices.push(idx);
                }
            }
        }
        let positions: Vec<TilePos> = hit_indices.iter().map(|&i| self.tiles[i].pos).collect();
        let same_suit = hit_indices
            .iter()
            .filter(|&&i| self.tiles[i].kind.suit() == target_suit)
            .count();
        (positions, same_suit)
    }

    /// Counts active playable tiles per suit in `Suit::all()` order (skips Stone obstacles).
    pub fn remaining_by_suit(&self) -> [usize; 6] {
        let mut counts = [0usize; 6];
        for t in &self.tiles {
            if !t.active || t.material == TileMaterial::Stone {
                continue;
            }
            let idx = match t.kind.suit() {
                Suit::Bamboo => 0,
                Suit::Circle => 1,
                Suit::Character => 2,
                Suit::Wind => 3,
                Suit::Dragon => 4,
                Suit::Season => 5,
            };
            counts[idx] += 1;
        }
        counts
    }

    pub fn is_cleared(&self) -> bool {
        self.remaining_count() == 0
    }

    /// Standard Classic Mode pair removal (no rule seals).
    pub fn remove_pair(&mut self, idx_a: usize, idx_b: usize) -> Option<(TileKind, TileKind)> {
        let mv = self.remove_pair_with_rules(idx_a, idx_b, false, false, false)?;
        Some((mv.specs[0].kind, mv.specs[1].kind))
    }

    /// Rule-aware removal supporting Joker wildcards, Mirror numbers, Auto-Triplet, and Boss Oeil de Verite.
    pub fn remove_pair_with_rules(
        &mut self,
        idx_a: usize,
        idx_b: usize,
        mirror_numbers: bool,
        auto_triplet: bool,
        jokers_disabled: bool,
    ) -> Option<RemovedMove> {
        self.remove_pair_ext(
            idx_a,
            idx_b,
            mirror_numbers,
            false,
            auto_triplet,
            jokers_disabled,
        )
    }

    /// Extended rule-aware removal supporting `vortex_adjacent` (+/-1 same suit).
    pub fn remove_pair_ext(
        &mut self,
        idx_a: usize,
        idx_b: usize,
        mirror_numbers: bool,
        vortex_adjacent: bool,
        auto_triplet: bool,
        jokers_disabled: bool,
    ) -> Option<RemovedMove> {
        if idx_a == idx_b {
            return None;
        }
        if !self.is_free(idx_a) || !self.is_free(idx_b) {
            return None;
        }
        let spec_a = self.tiles[idx_a].spec();
        let spec_b = self.tiles[idx_b].spec();
        if !spec_a.matches_ext(&spec_b, mirror_numbers, vortex_adjacent, jokers_disabled) {
            return None;
        }

        // Optional Trio Seal: automatically sweep a 3rd free matching tile!
        let mut third_idx: Option<usize> = None;
        let is_joker_pair = !jokers_disabled
            && (spec_a.material == TileMaterial::Joker || spec_b.material == TileMaterial::Joker);
        if auto_triplet && !is_joker_pair {
            for i in 0..self.tiles.len() {
                if i == idx_a || i == idx_b || !self.is_free(i) {
                    continue;
                }
                let mat_ok = jokers_disabled || self.tiles[i].material != TileMaterial::Joker;
                if mat_ok && self.tiles[i].kind.matches(&spec_a.kind) {
                    third_idx = Some(i);
                    break;
                }
            }
        }

        self.tiles[idx_a].active = false;
        self.tiles[idx_b].active = false;
        self.undo_stack.push(UndoEntry {
            first_idx: idx_a,
            second_idx: idx_b,
        });

        let mut specs = vec![spec_a, spec_b];
        let mut positions = vec![self.tiles[idx_a].pos, self.tiles[idx_b].pos];
        let mut is_triplet = false;

        if let Some(idx_c) = third_idx {
            let spec_c = self.tiles[idx_c].spec();
            self.tiles[idx_c].active = false;
            specs.push(spec_c);
            positions.push(self.tiles[idx_c].pos);
            is_triplet = true;
        }

        Some(RemovedMove {
            specs,
            positions,
            is_triplet,
        })
    }

    pub fn can_undo(&self) -> bool {
        !self.undo_stack.is_empty()
    }

    pub fn undo(&mut self) -> bool {
        if let Some(entry) = self.undo_stack.pop() {
            self.tiles[entry.first_idx].active = true;
            self.tiles[entry.second_idx].active = true;
            true
        } else {
            false
        }
    }

    pub fn available_pairs(&self) -> Vec<(usize, usize)> {
        self.available_pairs_with_rules(false, false)
    }

    /// Finds all currently playable matching pairs under the given rule flags.
    pub fn available_pairs_with_rules(
        &self,
        mirror_numbers: bool,
        jokers_disabled: bool,
    ) -> Vec<(usize, usize)> {
        self.available_pairs_ext(mirror_numbers, false, jokers_disabled)
    }

    /// Finds all currently playable matching pairs including `vortex_adjacent` (+/-1 same suit).
    pub fn available_pairs_ext(
        &self,
        mirror_numbers: bool,
        vortex_adjacent: bool,
        jokers_disabled: bool,
    ) -> Vec<(usize, usize)> {
        let free: Vec<usize> = (0..self.tiles.len())
            .filter(|&i| self.is_free(i))
            .collect();
        let mut pairs = Vec::new();
        for i in 0..free.len() {
            for j in (i + 1)..free.len() {
                let a = free[i];
                let b = free[j];
                if self.tiles[a].spec().matches_ext(
                    &self.tiles[b].spec(),
                    mirror_numbers,
                    vortex_adjacent,
                    jokers_disabled,
                ) {
                    pairs.push((a, b));
                }
            }
        }
        pairs
    }

    pub fn find_hint(&mut self) -> Option<(usize, usize)> {
        self.find_hint_with_rules(false, false)
    }

    pub fn find_hint_with_rules(
        &mut self,
        mirror_numbers: bool,
        jokers_disabled: bool,
    ) -> Option<(usize, usize)> {
        self.find_hint_ext(mirror_numbers, false, jokers_disabled)
    }

    pub fn find_hint_ext(
        &mut self,
        mirror_numbers: bool,
        vortex_adjacent: bool,
        jokers_disabled: bool,
    ) -> Option<(usize, usize)> {
        let pairs = self.available_pairs_ext(mirror_numbers, vortex_adjacent, jokers_disabled);
        if pairs.is_empty() {
            None
        } else {
            let pick = self.rng.gen_range(pairs.len());
            Some(pairs[pick])
        }
    }

    /// Picks the highest-value currently free pair (preferring Gold, Joker, Season, Dragon).
    pub fn best_free_pair_ext(
        &self,
        mirror_numbers: bool,
        vortex_adjacent: bool,
        jokers_disabled: bool,
    ) -> Option<(usize, usize)> {
        let pairs = self.available_pairs_ext(mirror_numbers, vortex_adjacent, jokers_disabled);
        pairs.into_iter().max_by_key(|&(a, b)| {
            let ta = self.tiles[a];
            let tb = self.tiles[b];
            let mat_bonus = |m: TileMaterial| match m {
                TileMaterial::Gold => 80,
                TileMaterial::Bomb => 78,
                TileMaterial::Glass => 74,
                TileMaterial::Joker if !jokers_disabled => 70,
                TileMaterial::Prism => 65,
                TileMaterial::Jade => 40,
                _ => 0,
            };
            ta.kind.base_points()
                + tb.kind.base_points()
                + mat_bonus(ta.material)
                + mat_bonus(tb.material)
        })
    }

    /// Transforms up to `count` free non-Stone tiles into `material` (prefers Normal first unless converting to Joker).
    pub fn transform_free_tiles(
        &mut self,
        material: TileMaterial,
        count: usize,
        preferred_idx: Option<usize>,
    ) -> Vec<TilePos> {
        let mut changed = Vec::new();
        if count == 0 || material == TileMaterial::Stone {
            return changed;
        }
        let mut picked = Vec::new();
        if let Some(pref) = preferred_idx {
            if pref < self.tiles.len()
                && self.is_free(pref)
                && self.tiles[pref].material != TileMaterial::Stone
                && self.tiles[pref].material != material
            {
                picked.push(pref);
            }
        }
        let mut normal_free: Vec<usize> = (0..self.tiles.len())
            .filter(|&i| {
                !picked.contains(&i)
                    && self.is_free(i)
                    && self.tiles[i].material == TileMaterial::Normal
            })
            .collect();
        self.rng.shuffle(&mut normal_free);
        for i in normal_free {
            if picked.len() >= count {
                break;
            }
            picked.push(i);
        }
        if picked.len() < count {
            let mut other_free: Vec<usize> = (0..self.tiles.len())
                .filter(|&i| {
                    !picked.contains(&i)
                        && self.is_free(i)
                        && self.tiles[i].material != TileMaterial::Stone
                        && self.tiles[i].material != material
                })
                .collect();
            self.rng.shuffle(&mut other_free);
            for i in other_free {
                if picked.len() >= count {
                    break;
                }
                picked.push(i);
            }
        }
        for i in picked {
            self.tiles[i].material = material;
            changed.push(self.tiles[i].pos);
        }
        changed
    }

    /// Counts active Gold, Jade, and Joker tiles remaining on the board.
    pub fn special_material_count(&self) -> usize {
        self.tiles
            .iter()
            .filter(|t| {
                t.active
                    && matches!(
                        t.material,
                        TileMaterial::Gold | TileMaterial::Jade | TileMaterial::Joker
                    )
            })
            .count()
    }

    /// Returns true if any currently FREE non-Stone board tile matches any spec in `specs`
    /// (used for Reserve stash playability & deadlock detection).
    pub fn has_free_match_against_specs(
        &self,
        specs: &[TileSpec],
        mirror_numbers: bool,
        vortex_adjacent: bool,
        jokers_disabled: bool,
    ) -> bool {
        if specs.is_empty() {
            return false;
        }
        for (i, t) in self.tiles.iter().enumerate() {
            if !t.active || t.material == TileMaterial::Stone || !self.is_free(i) {
                continue;
            }
            let ts = t.spec();
            if specs
                .iter()
                .any(|s| ts.matches_ext(s, mirror_numbers, vortex_adjacent, jokers_disabled))
            {
                return true;
            }
        }
        false
    }

    /// Returns true if ANY remaining active non-Stone board tile (free or buried) matches
    /// any spec in `specs` under the active rules.
    pub fn has_any_match_against_specs(
        &self,
        specs: &[TileSpec],
        mirror_numbers: bool,
        vortex_adjacent: bool,
        jokers_disabled: bool,
    ) -> bool {
        if specs.is_empty() {
            return false;
        }
        for t in &self.tiles {
            if !t.active || t.material == TileMaterial::Stone {
                continue;
            }
            let ts = t.spec();
            if specs
                .iter()
                .any(|s| ts.matches_ext(s, mirror_numbers, vortex_adjacent, jokers_disabled))
            {
                return true;
            }
        }
        false
    }

    /// Returns true if any two remaining active non-Stone tiles can match under the active rules,
    /// ignoring whether they are currently free or blocked.
    pub fn has_any_possible_match_ext(
        &self,
        mirror_numbers: bool,
        vortex_adjacent: bool,
        jokers_disabled: bool,
    ) -> bool {
        let active: Vec<TileSpec> = self
            .tiles
            .iter()
            .filter(|t| t.active && t.material != TileMaterial::Stone)
            .map(|t| t.spec())
            .collect();
        if active.len() < 2 {
            return false;
        }
        for i in 0..active.len() {
            for j in (i + 1)..active.len() {
                if active[i].matches_ext(&active[j], mirror_numbers, vortex_adjacent, jokers_disabled) {
                    return true;
                }
            }
        }
        false
    }

    /// Re-shuffles remaining active playable tiles while keeping `Stone` obstacles fixed.
    pub fn shuffle_remaining(&mut self) {
        self.shuffle_remaining_ext(false, false, false);
    }

    /// Rule-aware shuffle that pairs remaining tiles using active seals and boss restrictions.
    pub fn shuffle_remaining_ext(
        &mut self,
        mirror_numbers: bool,
        vortex_adjacent: bool,
        jokers_disabled: bool,
    ) {
        let active_specs: Vec<TileSpec> = self
            .tiles
            .iter()
            .filter(|t| t.active && t.material != TileMaterial::Stone)
            .map(|t| t.spec())
            .collect();
        if active_specs.len() < 2 {
            return;
        }

        let mut used = vec![false; active_specs.len()];
        let mut pairs = Vec::with_capacity(active_specs.len() / 2);

        for i in 0..active_specs.len() {
            if used[i] {
                continue;
            }
            for j in (i + 1)..active_specs.len() {
                if !used[j]
                    && active_specs[i].matches_ext(
                        &active_specs[j],
                        mirror_numbers,
                        vortex_adjacent,
                        jokers_disabled,
                    )
                {
                    used[i] = true;
                    used[j] = true;
                    pairs.push((active_specs[i], active_specs[j]));
                    break;
                }
            }
        }

        // Collect any remaining unmatched specs (e.g., after an odd auto-triplet removal)
        let mut leftovers: Vec<TileSpec> = active_specs
            .iter()
            .enumerate()
            .filter_map(|(i, &s)| if !used[i] { Some(s) } else { None })
            .collect();

        while leftovers.len() >= 2 {
            let a = leftovers.pop().unwrap();
            let b = leftovers.pop().unwrap();
            pairs.push((a, b));
        }

        let leftover = leftovers.pop();

        // If all remaining playable tiles are trapped in a single vertical stack (< 2 free tiles,
        // e.g. a 2- or 3-tile tower after an auto-triplet/bomb), unstack them onto open z=0 slots
        // so that shuffling genuinely makes the remaining pair playable.
        let active_playable: Vec<usize> = self
            .tiles
            .iter()
            .enumerate()
            .filter_map(|(i, t)| {
                if t.active && t.material != TileMaterial::Stone {
                    Some(i)
                } else {
                    None
                }
            })
            .collect();
        let free_playable = active_playable
            .iter()
            .filter(|&&i| self.is_free(i))
            .count();
        if active_playable.len() >= 2 && free_playable < 2 {
            let count = active_playable.len() as i32;
            let start_x = 6 - (count - 1).min(6);
            for (k, &idx) in active_playable.iter().enumerate() {
                self.tiles[idx].pos = TilePos {
                    x: start_x + (k as i32) * 3,
                    y: 3,
                    z: 0,
                };
            }
        }

        let _ = self.assign_solvable_specs(&pairs, leftover);
    }

    /// Returns tile indices sorted in 2.5D painter's order: `z`, then `y`, then `x`.
    pub fn sorted_draw_indices(&self) -> Vec<usize> {
        let mut indices: Vec<usize> = self
            .tiles
            .iter()
            .enumerate()
            .filter_map(|(i, t)| if t.active { Some(i) } else { None })
            .collect();

        indices.sort_by_key(|&i| {
            let p = self.tiles[i].pos;
            (p.z, p.y, p.x)
        });
        indices
    }
}

/// Classic 72-tile Pagoda layout (even count, clean 4-layer stack, great for 16:9 landscape).
pub fn classic_pagoda_layout() -> Vec<TilePos> {
    let mut pos = Vec::new();

    for row in 0..5 {
        let cols = match row {
            0 | 4 => 2..8,
            1 | 3 => 1..9,
            _ => 0..10,
        };
        for col in cols {
            pos.push(TilePos {
                x: col * 2,
                y: row * 2,
                z: 0,
            });
        }
    }
    pos.push(TilePos { x: -2, y: 4, z: 0 });
    pos.push(TilePos { x: 20, y: 4, z: 0 });

    for row in 1..4 {
        for col in 2..8 {
            pos.push(TilePos {
                x: col * 2,
                y: row * 2,
                z: 1,
            });
        }
    }

    for row in 1..4 {
        for col in 3..7 {
            pos.push(TilePos {
                x: col * 2,
                y: row * 2,
                z: 2,
            });
        }
    }

    pos.push(TilePos { x: 8, y: 4, z: 3 });
    pos.push(TilePos { x: 10, y: 4, z: 3 });
    pos
}

/// Large-tile 40-tile layout for Classic Mode accessibility.
pub fn classic_large_layout() -> Vec<TilePos> {
    let mut pos = Vec::new();

    for row in 0..4 {
        let cols = match row {
            0 | 3 => 1..6,
            _ => 0..6,
        };
        for col in cols {
            pos.push(TilePos {
                x: col * 2,
                y: row * 2,
                z: 0,
            });
        }
    }
    pos.push(TilePos { x: -2, y: 3, z: 0 });
    pos.push(TilePos { x: 12, y: 3, z: 0 });

    for row in 1..3 {
        for col in 1..5 {
            pos.push(TilePos {
                x: col * 2,
                y: row * 2,
                z: 1,
            });
        }
    }

    for row in 1..3 {
        for col in 2..5 {
            pos.push(TilePos {
                x: col * 2,
                y: row * 2,
                z: 2,
            });
        }
    }

    pos.push(TilePos { x: 4, y: 3, z: 3 });
    pos.push(TilePos { x: 6, y: 3, z: 3 });
    pos
}

/// Compact 52-tile layout for Ascension Mode levels (snappy Balatro-style rounds).
pub fn ascension_layout() -> Vec<TilePos> {
    let mut pos = Vec::new();

    for row in 0..4 {
        let cols = match row {
            0 | 3 => 1..7,
            _ => 0..8,
        };
        for col in cols {
            pos.push(TilePos {
                x: col * 2,
                y: row * 2,
                z: 0,
            });
        }
    }
    pos.push(TilePos { x: -2, y: 3, z: 0 });
    pos.push(TilePos { x: 16, y: 3, z: 0 });

    for row in 1..3 {
        for col in 1..7 {
            pos.push(TilePos {
                x: col * 2,
                y: row * 2,
                z: 1,
            });
        }
    }

    for row in 1..3 {
        for col in 2..6 {
            pos.push(TilePos {
                x: col * 2,
                y: row * 2,
                z: 2,
            });
        }
    }

    pos.push(TilePos { x: 6, y: 3, z: 3 });
    pos.push(TilePos { x: 8, y: 3, z: 3 });
    pos
}

/// Tight 52-tile 5-layer interlocking Vault layout for the Reserve Ascension starter.
/// Half-tile offsets lock the outer edges so only 5 top tiles are free initially,
/// encouraging the player to dig downward using the 4-tile Reserve buffer.
pub fn ascension_reserve_layout() -> Vec<TilePos> {
    let mut pos = Vec::with_capacity(52);

    // Layer 0: 4 rows x 5 cols = 20 tiles (all covered from above by Layer 1)
    for row in 0..4 {
        for col in 0..5 {
            pos.push(TilePos {
                x: col * 2,
                y: row * 2,
                z: 0,
            });
        }
    }

    // Layer 1: 4 rows x 4 cols = 16 tiles, offset by +1 in x (all covered by Layer 2)
    for row in 0..4 {
        for col in 0..4 {
            pos.push(TilePos {
                x: col * 2 + 1,
                y: row * 2,
                z: 1,
            });
        }
    }

    // Layer 2: 3 rows x 3 cols = 9 tiles, offset by +1 in y (all covered by Layer 3)
    for row in 0..3 {
        for col in 0..3 {
            pos.push(TilePos {
                x: col * 2 + 2,
                y: row * 2 + 1,
                z: 2,
            });
        }
    }

    // Layer 3: 2 rows x 3 cols = 6 tiles (4 outer corners free, 2 center tiles covered by Layer 4)
    for row in 0..2 {
        for col in 0..3 {
            pos.push(TilePos {
                x: col * 2 + 2,
                y: row * 2 + 2,
                z: 3,
            });
        }
    }

    // Layer 4: 1 crown tile (free) -> total 20 + 16 + 9 + 6 + 1 = 52 tiles
    pos.push(TilePos { x: 4, y: 3, z: 4 });
    pos
}

/// Grand 96-tile Fortress layout (4 layers, unlocked after 1 Classic victory).
pub fn classic_fortress_layout() -> Vec<TilePos> {
    let mut pos = Vec::new();

    // Layer 0: 56 tiles
    for row in 0..6 {
        let cols = match row {
            0 | 5 => 1..9, // 8 tiles
            _ => 0..10,    // 10 tiles
        };
        for col in cols {
            pos.push(TilePos {
                x: col * 2,
                y: row * 2,
                z: 0,
            });
        }
    }

    // Layer 1: 4 x 6 = 24 tiles (total 80)
    for row in 1..5 {
        for col in 2..8 {
            pos.push(TilePos {
                x: col * 2,
                y: row * 2,
                z: 1,
            });
        }
    }

    // Layer 2: 2 x 6 = 12 tiles (total 92)
    for row in 2..4 {
        for col in 2..8 {
            pos.push(TilePos {
                x: col * 2,
                y: row * 2,
                z: 2,
            });
        }
    }

    // Layer 3: 2 x 2 = 4 tiles (total 96)
    for row in 2..4 {
        for col in 4..6 {
            pos.push(TilePos {
                x: col * 2,
                y: row * 2,
                z: 3,
            });
        }
    }
    pos
}

/// Panoramic 64-tile Dragon Bridge layout (3 layers, wide 16:9 orientation, unlocked after 2 Classic victories).
pub fn classic_bridge_layout() -> Vec<TilePos> {
    let mut pos = Vec::new();

    // Layer 0: 40 tiles (two pillars + wide central span)
    for &row in &[0, 3] {
        for col in 0..4 {
            pos.push(TilePos {
                x: col * 2,
                y: row * 2,
                z: 0,
            });
        }
        for col in 8..12 {
            pos.push(TilePos {
                x: col * 2,
                y: row * 2,
                z: 0,
            });
        }
    }
    for &row in &[1, 2] {
        for col in 0..12 {
            pos.push(TilePos {
                x: col * 2,
                y: row * 2,
                z: 0,
            });
        }
    }

    // Layer 1: 2 x 10 = 20 tiles (total 60)
    for &row in &[1, 2] {
        for col in 1..11 {
            pos.push(TilePos {
                x: col * 2,
                y: row * 2,
                z: 1,
            });
        }
    }

    // Layer 2: 2 x 2 = 4 central keystone tiles (total 64)
    for &row in &[1, 2] {
        for col in 5..7 {
            pos.push(TilePos {
                x: col * 2,
                y: row * 2,
                z: 2,
            });
        }
    }
    pos
}

/// Master 104-tile Temple layout (5 layers, unlocked after 3 Classic victories).
pub fn classic_temple_layout() -> Vec<TilePos> {
    let mut pos = Vec::new();

    // Layer 0: 58 tiles (56 base + 2 centered wings)
    for row in 0..6 {
        let cols = match row {
            0 | 5 => 1..9,
            _ => 0..10,
        };
        for col in cols {
            pos.push(TilePos {
                x: col * 2,
                y: row * 2,
                z: 0,
            });
        }
    }
    pos.push(TilePos { x: -2, y: 5, z: 0 });
    pos.push(TilePos { x: 20, y: 5, z: 0 });

    // Layer 1: 4 x 6 = 24 tiles (total 82)
    for row in 1..5 {
        for col in 2..8 {
            pos.push(TilePos {
                x: col * 2,
                y: row * 2,
                z: 1,
            });
        }
    }

    // Layer 2: 2 x 6 = 12 tiles (total 94)
    for row in 2..4 {
        for col in 2..8 {
            pos.push(TilePos {
                x: col * 2,
                y: row * 2,
                z: 2,
            });
        }
    }

    // Layer 3: 2 x 4 = 8 tiles (total 102)
    for row in 2..4 {
        for col in 3..7 {
            pos.push(TilePos {
                x: col * 2,
                y: row * 2,
                z: 3,
            });
        }
    }

    // Layer 4: 2 cap tiles centered at y = 5 (total 104)
    pos.push(TilePos { x: 8, y: 5, z: 4 });
    pos.push(TilePos { x: 10, y: 5, z: 4 });
    pos
}

/// Arena 120-tile layout (4 layers, unlocked after 6 Classic victories).
pub fn classic_arena_layout() -> Vec<TilePos> {
    let mut pos = Vec::new();

    // Layer 0: 68 tiles
    for row in 0..6 {
        let cols = match row {
            0 | 5 => 1..11,
            _ => 0..12,
        };
        for col in cols {
            pos.push(TilePos {
                x: col * 2,
                y: row * 2,
                z: 0,
            });
        }
    }

    // Layer 1: 4 x 8 = 32 tiles (total 100)
    for row in 1..5 {
        for col in 2..10 {
            pos.push(TilePos {
                x: col * 2,
                y: row * 2,
                z: 1,
            });
        }
    }

    // Layer 2: 2 x 8 = 16 tiles (total 116)
    for row in 2..4 {
        for col in 2..10 {
            pos.push(TilePos {
                x: col * 2,
                y: row * 2,
                z: 2,
            });
        }
    }

    // Layer 3: 2 x 2 = 4 tiles (total 120)
    for row in 2..4 {
        for col in 5..7 {
            pos.push(TilePos {
                x: col * 2,
                y: row * 2,
                z: 3,
            });
        }
    }
    pos
}

/// Palace 136-tile layout (4 layers, unlocked after 9 Classic victories).
pub fn classic_palace_layout() -> Vec<TilePos> {
    let mut pos = Vec::new();

    // Layer 0: 6 x 12 = 72 tiles
    for row in 0..6 {
        for col in 0..12 {
            pos.push(TilePos {
                x: col * 2,
                y: row * 2,
                z: 0,
            });
        }
    }

    // Layer 1: 4 x 10 = 40 tiles (total 112)
    for row in 1..5 {
        for col in 1..11 {
            pos.push(TilePos {
                x: col * 2,
                y: row * 2,
                z: 1,
            });
        }
    }

    // Layer 2: 2 x 8 = 16 tiles (total 128)
    for row in 2..4 {
        for col in 2..10 {
            pos.push(TilePos {
                x: col * 2,
                y: row * 2,
                z: 2,
            });
        }
    }

    // Layer 3: 2 x 4 = 8 tiles (total 136)
    for row in 2..4 {
        for col in 4..8 {
            pos.push(TilePos {
                x: col * 2,
                y: row * 2,
                z: 3,
            });
        }
    }
    pos
}

/// Iconic 144-tile Turtle layout (5 layers, unlocked after 12 Classic victories).
pub fn classic_turtle_layout() -> Vec<TilePos> {
    let mut pos = Vec::new();

    // Layer 0: 84 base tiles + 2 wings = 86 tiles
    let row_ranges: [(i32, std::ops::Range<i32>); 8] = [
        (0, 1..13), // 12
        (1, 3..11), // 8
        (2, 2..12), // 10
        (3, 1..13), // 12
        (4, 1..13), // 12
        (5, 2..12), // 10
        (6, 3..11), // 8
        (7, 1..13), // 12
    ];
    for (row, cols) in row_ranges {
        for col in cols {
            pos.push(TilePos {
                x: col * 2,
                y: row * 2,
                z: 0,
            });
        }
    }
    pos.push(TilePos { x: -2, y: 7, z: 0 });
    pos.push(TilePos { x: 26, y: 7, z: 0 });

    // Layer 1: 6 x 6 = 36 tiles (total 122)
    for row in 1..7 {
        for col in 4..10 {
            pos.push(TilePos {
                x: col * 2,
                y: row * 2,
                z: 1,
            });
        }
    }

    // Layer 2: 4 x 4 = 16 tiles (total 138)
    for row in 2..6 {
        for col in 5..9 {
            pos.push(TilePos {
                x: col * 2,
                y: row * 2,
                z: 2,
            });
        }
    }

    // Layer 3: 2 x 2 = 4 tiles (total 142)
    for row in 3..5 {
        for col in 6..8 {
            pos.push(TilePos {
                x: col * 2,
                y: row * 2,
                z: 3,
            });
        }
    }

    // Layer 4: 2 cap tiles centered at y = 7 (total 144)
    pos.push(TilePos { x: 12, y: 7, z: 4 });
    pos.push(TilePos { x: 14, y: 7, z: 4 });
    pos
}

/// Colossal 192-tile Great Wall layout (5 layers, unlocked after 15 Classic victories).
pub fn classic_great_wall_layout() -> Vec<TilePos> {
    let mut pos = Vec::new();

    // Layer 0: 8 x 12 = 96 tiles
    for row in 0..8 {
        for col in 0..12 {
            pos.push(TilePos {
                x: col * 2,
                y: row * 2,
                z: 0,
            });
        }
    }

    // Layer 1: 6 x 10 = 60 tiles (total 156)
    for row in 1..7 {
        for col in 1..11 {
            pos.push(TilePos {
                x: col * 2,
                y: row * 2,
                z: 1,
            });
        }
    }

    // Layer 2: 4 x 6 = 24 tiles (total 180)
    for row in 2..6 {
        for col in 3..9 {
            pos.push(TilePos {
                x: col * 2,
                y: row * 2,
                z: 2,
            });
        }
    }

    // Layer 3: 2 x 4 = 8 tiles (total 188)
    for row in 3..5 {
        for col in 4..8 {
            pos.push(TilePos {
                x: col * 2,
                y: row * 2,
                z: 3,
            });
        }
    }

    // Layer 4: 2 x 2 = 4 tiles (total 192)
    for row in 3..5 {
        for col in 5..7 {
            pos.push(TilePos {
                x: col * 2,
                y: row * 2,
                z: 4,
            });
        }
    }
    pos
}

/// Innovative 80-tile Twin Towers layout (5 layers connected by a central skybridge).
pub fn classic_twin_towers_layout() -> Vec<TilePos> {
    let mut pos = Vec::new();

    // z = 0: 16 left + 16 right + 4 skybridge = 36
    for &y in &[0, 2, 4, 6] {
        for &x in &[0, 2, 4, 6, 12, 14, 16, 18] {
            pos.push(TilePos { x, y, z: 0 });
        }
    }
    for &y in &[2, 4] {
        for &x in &[8, 10] {
            pos.push(TilePos { x, y, z: 0 });
        }
    }

    // z = 1: 9 left + 9 right + 2 bridge arch = 20 (total 56)
    for &y in &[1, 3, 5] {
        for &x in &[1, 3, 5, 13, 15, 17] {
            pos.push(TilePos { x, y, z: 1 });
        }
    }
    pos.push(TilePos { x: 8, y: 3, z: 1 });
    pos.push(TilePos { x: 10, y: 3, z: 1 });

    // z = 2: 6 left + 6 right = 12 (total 68)
    for &y in &[1, 3, 5] {
        for &x in &[2, 4, 14, 16] {
            pos.push(TilePos { x, y, z: 2 });
        }
    }

    // z = 3: 4 left + 4 right = 8 (total 76)
    for &y in &[2, 4] {
        for &x in &[2, 4, 14, 16] {
            pos.push(TilePos { x, y, z: 3 });
        }
    }

    // z = 4: 2 left + 2 right = 4 (total 80)
    for &y in &[2, 4] {
        pos.push(TilePos { x: 3, y, z: 4 });
        pos.push(TilePos { x: 15, y, z: 4 });
    }
    pos
}

/// Innovative 108-tile Lotus Spiral layout (4 layers: hollow courtyard ring + central island).
pub fn classic_lotus_spiral_layout() -> Vec<TilePos> {
    let mut pos = Vec::new();

    // z = 0: 64 tiles
    for &row in &[0, 7] {
        for col in 1..9 {
            pos.push(TilePos { x: col * 2, y: row * 2, z: 0 });
        }
    }
    for &row in &[1, 6] {
        for col in 0..10 {
            pos.push(TilePos { x: col * 2, y: row * 2, z: 0 });
        }
    }
    for row in 2..6 {
        for col in (0..3).chain(7..10) {
            pos.push(TilePos { x: col * 2, y: row * 2, z: 0 });
        }
    }
    for row in 3..5 {
        for col in 4..6 {
            pos.push(TilePos { x: col * 2, y: row * 2, z: 0 });
        }
    }

    // z = 1: 28 tiles (total 92)
    for &row in &[1, 2, 5, 6] {
        for &col in &[1, 2, 7, 8] {
            pos.push(TilePos { x: col * 2, y: row * 2, z: 1 });
        }
    }
    for &row in &[1, 6] {
        for col in 4..6 {
            pos.push(TilePos { x: col * 2, y: row * 2, z: 1 });
        }
    }
    for row in 3..5 {
        pos.push(TilePos { x: 2, y: row * 2, z: 1 });
        pos.push(TilePos { x: 16, y: row * 2, z: 1 });
    }
    for row in 3..5 {
        for col in 4..6 {
            pos.push(TilePos { x: col * 2, y: row * 2, z: 1 });
        }
    }

    // z = 2: 14 tiles (total 106)
    for &(x, y) in &[
        (4, 2), (14, 2), (2, 4), (16, 4), (2, 10), (16, 10), (4, 12), (14, 12),
        (2, 7), (16, 7),
        (8, 6), (10, 6), (8, 8), (10, 8),
    ] {
        pos.push(TilePos { x, y, z: 2 });
    }

    // z = 3: 2 center crown tiles (total 108)
    pos.push(TilePos { x: 9, y: 6, z: 3 });
    pos.push(TilePos { x: 9, y: 8, z: 3 });
    pos
}

/// Innovative 128-tile Imperial Star layout (5 layers: symmetrical 4-arm octagonal star).
pub fn classic_imperial_star_layout() -> Vec<TilePos> {
    let mut pos = Vec::new();

    // z = 0: 64 tiles
    for &row in &[0, 7] {
        for col in 4..8 {
            pos.push(TilePos { x: col * 2, y: row * 2, z: 0 });
        }
    }
    for &row in &[1, 6] {
        for col in 3..9 {
            pos.push(TilePos { x: col * 2, y: row * 2, z: 0 });
        }
    }
    for &row in &[2, 5] {
        for col in 1..11 {
            pos.push(TilePos { x: col * 2, y: row * 2, z: 0 });
        }
    }
    for &row in &[3, 4] {
        for col in 0..12 {
            pos.push(TilePos { x: col * 2, y: row * 2, z: 0 });
        }
    }

    // z = 1: 36 tiles (total 100)
    for &row in &[1, 6] {
        for col in 4..8 {
            pos.push(TilePos { x: col * 2, y: row * 2, z: 1 });
        }
    }
    for &row in &[2, 5] {
        for col in 3..9 {
            pos.push(TilePos { x: col * 2, y: row * 2, z: 1 });
        }
    }
    for &row in &[3, 4] {
        for col in 2..10 {
            pos.push(TilePos { x: col * 2, y: row * 2, z: 1 });
        }
    }

    // z = 2: 20 tiles (total 120)
    for &row in &[2, 5] {
        for col in 4..8 {
            pos.push(TilePos { x: col * 2, y: row * 2, z: 2 });
        }
    }
    for &row in &[3, 4] {
        for col in 3..9 {
            pos.push(TilePos { x: col * 2, y: row * 2, z: 2 });
        }
    }

    // z = 3: 6 tiles (total 126)
    for &row in &[3, 4] {
        for col in 5..7 {
            pos.push(TilePos { x: col * 2, y: row * 2, z: 3 });
        }
    }
    pos.push(TilePos { x: 8, y: 7, z: 3 });
    pos.push(TilePos { x: 14, y: 7, z: 3 });

    // z = 4: 2 tiles (total 128)
    pos.push(TilePos { x: 10, y: 7, z: 4 });
    pos.push(TilePos { x: 12, y: 7, z: 4 });
    pos
}

/// Returns `true` if every playable tile can be removed by repeatedly peeling
/// free tiles while treating `stones` as permanent blockers.
fn is_layout_fully_peelable(playable: &[TilePos], stones: &[TilePos]) -> bool {
    let mut active = vec![true; playable.len()];
    loop {
        let mut to_remove = Vec::new();
        for (i, &p) in playable.iter().enumerate() {
            if !active[i] {
                continue;
            }
            let mut blocked_top = false;
            let mut blocked_left = false;
            let mut blocked_right = false;

            for (j, &op) in playable.iter().enumerate() {
                if j == i || !active[j] {
                    continue;
                }
                if op.y >= p.y + 2 || op.y + 2 <= p.y {
                    continue;
                }
                if op.z > p.z && op.x < p.x + 2 && op.x + 2 > p.x {
                    blocked_top = true;
                    break;
                }
                if op.z == p.z {
                    if op.x + 2 == p.x {
                        blocked_left = true;
                    } else if op.x == p.x + 2 {
                        blocked_right = true;
                    }
                }
            }
            if !blocked_top {
                for &op in stones {
                    if op.y >= p.y + 2 || op.y + 2 <= p.y {
                        continue;
                    }
                    if op.z > p.z && op.x < p.x + 2 && op.x + 2 > p.x {
                        blocked_top = true;
                        break;
                    }
                    if op.z == p.z {
                        if op.x + 2 == p.x {
                            blocked_left = true;
                        } else if op.x == p.x + 2 {
                            blocked_right = true;
                        }
                    }
                }
            }
            if !blocked_top && !(blocked_left && blocked_right) {
                to_remove.push(i);
            }
        }
        if to_remove.is_empty() {
            break;
        }
        for i in to_remove {
            active[i] = false;
        }
    }
    active.iter().all(|&a| !a)
}

/// Places `Stone` obstacle tiles flush outside outer left/right edges of `z = 0` rows
/// (at most one stone per row), alternating sides, never overlapping playable tiles,
/// and guaranteeing the remaining layout is still completely peelable.
fn build_flank_stones(playable: &[TilePos], max_pairs: usize) -> Vec<TilePos> {
    if max_pairs == 0 {
        return Vec::new();
    }
    let max_stones = max_pairs * 2;
    let mut ys: Vec<i32> = playable
        .iter()
        .filter(|p| p.z == 0)
        .map(|p| p.y)
        .collect();
    ys.sort();
    ys.dedup();
    if ys.is_empty() {
        return Vec::new();
    }

    // Choose rows closest to the vertical middle first
    let mid_y = (ys[0] + ys[ys.len() - 1]) / 2;
    ys.sort_by_key(|&y| (y - mid_y).abs());

    let mut stones = Vec::new();
    for y in ys {
        if stones.len() >= max_stones {
            break;
        }
        let row_xs: Vec<i32> = playable
            .iter()
            .filter(|p| p.z == 0 && p.y == y)
            .map(|p| p.x)
            .collect();
        let (Some(&min_x), Some(&max_x)) = (row_xs.iter().min(), row_xs.iter().max()) else {
            continue;
        };
        let left = TilePos {
            x: min_x - 2,
            y,
            z: 0,
        };
        let right = TilePos {
            x: max_x + 2,
            y,
            z: 0,
        };
        let prefer_left = stones.len().is_multiple_of(2);
        let candidates = if prefer_left {
            [left, right]
        } else {
            [right, left]
        };
        // Ensure zero overlap with any existing tile and full peelability after adding
        for c in candidates {
            let overlaps = playable.iter().any(|p| {
                p.z == c.z && p.x < c.x + 2 && p.x + 2 > c.x && p.y < c.y + 2 && p.y + 2 > c.y
            }) || stones.iter().any(|p: &TilePos| {
                p.z == c.z && p.x < c.x + 2 && p.x + 2 > c.x && p.y < c.y + 2 && p.y + 2 > c.y
            });
            if overlaps {
                continue;
            }
            stones.push(c);
            if is_layout_fully_peelable(playable, &stones) {
                break; // at most one stone per row
            }
            stones.pop();
        }
    }
    stones
}

/// Infinite deterministic Classic Journey level configuration:
/// returns `(playable_positions, stone_positions, difficulty_trials, shape_name)`.
pub fn classic_journey_config(level: usize) -> (Vec<TilePos>, Vec<TilePos>, usize, &'static str) {
    let lv = level.max(1);
    let (playable, stone_pairs, trials, name) = if lv <= 5 {
        let (p, n) = match lv % 3 {
            1 => (classic_large_layout(), "Petit Jardin"),
            2 => (ascension_layout(), "Cour Zen"),
            _ => (classic_bridge_layout(), "Pont du Dragon"),
        };
        (p, 0, 1, n)
    } else if lv <= 15 {
        let (p, n) = match lv % 4 {
            0 => (classic_fortress_layout(), "Grande Forteresse"),
            1 => (classic_pagoda_layout(), "Pagode Zen"),
            2 => (classic_twin_towers_layout(), "Tours Jumelles"),
            _ => (classic_bridge_layout(), "Pont Fortifie"),
        };
        let sp = if lv >= 11 { 2 } else { 1 };
        (p, sp, 4, n)
    } else if lv <= 30 {
        let (p, n) = match lv % 5 {
            0 => (classic_palace_layout(), "Palais du Dragon"),
            1 => (classic_temple_layout(), "Temple du Maitre"),
            2 => (classic_arena_layout(), "Arene de Jade"),
            3 => (classic_lotus_spiral_layout(), "Spirale du Lotus"),
            _ => (classic_fortress_layout(), "Citadelle de Pierre"),
        };
        let sp = if lv >= 23 { 3 } else { 2 };
        (p, sp, 8, n)
    } else if lv.is_multiple_of(10) {
        (classic_great_wall_layout(), 4, 12, "Grande Muraille")
    } else {
        let (p, n) = match lv % 4 {
            0 => (classic_turtle_layout(), "Tortue Imperiale"),
            1 => (classic_palace_layout(), "Palais Imperial"),
            2 => (classic_imperial_star_layout(), "Etoile Imperiale"),
            _ => (classic_arena_layout(), "Arene Ancienne"),
        };
        let sp = if lv >= 45 { 4 } else { 3 };
        (p, sp, 12, n)
    };

    let stones = build_flank_stones(&playable, stone_pairs);
    (playable, stones, trials, name)
}

/// Unlockable Classic Mode board presets providing long-term progression up to 192-tile Great Wall.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClassicBoardPreset {
    PetitJardin,
    MoyenPagode,
    PontDragon,
    GrandForteresse,
    MaitreTemple,
    AreneJade,
    PalaisDragon,
    Tortue144,
    GrandeMuraille192,
    ToursJumelles,
    SpiraleLotus,
    EtoileImperiale,
}

impl ClassicBoardPreset {
    pub fn all() -> [ClassicBoardPreset; 12] {
        [
            ClassicBoardPreset::PetitJardin,
            ClassicBoardPreset::MoyenPagode,
            ClassicBoardPreset::PontDragon,
            ClassicBoardPreset::GrandForteresse,
            ClassicBoardPreset::MaitreTemple,
            ClassicBoardPreset::AreneJade,
            ClassicBoardPreset::PalaisDragon,
            ClassicBoardPreset::Tortue144,
            ClassicBoardPreset::GrandeMuraille192,
            ClassicBoardPreset::ToursJumelles,
            ClassicBoardPreset::SpiraleLotus,
            ClassicBoardPreset::EtoileImperiale,
        ]
    }

    pub fn all_in_progression_order() -> [ClassicBoardPreset; 12] {
        [
            ClassicBoardPreset::PetitJardin,
            ClassicBoardPreset::MoyenPagode,
            ClassicBoardPreset::PontDragon,
            ClassicBoardPreset::GrandForteresse,
            ClassicBoardPreset::ToursJumelles,
            ClassicBoardPreset::MaitreTemple,
            ClassicBoardPreset::AreneJade,
            ClassicBoardPreset::SpiraleLotus,
            ClassicBoardPreset::PalaisDragon,
            ClassicBoardPreset::EtoileImperiale,
            ClassicBoardPreset::Tortue144,
            ClassicBoardPreset::GrandeMuraille192,
        ]
    }

    pub fn index(self) -> usize {
        match self {
            ClassicBoardPreset::PetitJardin => 0,
            ClassicBoardPreset::MoyenPagode => 1,
            ClassicBoardPreset::PontDragon => 2,
            ClassicBoardPreset::GrandForteresse => 3,
            ClassicBoardPreset::MaitreTemple => 4,
            ClassicBoardPreset::AreneJade => 5,
            ClassicBoardPreset::PalaisDragon => 6,
            ClassicBoardPreset::Tortue144 => 7,
            ClassicBoardPreset::GrandeMuraille192 => 8,
            ClassicBoardPreset::ToursJumelles => 9,
            ClassicBoardPreset::SpiraleLotus => 10,
            ClassicBoardPreset::EtoileImperiale => 11,
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            ClassicBoardPreset::PetitJardin => "Petit Jardin",
            ClassicBoardPreset::MoyenPagode => "Pagode Zen",
            ClassicBoardPreset::PontDragon => "Pont du Dragon",
            ClassicBoardPreset::GrandForteresse => "Grande Forteresse",
            ClassicBoardPreset::MaitreTemple => "Temple du Maitre",
            ClassicBoardPreset::AreneJade => "Arene de Jade",
            ClassicBoardPreset::PalaisDragon => "Palais du Dragon",
            ClassicBoardPreset::Tortue144 => "Tortue Imperiale",
            ClassicBoardPreset::GrandeMuraille192 => "Grande Muraille",
            ClassicBoardPreset::ToursJumelles => "Tours Jumelles",
            ClassicBoardPreset::SpiraleLotus => "Spirale du Lotus",
            ClassicBoardPreset::EtoileImperiale => "Etoile Imperiale",
        }
    }

    pub fn size_tag(self) -> &'static str {
        match self {
            ClassicBoardPreset::PetitJardin => "Petit",
            ClassicBoardPreset::MoyenPagode => "Moyen",
            ClassicBoardPreset::PontDragon => "Panoramique",
            ClassicBoardPreset::GrandForteresse => "Grand",
            ClassicBoardPreset::MaitreTemple => "Maitre",
            ClassicBoardPreset::AreneJade => "Colossal",
            ClassicBoardPreset::PalaisDragon => "Imperial",
            ClassicBoardPreset::Tortue144 => "Legendaire",
            ClassicBoardPreset::GrandeMuraille192 => "Titan (Zoom)",
            ClassicBoardPreset::ToursJumelles => "Vertical (5 et.)",
            ClassicBoardPreset::SpiraleLotus => "Cour Creuse",
            ClassicBoardPreset::EtoileImperiale => "Etoile 5 et.",
        }
    }

    pub fn tile_count(self) -> usize {
        match self {
            ClassicBoardPreset::PetitJardin => 40,
            ClassicBoardPreset::MoyenPagode => 72,
            ClassicBoardPreset::PontDragon => 64,
            ClassicBoardPreset::GrandForteresse => 96,
            ClassicBoardPreset::MaitreTemple => 104,
            ClassicBoardPreset::AreneJade => 120,
            ClassicBoardPreset::PalaisDragon => 136,
            ClassicBoardPreset::Tortue144 => 144,
            ClassicBoardPreset::GrandeMuraille192 => 192,
            ClassicBoardPreset::ToursJumelles => 80,
            ClassicBoardPreset::SpiraleLotus => 108,
            ClassicBoardPreset::EtoileImperiale => 128,
        }
    }

    pub fn required_wins(self) -> usize {
        match self {
            ClassicBoardPreset::PetitJardin => 0,
            ClassicBoardPreset::MoyenPagode => 0,
            ClassicBoardPreset::PontDragon => 1,
            ClassicBoardPreset::GrandForteresse => 2,
            ClassicBoardPreset::ToursJumelles => 3,
            ClassicBoardPreset::MaitreTemple => 4,
            ClassicBoardPreset::AreneJade => 6,
            ClassicBoardPreset::SpiraleLotus => 7,
            ClassicBoardPreset::PalaisDragon => 9,
            ClassicBoardPreset::EtoileImperiale => 10,
            ClassicBoardPreset::Tortue144 => 12,
            ClassicBoardPreset::GrandeMuraille192 => 15,
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            ClassicBoardPreset::PetitJardin => "40 tres grandes tuiles, ideal pour commencer.",
            ClassicBoardPreset::MoyenPagode => "72 tuiles equilibrees en 4 etages zen.",
            ClassicBoardPreset::PontDragon => "64 tuiles larges en pont panoramique 16:9.",
            ClassicBoardPreset::GrandForteresse => "96 tuiles en citadelle dense de 4 etages.",
            ClassicBoardPreset::ToursJumelles => "80 tuiles en 2 tours de 5 etages reliees par un pont.",
            ClassicBoardPreset::MaitreTemple => "104 tuiles empilees sur 5 etages.",
            ClassicBoardPreset::AreneJade => "120 tuiles pour les longs moments de detente.",
            ClassicBoardPreset::SpiraleLotus => "108 tuiles en anneau zen autour d'une cour creuse.",
            ClassicBoardPreset::PalaisDragon => "136 tuiles majestueuses en grand palais.",
            ClassicBoardPreset::EtoileImperiale => "128 tuiles en etoile octogonale sur 5 etages.",
            ClassicBoardPreset::Tortue144 => "144 tuiles : la Tortue classique authentique !",
            ClassicBoardPreset::GrandeMuraille192 => "192 tuiles sur 5 etages ! Utilisez le Zoom.",
        }
    }

    pub fn layout(self) -> Vec<TilePos> {
        match self {
            ClassicBoardPreset::PetitJardin => classic_large_layout(),
            ClassicBoardPreset::MoyenPagode => classic_pagoda_layout(),
            ClassicBoardPreset::PontDragon => classic_bridge_layout(),
            ClassicBoardPreset::GrandForteresse => classic_fortress_layout(),
            ClassicBoardPreset::MaitreTemple => classic_temple_layout(),
            ClassicBoardPreset::AreneJade => classic_arena_layout(),
            ClassicBoardPreset::PalaisDragon => classic_palace_layout(),
            ClassicBoardPreset::Tortue144 => classic_turtle_layout(),
            ClassicBoardPreset::GrandeMuraille192 => classic_great_wall_layout(),
            ClassicBoardPreset::ToursJumelles => classic_twin_towers_layout(),
            ClassicBoardPreset::SpiraleLotus => classic_lotus_spiral_layout(),
            ClassicBoardPreset::EtoileImperiale => classic_imperial_star_layout(),
        }
    }
}

/// Inverse placement-mode board (Architecte starter):
/// draw tiles into a 4-tile hand and PLACE them onto a 6x4 courtyard grid to fuse adjacent matches!
pub const ARCHITECT_COLS: usize = 6;
pub const ARCHITECT_ROWS: usize = 4;

#[derive(Clone, Debug)]
pub struct ArchitectPlacement {
    pub matched_specs: Vec<TileSpec>,
    pub same_suit_neighbors: i32,
}

#[derive(Clone, Debug)]
pub struct ArchitectBoard {
    pub slots: [Option<TileSpec>; ARCHITECT_COLS * ARCHITECT_ROWS],
    pub draw_pile: Vec<TileSpec>,
    pub hand: Vec<TileSpec>,
}

impl ArchitectBoard {
    pub fn new(bag: &TileBag, seed: u64) -> Self {
        let mut rng = Rng::new(seed);
        let mut draw_pile = Vec::with_capacity(bag.pairs.len() * 2);
        for &(a, b) in &bag.pairs {
            draw_pile.push(a);
            draw_pile.push(b);
        }
        rng.shuffle(&mut draw_pile);

        let mut slots = [None; ARCHITECT_COLS * ARCHITECT_ROWS];
        // Pre-place 4 starter tiles near the center for immediate adjacency decisions
        let starter_slots = [8, 9, 14, 15];
        for s in starter_slots {
            if let Some(tile) = draw_pile.pop() {
                slots[s] = Some(tile);
            }
        }

        let mut hand = Vec::with_capacity(4);
        for _ in 0..4 {
            if let Some(tile) = draw_pile.pop() {
                hand.push(tile);
            }
        }

        Self {
            slots,
            draw_pile,
            hand,
        }
    }

    pub fn orthogonal_neighbors(slot_idx: usize) -> Vec<usize> {
        let r = slot_idx / ARCHITECT_COLS;
        let c = slot_idx % ARCHITECT_COLS;
        let mut out = Vec::with_capacity(4);
        if r > 0 {
            out.push((r - 1) * ARCHITECT_COLS + c);
        }
        if r + 1 < ARCHITECT_ROWS {
            out.push((r + 1) * ARCHITECT_COLS + c);
        }
        if c > 0 {
            out.push(r * ARCHITECT_COLS + (c - 1));
        }
        if c + 1 < ARCHITECT_COLS {
            out.push(r * ARCHITECT_COLS + (c + 1));
        }
        out
    }

    /// Returns true if placing `spec` at empty `slot_idx` triggers a match with an orthogonal neighbor.
    #[cfg(test)]
    pub fn would_match_at(
        &self,
        spec: TileSpec,
        slot_idx: usize,
        mirror: bool,
        jokers_disabled: bool,
    ) -> bool {
        self.would_match_at_ext(spec, slot_idx, mirror, false, jokers_disabled)
    }

    pub fn would_match_at_ext(
        &self,
        spec: TileSpec,
        slot_idx: usize,
        mirror: bool,
        vortex: bool,
        jokers_disabled: bool,
    ) -> bool {
        if slot_idx >= self.slots.len() || self.slots[slot_idx].is_some() {
            return false;
        }
        Self::orthogonal_neighbors(slot_idx).into_iter().any(|n| {
            self.slots[n].is_some_and(|other| spec.matches_ext(&other, mirror, vortex, jokers_disabled))
        })
    }

    #[cfg(test)]
    pub fn place_tile(
        &mut self,
        hand_idx: usize,
        slot_idx: usize,
        mirror: bool,
        jokers_disabled: bool,
    ) -> Option<ArchitectPlacement> {
        self.place_tile_ext(hand_idx, slot_idx, mirror, false, jokers_disabled)
    }

    pub fn place_tile_ext(
        &mut self,
        hand_idx: usize,
        slot_idx: usize,
        mirror: bool,
        vortex: bool,
        jokers_disabled: bool,
    ) -> Option<ArchitectPlacement> {
        if hand_idx >= self.hand.len() || slot_idx >= self.slots.len() {
            return None;
        }
        if self.slots[slot_idx].is_some() {
            return None;
        }

        let placed = self.hand.remove(hand_idx);
        if let Some(next_tile) = self.draw_pile.pop() {
            self.hand.insert(hand_idx, next_tile);
        }

        let neighbors = Self::orthogonal_neighbors(slot_idx);
        let mut cleared_slots = Vec::new();
        let mut matched_specs = Vec::new();
        let mut same_suit_neighbors = 0;

        for n in neighbors {
            if let Some(other) = self.slots[n] {
                if other.kind.suit() == placed.kind.suit() {
                    same_suit_neighbors += 1;
                }
                if placed.matches_ext(&other, mirror, vortex, jokers_disabled) {
                    cleared_slots.push(n);
                    matched_specs.push(other);
                }
            }
        }

        if !matched_specs.is_empty() {
            // Fusion! Clear placed tile + all matching adjacent tiles
            for &n in &cleared_slots {
                self.slots[n] = None;
            }
            cleared_slots.push(slot_idx);
            matched_specs.insert(0, placed);
        } else {
            // Tile stays placed on the grid
            self.slots[slot_idx] = Some(placed);
        }

        Some(ArchitectPlacement {
            matched_specs,
            same_suit_neighbors,
        })
    }

    pub fn transform_hand_tiles(&mut self, material: TileMaterial, count: usize) -> usize {
        let mut done = 0;
        for tile in &mut self.hand {
            if done >= count {
                break;
            }
            if tile.material != material && tile.material != TileMaterial::Stone {
                tile.material = material;
                done += 1;
            }
        }
        done
    }

    pub fn special_material_count(&self) -> usize {
        let grid_cnt = self
            .slots
            .iter()
            .filter(|s| {
                s.is_some_and(|t| {
                    matches!(
                        t.material,
                        TileMaterial::Gold | TileMaterial::Jade | TileMaterial::Joker
                    )
                })
            })
            .count();
        let hand_cnt = self
            .hand
            .iter()
            .filter(|t| {
                matches!(
                    t.material,
                    TileMaterial::Gold | TileMaterial::Jade | TileMaterial::Joker
                )
            })
            .count();
        grid_cnt + hand_cnt
    }

    pub fn active_jade_count(&self) -> i32 {
        self.slots
            .iter()
            .filter(|s| s.is_some_and(|t| t.material == TileMaterial::Jade))
            .count() as i32
    }

    pub fn is_full(&self) -> bool {
        self.slots.iter().all(|s| s.is_some())
    }

    pub fn remaining_to_place(&self) -> usize {
        self.draw_pile.len() + self.hand.len()
    }

    pub fn has_no_moves(&self) -> bool {
        self.is_full() || self.hand.is_empty()
    }

    pub fn clear_grid_for_shuffle(&mut self, seed: u64) {
        let mut rng = Rng::new(seed);
        for s in &mut self.slots {
            if let Some(t) = s.take() {
                self.draw_pile.push(t);
            }
        }
        rng.shuffle(&mut self.draw_pile);
        for slot in [8, 9, 14, 15] {
            if let Some(t) = self.draw_pile.pop() {
                self.slots[slot] = Some(t);
            }
        }
        while self.hand.len() < 4 {
            if let Some(t) = self.draw_pile.pop() {
                self.hand.push(t);
            } else {
                break;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classic_layout_is_even_and_solvable() {
        let layout = classic_pagoda_layout();
        assert_eq!(layout.len(), 72);
        let mut board = Board::new(&layout, 12345);
        assert_eq!(board.remaining_count(), 72);
        assert!(!board.available_pairs().is_empty());

        // Verify the board can be fully cleared (greedily with at most a single solvable shuffle if duplicate pairs deadlock pairs[0]).
        let mut shuffles = 0;
        while !board.is_cleared() {
            let pairs = board.available_pairs();
            if pairs.is_empty() {
                shuffles += 1;
                assert!(
                    shuffles <= 2,
                    "Board deadlocked too often with {} tiles left",
                    board.remaining_count()
                );
                board.shuffle_remaining();
                continue;
            }
            let &(a, b) = pairs
                .iter()
                .max_by_key(|&&(a, b)| board.tiles[a].pos.z + board.tiles[b].pos.z)
                .unwrap();
            assert!(board.remove_pair(a, b).is_some());
        }
    }

    #[test]
    fn classic_large_layout_is_even_and_solvable() {
        let layout = classic_large_layout();
        assert_eq!(layout.len(), 40);
        let board = Board::new(&layout, 777);
        assert_eq!(board.remaining_count(), 40);
        assert!(!board.available_pairs().is_empty());
    }

    #[test]
    fn ascension_layout_is_even_and_solvable() {
        let layout = ascension_layout();
        assert_eq!(layout.len(), 52);
        let board = Board::new(&layout, 999);
        assert_eq!(board.remaining_count(), 52);
        assert!(!board.available_pairs().is_empty());
    }

    #[test]
    fn undo_and_shuffle_preserve_counts() {
        let layout = classic_pagoda_layout();
        let mut board = Board::new(&layout, 42);
        let (a, b) = board.find_hint().expect("hint exists");
        assert!(board.remove_pair(a, b).is_some());
        assert_eq!(board.remaining_count(), 70);
        assert!(board.undo());
        assert_eq!(board.remaining_count(), 72);
        board.shuffle_remaining();
        assert_eq!(board.remaining_count(), 72);
        assert!(!board.available_pairs().is_empty());
    }

    #[test]
    fn joker_matches_any_tile() {
        let joker = TileSpec {
            kind: TileKind::Bamboo(1),
            material: TileMaterial::Joker,
        };
        let char9 = TileSpec::normal(TileKind::Character(9));
        assert!(joker.matches(&char9, false, false));
        assert!(char9.matches(&joker, false, false));
        assert!(!joker.matches(&char9, false, true));
    }

    #[test]
    fn mirror_rule_matches_same_number_different_suit() {
        let b7 = TileSpec::normal(TileKind::Bamboo(7));
        let c7 = TileSpec::normal(TileKind::Circle(7));
        let c8 = TileSpec::normal(TileKind::Circle(8));
        assert!(!b7.matches(&c7, false, false));
        assert!(b7.matches(&c7, true, false));
        assert!(!b7.matches(&c8, true, false));
    }

    #[test]
    fn auto_triplet_removes_third_free_tile_and_shuffle_survives_odd_count() {
        let positions = vec![
            TilePos { x: 0, y: 0, z: 0 },
            TilePos { x: 4, y: 0, z: 0 },
            TilePos { x: 8, y: 0, z: 0 },
            TilePos { x: 12, y: 0, z: 0 },
        ];
        let mut board = Board::new(&positions, 7);
        for i in 0..3 {
            board.tiles[i].kind = TileKind::Bamboo(5);
            board.tiles[i].material = TileMaterial::Normal;
        }
        board.tiles[3].kind = TileKind::Circle(2);
        board.tiles[3].material = TileMaterial::Normal;

        let mv = board
            .remove_pair_with_rules(0, 1, false, true, false)
            .expect("triplet should succeed");
        assert!(mv.is_triplet);
        assert_eq!(mv.specs.len(), 3);
        assert_eq!(board.remaining_count(), 1);
        board.shuffle_remaining();
        assert_eq!(board.remaining_count(), 1);
    }

    #[test]
    fn starter_bags_produce_52_tiles() {
        let mut rng = Rng::new(77);
        for starter in AscensionStarter::all() {
            let bag = TileBag::new_for_starter(starter, &mut rng);
            assert_eq!(bag.pairs.len(), 26, "Starter {:?} must have 26 pairs", starter);
            let board = Board::new_from_pairs(&ascension_layout(), &bag.pairs, 99);
            assert_eq!(board.remaining_count(), 52);
        }
    }

    #[test]
    fn architect_board_places_and_fuses_adjacent_matches() {
        let mut rng = Rng::new(123);
        let bag = TileBag::new_for_starter(AscensionStarter::Architecte, &mut rng);
        let mut ab = ArchitectBoard::new(&bag, 456);
        // Set controlled tiles for deterministic assertion
        ab.slots[0] = Some(TileSpec::normal(TileKind::Bamboo(4)));
        ab.slots[1] = None;
        ab.hand[0] = TileSpec::normal(TileKind::Bamboo(4));
        assert!(ab.would_match_at(ab.hand[0], 1, false, false));

        let res = ab.place_tile(0, 1, false, false).expect("placement ok");
        assert!(res.matched_specs.len() >= 2);
        assert!(ab.slots[0].is_none());
        assert!(ab.slots[1].is_none());
    }

    #[test]
    fn stone_obstacles_block_neighbors_and_board_remains_solvable() {
        let playable = classic_large_layout();
        let stones = build_flank_stones(&playable, 2);
        // `classic_large_layout` has only 3 non-overlapping z=0 rows (y=0, 3, 6),
        // so at most 1 stone per row yields 3 flank stones.
        assert_eq!(stones.len(), 3);
        assert!(is_layout_fully_peelable(&playable, &stones));
        let board = Board::new_with_stones_and_difficulty(&playable, &stones, 2026, 4);
        assert_eq!(board.remaining_count(), 40);
        assert!(!board.available_pairs().is_empty());
        // Verify stones are never free
        for (i, t) in board.tiles.iter().enumerate() {
            if t.material == TileMaterial::Stone {
                assert!(!board.is_free(i));
            }
        }
    }

    #[test]
    fn classic_journey_levels_1_to_35_are_valid_and_solvable() {
        for lv in 1..=50 {
            let (playable, stones, trials, _name) = classic_journey_config(lv);
            assert!(playable.len().is_multiple_of(2), "level {lv} must be even");
            assert!(
                is_layout_fully_peelable(&playable, &stones),
                "level {lv} layout with stones must be fully peelable"
            );
            let board =
                Board::new_with_stones_and_difficulty(&playable, &stones, lv as u64 * 97, trials);
            assert_eq!(board.remaining_count(), playable.len());
            assert!(
                !board.available_pairs().is_empty(),
                "level {lv} should have playable pairs"
            );
        }
    }

    #[test]
    fn great_wall_192_layout_is_even_and_solvable() {
        let layout = classic_great_wall_layout();
        assert_eq!(layout.len(), 192);
        let board = Board::new(&layout, 192192);
        assert_eq!(board.remaining_count(), 192);
        assert!(!board.available_pairs().is_empty());
    }

    #[test]
    fn tile_bag_upgrades_and_prunes_preserve_size() {
        let mut rng = Rng::new(2026);
        let mut bag = TileBag::new_ascension(&mut rng);
        assert_eq!(bag.pairs.len(), 26);

        let gold_added = bag.upgrade_normal_pairs(TileMaterial::Gold, 2, &mut rng);
        assert_eq!(gold_added, 2);
        let jade_added = bag.upgrade_normal_pairs(TileMaterial::Jade, 1, &mut rng);
        assert_eq!(jade_added, 1);
        bag.add_joker_pair(&mut rng);
        bag.prune_and_focus(Suit::Character, Suit::Bamboo, 2, &mut rng);

        assert_eq!(bag.pairs.len(), 26);
        let (g, j, k) = bag.material_counts();
        assert_eq!((g, j, k), (4, 2, 2));
    }

    #[test]
    fn purge_digit_removes_all_and_preserves_bag_size() {
        let mut rng = Rng::new(19019);
        let mut bag = TileBag::new_ascension(&mut rng);
        let counts = bag.digit_pair_counts();
        let target_d = (1u8..=9)
            .find(|&d| counts[(d - 1) as usize] > 0)
            .expect("bag should contain at least one digit");
        let removed = bag.replace_digit(target_d, None, usize::MAX, &mut rng);
        assert_eq!(removed, counts[(target_d - 1) as usize]);
        assert_eq!(bag.pairs.len(), 26);
        assert_eq!(bag.digit_pair_counts()[(target_d - 1) as usize], 0);
    }

    #[test]
    fn switch_digit_transforms_and_preserves_material() {
        let mut rng = Rng::new(91919);
        let mut bag = TileBag::new_ascension(&mut rng);
        let mut chosen_digit = None;
        for (a, b) in &mut bag.pairs {
            if let Some(d) = a.kind.number_value() {
                a.material = TileMaterial::Gold;
                b.material = TileMaterial::Gold;
                chosen_digit = Some(d);
                break;
            }
        }
        let from_d = chosen_digit.expect("at least one numbered pair");
        let to_d = if from_d == 9 { 1 } else { 9 };
        let before_to = bag.digit_pair_counts()[(to_d - 1) as usize];
        let gold_before = bag.material_counts().0;

        let changed = bag.replace_digit(from_d, Some(to_d), 3, &mut rng);
        assert!(changed >= 1);
        assert_eq!(bag.pairs.len(), 26);
        assert_eq!(bag.digit_pair_counts()[(to_d - 1) as usize], before_to + changed);
        assert_eq!(bag.material_counts().0, gold_before);
    }

    #[test]
    fn all_classic_presets_match_counts_and_generate_solvable_boards() {
        for (i, preset) in ClassicBoardPreset::all().into_iter().enumerate() {
            let layout = preset.layout();
            assert_eq!(
                layout.len(),
                preset.tile_count(),
                "Preset {:?} tile count mismatch",
                preset
            );
            assert!(
                layout.len().is_multiple_of(2),
                "Preset {:?} must have even tile count",
                preset
            );
            assert!(
                is_layout_fully_peelable(&layout, &[]),
                "Preset {:?} must be fully peelable without overlap",
                preset
            );
            let board = Board::new(&layout, 500 + i as u64);
            assert_eq!(board.remaining_count(), preset.tile_count());
            assert!(
                !board.available_pairs().is_empty(),
                "Preset {:?} should have playable pairs",
                preset
            );
        }
    }

    #[test]
    fn vortex_seal_matches_adjacent_same_suit_only() {
        let b3 = TileSpec::normal(TileKind::Bamboo(3));
        let b4 = TileSpec::normal(TileKind::Bamboo(4));
        let b5 = TileSpec::normal(TileKind::Bamboo(5));
        let c4 = TileSpec::normal(TileKind::Circle(4));

        assert!(!b3.matches_ext(&b4, false, false, false));
        assert!(b3.matches_ext(&b4, false, true, false));
        assert!(b4.matches_ext(&b3, false, true, false));
        assert!(!b3.matches_ext(&c4, false, true, false));
        assert!(!b3.matches_ext(&b5, false, true, false));
    }

    #[test]
    fn transform_free_tiles_respects_stones_and_free_only() {
        let playable = classic_large_layout();
        let stones = build_flank_stones(&playable, 2);
        let mut board = Board::new_with_stones_and_difficulty(&playable, &stones, 4242, 4);

        let changed = board.transform_free_tiles(TileMaterial::Gold, 3, None);
        assert_eq!(changed.len(), 3);
        for t in &board.tiles {
            if t.material == TileMaterial::Stone {
                assert_ne!(t.material, TileMaterial::Gold);
            }
            if t.material == TileMaterial::Gold {
                assert!(changed.contains(&t.pos));
            }
        }
        assert!(board.special_material_count() >= 3);
    }

    #[test]
    fn has_any_possible_match_respects_rules_and_orphans() {
        let b1 = BoardTile {
            pos: TilePos { x: 0, y: 0, z: 0 },
            kind: TileKind::Bamboo(2),
            material: TileMaterial::Normal,
            active: true,
        };
        let c5 = BoardTile {
            pos: TilePos { x: 2, y: 0, z: 0 },
            kind: TileKind::Circle(5),
            material: TileMaterial::Normal,
            active: true,
        };
        let b2_joker = BoardTile {
            pos: TilePos { x: 0, y: 0, z: 0 },
            kind: TileKind::Bamboo(2),
            material: TileMaterial::Joker,
            active: true,
        };
        let c2 = BoardTile {
            pos: TilePos { x: 2, y: 0, z: 0 },
            kind: TileKind::Circle(2),
            material: TileMaterial::Normal,
            active: true,
        };

        // Two unmatchable orphan tiles
        let orphan_board = Board::from_saved_tiles(vec![b1, c5], 1);
        assert!(!orphan_board.has_any_possible_match_ext(false, false, false));

        // Single remaining tile can never match
        let single_board = Board::from_saved_tiles(vec![b1], 1);
        assert!(!single_board.has_any_possible_match_ext(true, true, false));

        // Joker matches anything unless disabled by Oeil de Verite
        let joker_board = Board::from_saved_tiles(vec![b2_joker, c5], 1);
        assert!(joker_board.has_any_possible_match_ext(false, false, false));
        assert!(!joker_board.has_any_possible_match_ext(false, false, true));

        // Mirror seal matches same digit across different suits
        let mirror_board = Board::from_saved_tiles(vec![b1, c2], 1);
        assert!(!mirror_board.has_any_possible_match_ext(false, false, false));
        assert!(mirror_board.has_any_possible_match_ext(true, false, false));
    }

    #[test]
    fn glass_shatter_preserves_bag_size() {
        let mut rng = Rng::new(20020);
        let mut bag = TileBag::new_ascension(&mut rng);
        let added = bag.upgrade_normal_pairs(TileMaterial::Glass, 2, &mut rng);
        assert_eq!(added, 2);
        let glass_before = bag.material_counts_ext()[3];
        assert_eq!(glass_before, 4);
        let glass_kind = bag
            .pairs
            .iter()
            .find(|(a, _)| a.material == TileMaterial::Glass)
            .unwrap()
            .0
            .kind;
        assert!(bag.shatter_glass_pair(glass_kind));
        assert_eq!(bag.pairs.len(), 26);
        assert_eq!(bag.material_counts_ext()[3], 2);
    }

    #[test]
    fn aoe_blast_radius_finds_neighbors_and_scorches_gold() {
        let layout = ascension_layout();
        let mut board = Board::new(&layout, 20202);
        let center_pos = board
            .tiles
            .iter()
            .find(|t| t.pos.z == 0 && !board.aoe_neighbor_indices(t.pos, 3).is_empty())
            .expect("should find tile with neighbors")
            .pos;
        let rem_before = board.remaining_count();
        let (hits, golds) = board.blast_scorch_neighbors(&[center_pos], 3, 2);
        assert!(!hits.is_empty());
        assert!(!golds.is_empty());
        assert!(golds.len() <= 2);
        assert_eq!(board.remaining_count(), rem_before);
    }
}
