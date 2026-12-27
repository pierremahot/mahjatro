use macroquad::prelude::*;

/// Ratio of the flat ivory top face inside `assets/tile_blank.png` (measured from cropped sprite).
const TILE_FACE_W_RATIO: f32 = 0.850;
const TILE_FACE_H_RATIO: f32 = 0.886;

/// All preloaded textures bundled directly into the binary (works offline in native & WASM).
pub struct TileAssets {
    pub bg_table: Texture2D,
    pub tile_blank: Texture2D,
    pub sheet_honors: Texture2D,
    pub sheet_suits: Texture2D,
    pub icon_joker: Texture2D,
    pub sheet_bosses: Texture2D,
    pub sheet_talismans: Texture2D,
    pub sheet_seals: Texture2D,
}

impl TileAssets {
    pub fn load() -> Self {
        let bg_table = Texture2D::from_file_with_format(
            include_bytes!("../assets/bg_table.png"),
            Some(ImageFormat::Png),
        );
        let tile_blank = Texture2D::from_file_with_format(
            include_bytes!("../assets/tile_blank.png"),
            Some(ImageFormat::Png),
        );
        let sheet_honors = Texture2D::from_file_with_format(
            include_bytes!("../assets/sheet_honors.png"),
            Some(ImageFormat::Png),
        );
        let sheet_suits = Texture2D::from_file_with_format(
            include_bytes!("../assets/sheet_suits.png"),
            Some(ImageFormat::Png),
        );
        let icon_joker = Texture2D::from_file_with_format(
            include_bytes!("../assets/icon_joker.png"),
            Some(ImageFormat::Png),
        );
        let sheet_bosses = Texture2D::from_file_with_format(
            include_bytes!("../assets/sheet_bosses.png"),
            Some(ImageFormat::Png),
        );
        let sheet_talismans = Texture2D::from_file_with_format(
            include_bytes!("../assets/sheet_talismans.png"),
            Some(ImageFormat::Png),
        );
        let sheet_seals = Texture2D::from_file_with_format(
            include_bytes!("../assets/sheet_seals.png"),
            Some(ImageFormat::Png),
        );

        for tex in [
            &bg_table,
            &tile_blank,
            &sheet_honors,
            &sheet_suits,
            &icon_joker,
            &sheet_bosses,
            &sheet_talismans,
            &sheet_seals,
        ] {
            tex.set_filter(FilterMode::Linear);
        }

        Self {
            bg_table,
            tile_blank,
            sheet_honors,
            sheet_suits,
            icon_joker,
            sheet_bosses,
            sheet_talismans,
            sheet_seals,
        }
    }

    pub fn draw_talisman_emblem(&self, id: usize, dest: Rect, tint: Color) {
        if id < 20 {
            let col = (id % 5) as f32;
            let row = ((id / 5) % 4) as f32;
            let cw = self.sheet_talismans.width() / 5.0;
            let ch = self.sheet_talismans.height() / 4.0;
            draw_texture_ex(
                &self.sheet_talismans,
                dest.x,
                dest.y,
                tint,
                DrawTextureParams {
                    dest_size: Some(vec2(dest.w, dest.h)),
                    source: Some(Rect::new(col * cw, row * ch, cw, ch)),
                    ..Default::default()
                },
            );
        } else {
            draw_extended_talisman_emblem(id, dest, tint);
        }
    }

    pub fn draw_seal_emblem(&self, id: usize, dest: Rect, tint: Color) {
        if id < 8 {
            let col = (id % 4) as f32;
            let row = ((id / 4) % 2) as f32;
            let cw = self.sheet_seals.width() / 4.0;
            let ch = self.sheet_seals.height() / 2.0;
            draw_texture_ex(
                &self.sheet_seals,
                dest.x,
                dest.y,
                tint,
                DrawTextureParams {
                    dest_size: Some(vec2(dest.w, dest.h)),
                    source: Some(Rect::new(col * cw, row * ch, cw, ch)),
                    ..Default::default()
                },
            );
        } else {
            draw_extended_seal_emblem(id, dest, tint);
        }
    }

    pub fn draw_spell_emblem(&self, id: usize, dest: Rect, tint: Color) {
        draw_spell_vector_emblem(id, dest, tint);
    }

    pub fn draw_crest_emblem(&self, dest: Rect, tint: Color) {
        draw_imperial_crest(dest, tint);
    }

    pub fn draw_boss_emblem(&self, boss_id: u8, dest: Rect, tint: Color) {
        let col = (boss_id % 3) as f32;
        let row = ((boss_id / 3) % 2) as f32;
        let cw = self.sheet_bosses.width() / 3.0;
        let ch = self.sheet_bosses.height() / 2.0;
        draw_texture_ex(
            &self.sheet_bosses,
            dest.x,
            dest.y,
            tint,
            DrawTextureParams {
                dest_size: Some(vec2(dest.w, dest.h)),
                source: Some(Rect::new(col * cw, row * ch, cw, ch)),
                ..Default::default()
            },
        );
    }

    fn draw_honor_cell(&self, col: u32, row: u32, dest: Rect, tint: Color) {
        let cw = self.sheet_honors.width() / 4.0;
        let ch = self.sheet_honors.height() / 3.0;
        draw_texture_ex(
            &self.sheet_honors,
            dest.x,
            dest.y,
            tint,
            DrawTextureParams {
                dest_size: Some(vec2(dest.w, dest.h)),
                source: Some(Rect::new(col as f32 * cw, row as f32 * ch, cw, ch)),
                ..Default::default()
            },
        );
    }

    fn draw_suit_cell(&self, col: u32, row: u32, dest: Rect, tint: Color) {
        let cw = self.sheet_suits.width() / 2.0;
        let ch = self.sheet_suits.height() / 2.0;
        draw_texture_ex(
            &self.sheet_suits,
            dest.x,
            dest.y,
            tint,
            DrawTextureParams {
                dest_size: Some(vec2(dest.w, dest.h)),
                source: Some(Rect::new(col as f32 * cw, row as f32 * ch, cw, ch)),
                ..Default::default()
            },
        );
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Suit {
    Bamboo,
    Circle,
    Character,
    Wind,
    Dragon,
    Season,
}

impl Suit {
    pub fn all() -> [Suit; 6] {
        [
            Suit::Bamboo,
            Suit::Circle,
            Suit::Character,
            Suit::Wind,
            Suit::Dragon,
            Suit::Season,
        ]
    }

    pub fn label(self) -> &'static str {
        match self {
            Suit::Bamboo => "Bambous",
            Suit::Circle => "Cercles",
            Suit::Character => "Caracteres",
            Suit::Wind => "Vents",
            Suit::Dragon => "Dragons",
            Suit::Season => "Saisons",
        }
    }

    pub fn color(self) -> Color {
        match self {
            Suit::Bamboo => Color::from_rgba(24, 138, 66, 255),
            Suit::Circle => Color::from_rgba(28, 102, 204, 255),
            Suit::Character => Color::from_rgba(198, 36, 42, 255),
            Suit::Wind => Color::from_rgba(28, 32, 38, 255),
            Suit::Dragon => Color::from_rgba(140, 48, 178, 255),
            Suit::Season => Color::from_rgba(204, 142, 16, 255),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum WindDir {
    East,
    South,
    West,
    North,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DragonKind {
    Red,
    Green,
    Blue,
}

/// Special roguelite tile materials (inspired by Cursed Words & Balatro).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum TileMaterial {
    #[default]
    Normal,
    /// x2 Base points and +2 Coins when cleared.
    Gold,
    /// +1 passive Mult for each Jade tile still active on the board.
    Jade,
    /// Wildcard tile: matches any free tile and preserves combo.
    Joker,
    /// Fragile crystalline tile: x2 Mult per Glass tile, 25% shatter chance on score.
    Glass,
    /// Explosive tile: Blast Radius AoE (+25 Base/neighbor, scorches up to 2 neighbors to Gold).
    Bomb,
    /// Resonant prism tile: AoE zone (+1 Mult/neighbor, +1 extra per same-suit neighbor).
    Prism,
    /// Permanent unremovable stone obstacle (Classic Journey & Daily).
    Stone,
}

impl TileMaterial {
    pub fn badge(self) -> Option<&'static str> {
        match self {
            TileMaterial::Normal | TileMaterial::Stone => None,
            TileMaterial::Gold => Some("OR"),
            TileMaterial::Jade => Some("JD"),
            TileMaterial::Joker => Some("?"),
            TileMaterial::Glass => Some("VRR"),
            TileMaterial::Bomb => Some("BOM"),
            TileMaterial::Prism => Some("PRS"),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TileKind {
    Bamboo(u8),
    Circle(u8),
    Character(u8),
    Wind(WindDir),
    Dragon(DragonKind),
    Season(u8),
}

impl TileKind {
    pub fn all_standard_kinds() -> Vec<TileKind> {
        let mut v = Vec::with_capacity(34);
        for n in 1..=9 {
            v.push(TileKind::Bamboo(n));
        }
        for n in 1..=9 {
            v.push(TileKind::Circle(n));
        }
        for n in 1..=9 {
            v.push(TileKind::Character(n));
        }
        v.push(TileKind::Wind(WindDir::East));
        v.push(TileKind::Wind(WindDir::South));
        v.push(TileKind::Wind(WindDir::West));
        v.push(TileKind::Wind(WindDir::North));
        v.push(TileKind::Dragon(DragonKind::Red));
        v.push(TileKind::Dragon(DragonKind::Green));
        v.push(TileKind::Dragon(DragonKind::Blue));
        v
    }

    pub fn suit(self) -> Suit {
        match self {
            TileKind::Bamboo(_) => Suit::Bamboo,
            TileKind::Circle(_) => Suit::Circle,
            TileKind::Character(_) => Suit::Character,
            TileKind::Wind(_) => Suit::Wind,
            TileKind::Dragon(_) => Suit::Dragon,
            TileKind::Season(_) => Suit::Season,
        }
    }

    pub fn number_value(self) -> Option<u8> {
        match self {
            TileKind::Bamboo(n) | TileKind::Circle(n) | TileKind::Character(n) => Some(n),
            _ => None,
        }
    }

    pub fn matches(&self, other: &TileKind) -> bool {
        match (self, other) {
            (TileKind::Season(_), TileKind::Season(_)) => true,
            _ => self == other,
        }
    }

    pub fn base_points(self) -> i32 {
        match self {
            TileKind::Bamboo(n) | TileKind::Circle(n) | TileKind::Character(n) => {
                15 + (n as i32) * 2
            }
            TileKind::Wind(_) => 32,
            TileKind::Dragon(_) => 40,
            TileKind::Season(_) => 50,
        }
    }

    pub fn short_label(self) -> &'static str {
        match self {
            TileKind::Bamboo(1) => "1",
            TileKind::Bamboo(2) => "2",
            TileKind::Bamboo(3) => "3",
            TileKind::Bamboo(4) => "4",
            TileKind::Bamboo(5) => "5",
            TileKind::Bamboo(6) => "6",
            TileKind::Bamboo(7) => "7",
            TileKind::Bamboo(8) => "8",
            TileKind::Bamboo(9) => "9",
            TileKind::Circle(1) => "1",
            TileKind::Circle(2) => "2",
            TileKind::Circle(3) => "3",
            TileKind::Circle(4) => "4",
            TileKind::Circle(5) => "5",
            TileKind::Circle(6) => "6",
            TileKind::Circle(7) => "7",
            TileKind::Circle(8) => "8",
            TileKind::Circle(9) => "9",
            TileKind::Character(1) => "1",
            TileKind::Character(2) => "2",
            TileKind::Character(3) => "3",
            TileKind::Character(4) => "4",
            TileKind::Character(5) => "5",
            TileKind::Character(6) => "6",
            TileKind::Character(7) => "7",
            TileKind::Character(8) => "8",
            TileKind::Character(9) => "9",
            TileKind::Wind(WindDir::East) => "E",
            TileKind::Wind(WindDir::South) => "S",
            TileKind::Wind(WindDir::West) => "O",
            TileKind::Wind(WindDir::North) => "N",
            TileKind::Dragon(DragonKind::Red) => "R",
            TileKind::Dragon(DragonKind::Green) => "V",
            TileKind::Dragon(DragonKind::Blue) => "B",
            TileKind::Season(1) => "P",
            TileKind::Season(2) => "E",
            TileKind::Season(3) => "A",
            TileKind::Season(4) => "H",
            _ => "?",
        }
    }
}

/// User-configurable accessibility & display preferences.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DigitSize {
    Normal,
    Large,
    ExtraLarge,
}

impl DigitSize {
    pub fn label(self) -> &'static str {
        match self {
            DigitSize::Normal => "Normal",
            DigitSize::Large => "Grand",
            DigitSize::ExtraLarge => "Tres grand",
        }
    }

    pub fn next(self) -> Self {
        match self {
            DigitSize::Normal => DigitSize::Large,
            DigitSize::Large => DigitSize::ExtraLarge,
            DigitSize::ExtraLarge => DigitSize::Normal,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct VisualSettings {
    pub digit_size: DigitSize,
    pub large_classic_board: bool,
    pub high_contrast_blocked: bool,
    pub fast_scoring: bool,
}

impl Default for VisualSettings {
    fn default() -> Self {
        Self {
            digit_size: DigitSize::Large,
            large_classic_board: false,
            high_contrast_blocked: false,
            fast_scoring: false,
        }
    }
}

/// Visual layout parameters for projecting `(x, y, z)` into screen space.
#[derive(Clone, Copy, Debug)]
pub struct TileMetrics {
    pub origin_x: f32,
    pub origin_y: f32,
    pub tile_w: f32,
    pub tile_h: f32,
    pub z_dx: f32,
    pub z_dy: f32,
    pub bevel: f32,
}

impl TileMetrics {
    /// Computes the screen-space top-left rectangle of a tile's top face.
    pub fn face_rect(&self, x: i32, y: i32, z: i32) -> Rect {
        let fx = self.origin_x + (x as f32) * (self.tile_w * 0.5) - (z as f32) * self.z_dx;
        let fy = self.origin_y + (y as f32) * (self.tile_h * 0.5) - (z as f32) * self.z_dy;
        Rect::new(fx, fy, self.tile_w, self.tile_h)
    }
}

/// Draws a single tile using the Nano Banana zen porcelain-and-jade 2.5D tile sprite
/// plus sumi-e / watercolor artwork overlays, special roguelite materials, and hidden state.
#[allow(clippy::too_many_arguments)]
pub fn draw_tile_25d(
    assets: &TileAssets,
    settings: &VisualSettings,
    kind: TileKind,
    material: TileMaterial,
    is_hidden: bool,
    rect: Rect,
    bevel: f32,
    is_free: bool,
    is_selected: bool,
    is_hinted: bool,
    is_hovered: bool,
) {
    let is_stone = material == TileMaterial::Stone;
    let lift = if is_stone {
        0.0
    } else if is_selected {
        3.5
    } else if is_hovered && is_free {
        1.5
    } else {
        0.0
    };
    let face = Rect::new(rect.x - lift * 0.5, rect.y - lift, rect.w, rect.h);

    let sprite_w = face.w / TILE_FACE_W_RATIO;
    let sprite_h = face.h / TILE_FACE_H_RATIO;

    // 1. Soft silhouette drop shadow using the tile sprite itself
    let shadow_alpha = if is_selected { 0.42 } else { 0.34 };
    draw_texture_ex(
        &assets.tile_blank,
        face.x + bevel * 0.55 + lift * 0.6,
        face.y + bevel * 0.70 + lift * 0.9,
        Color::new(0.02, 0.06, 0.04, shadow_alpha),
        DrawTextureParams {
            dest_size: Some(vec2(sprite_w, sprite_h)),
            ..Default::default()
        },
    );

    if is_stone {
        // Dark sculpted basalt stone obstacle block (fixed, never selectable)
        draw_texture_ex(
            &assets.tile_blank,
            face.x,
            face.y,
            Color::from_rgba(92, 98, 96, 255),
            DrawTextureParams {
                dest_size: Some(vec2(sprite_w, sprite_h)),
                ..Default::default()
            },
        );
        let pad = face.w * 0.12;
        draw_rectangle(
            face.x + pad,
            face.y + pad,
            face.w - pad * 2.0,
            face.h - pad * 2.0,
            Color::from_rgba(68, 74, 72, 235),
        );
        draw_rectangle_lines(
            face.x + pad,
            face.y + pad,
            face.w - pad * 2.0,
            face.h - pad * 2.0,
            2.0,
            Color::from_rgba(128, 134, 132, 220),
        );
        // Subtle carved X / diamond stone relief
        let cx = face.x + face.w * 0.5;
        let cy = face.y + face.h * 0.5;
        let r = face.w.min(face.h) * 0.24;
        draw_poly_lines(
            cx,
            cy,
            4,
            r,
            45.0,
            2.0,
            Color::from_rgba(148, 154, 152, 185),
        );
        draw_line(
            cx - r * 0.65,
            cy - r * 0.65,
            cx + r * 0.65,
            cy + r * 0.65,
            1.8,
            Color::from_rgba(44, 48, 48, 210),
        );
        draw_line(
            cx + r * 0.65,
            cy - r * 0.65,
            cx - r * 0.65,
            cy + r * 0.65,
            1.8,
            Color::from_rgba(44, 48, 48, 210),
        );
        return;
    }

    // 2. Tactile 2.5D porcelain-and-jade blank tile body (tinted by material / hidden / blocked)
    let base_free_tint = if is_hidden {
        Color::from_rgba(62, 118, 86, 255)
    } else {
        match material {
            TileMaterial::Normal => {
                if is_hovered {
                    WHITE
                } else {
                    Color::from_rgba(250, 248, 244, 255)
                }
            }
            // Unmistakable rich metallic gold tile!
            TileMaterial::Gold => Color::from_rgba(255, 204, 48, 255),
            TileMaterial::Jade => Color::from_rgba(176, 246, 204, 255),
            // Luminous pearl-gold ivory for Joker so the 4-suit emblem pops!
            TileMaterial::Joker => Color::from_rgba(255, 246, 218, 255),
            // Icy crystalline glass tint
            TileMaterial::Glass => Color::from_rgba(182, 238, 255, 255),
            // Warm ember-crimson glow for Bomb tiles
            TileMaterial::Bomb => Color::from_rgba(255, 178, 138, 255),
            // Iridescent amethyst-cyan for Prism tiles
            TileMaterial::Prism => Color::from_rgba(214, 186, 255, 255),
            TileMaterial::Stone => Color::from_rgba(92, 98, 96, 255),
        }
    };

    let blocked_scale = if settings.high_contrast_blocked {
        0.50
    } else {
        0.67
    };
    let tile_tint = if is_selected {
        Color::from_rgba(255, 248, 198, 255)
    } else if is_free {
        base_free_tint
    } else {
        Color::new(
            base_free_tint.r * blocked_scale,
            base_free_tint.g * blocked_scale,
            base_free_tint.b * blocked_scale,
            1.0,
        )
    };

    draw_texture_ex(
        &assets.tile_blank,
        face.x,
        face.y,
        tile_tint,
        DrawTextureParams {
            dest_size: Some(vec2(sprite_w, sprite_h)),
            ..Default::default()
        },
    );

    // 3. Artwork or hidden fog emblem
    if is_hidden {
        let fs = (face.w * 0.50).clamp(16.0, 42.0);
        let dims = measure_text("?", None, fs as u16, 1.0);
        draw_text(
            "?",
            face.x + (face.w - dims.width) * 0.5,
            face.y + (face.h + dims.height * 0.65) * 0.5,
            fs,
            Color::from_rgba(196, 236, 206, 190),
        );
    } else if material == TileMaterial::Joker {
        // Custom Nano Banana 4-suit golden lotus Joker emblem
        let sz = face.w.min(face.h) * 0.90;
        let art_tint = if is_free {
            WHITE
        } else {
            Color::from_rgba(172, 166, 152, 210)
        };
        draw_texture_ex(
            &assets.icon_joker,
            face.x + (face.w - sz) * 0.5,
            face.y + (face.h - sz) * 0.52,
            art_tint,
            DrawTextureParams {
                dest_size: Some(vec2(sz, sz)),
                ..Default::default()
            },
        );
        // Subtle animated golden shimmer corner tag
        let lbl = "JOKER";
        let lfs = (face.w * 0.19).clamp(9.0, 15.0);
        let ld = measure_text(lbl, None, lfs as u16, 1.0);
        let pw = ld.width + 6.0;
        let ph = ld.height + 4.0;
        let bx = face.x + (face.w - pw) * 0.5;
        let by = face.y + face.h * 0.04;
        draw_rectangle(bx, by, pw, ph, Color::from_rgba(128, 42, 168, if is_free { 235 } else { 155 }));
        draw_text(lbl, bx + 3.0, by + ph - 3.0, lfs, Color::from_rgba(255, 228, 128, 255));
    } else {
        let art_tint = if is_free {
            WHITE
        } else if settings.high_contrast_blocked {
            Color::from_rgba(116, 114, 108, 195)
        } else {
            Color::from_rgba(155, 152, 146, 215)
        };
        let corner_alpha = if is_free {
            255
        } else if settings.high_contrast_blocked {
            115
        } else {
            155
        };
        draw_tile_artwork(assets, settings, kind, face, art_tint, corner_alpha, is_free);

        // Animated diagonal golden glint on Gold tiles!
        if material == TileMaterial::Gold && is_free {
            let phase = ((get_time() as f32 * 0.85 + face.x * 0.005) % 1.4) - 0.2;
            if phase > 0.0 && phase < 1.0 {
                let gx = face.x + phase * face.w;
                let g_col = Color::from_rgba(255, 252, 220, 115);
                draw_line(
                    gx - 8.0,
                    face.y + face.h * 0.06,
                    gx + 8.0,
                    face.y + face.h * 0.94,
                    8.0,
                    g_col,
                );
            }
        } else if material == TileMaterial::Glass && is_free {
            // Crystalline specular diagonal streak + subtle corner glint
            let g_col = Color::from_rgba(230, 252, 255, 165);
            draw_line(
                face.x + face.w * 0.14,
                face.y + face.h * 0.08,
                face.x + face.w * 0.42,
                face.y + face.h * 0.56,
                4.5,
                g_col,
            );
            draw_line(
                face.x + face.w * 0.54,
                face.y + face.h * 0.12,
                face.x + face.w * 0.78,
                face.y + face.h * 0.48,
                2.5,
                Color::from_rgba(240, 255, 255, 130),
            );
            // Subtle fracture hairline hint at bottom-left
            draw_line(
                face.x + face.w * 0.12,
                face.y + face.h * 0.84,
                face.x + face.w * 0.28,
                face.y + face.h * 0.72,
                1.5,
                Color::from_rgba(200, 244, 255, 160),
            );
        } else if material == TileMaterial::Bomb && is_free {
            let pulse = (get_time() as f32 * 4.2 + face.x * 0.02).sin() * 0.5 + 0.5;
            let cx = face.x + face.w * 0.5;
            let cy = face.y + face.h * 0.5;
            let r = face.w.min(face.h) * (0.34 + pulse * 0.08);
            draw_circle_lines(
                cx,
                cy,
                r,
                2.0,
                Color::from_rgba(255, 98, 42, (120.0 + pulse * 100.0) as u8),
            );
        } else if material == TileMaterial::Prism && is_free {
            let pulse = (get_time() as f32 * 3.1 + face.y * 0.02).sin() * 0.5 + 0.5;
            let cx = face.x + face.w * 0.5;
            let cy = face.y + face.h * 0.5;
            let r = face.w.min(face.h) * (0.36 + pulse * 0.06);
            draw_poly_lines(
                cx,
                cy,
                4,
                r,
                45.0,
                2.0,
                Color::from_rgba(128, 232, 255, (115.0 + pulse * 95.0) as u8),
            );
        }

        // Material tag in bottom-right corner for special tiles
        if let Some(tag) = material.badge() {
            let mfs = (face.w * 0.21).clamp(10.0, 17.0);
            let md = measure_text(tag, None, mfs as u16, 1.0);
            let pw = md.width + 8.0;
            let ph = md.height + 5.0;
            let bx = face.x + face.w - pw - face.w * 0.05;
            let by = face.y + face.h - ph - face.h * 0.05;
            let (bg, fg) = match material {
                TileMaterial::Gold => (
                    Color::from_rgba(128, 76, 10, 248),
                    Color::from_rgba(255, 226, 98, 255),
                ),
                TileMaterial::Jade => (Color::from_rgba(22, 148, 86, 242), WHITE),
                TileMaterial::Glass => (
                    Color::from_rgba(28, 128, 168, 245),
                    Color::from_rgba(226, 252, 255, 255),
                ),
                TileMaterial::Bomb => (
                    Color::from_rgba(178, 42, 24, 248),
                    Color::from_rgba(255, 224, 118, 255),
                ),
                TileMaterial::Prism => (
                    Color::from_rgba(118, 44, 188, 245),
                    Color::from_rgba(162, 244, 255, 255),
                ),
                _ => (Color::from_rgba(128, 48, 182, 242), WHITE),
            };
            draw_rectangle(bx, by, pw, ph, bg);
            draw_text(tag, bx + 4.0, by + ph - 4.0, mfs, fg);
        }
    }

    // 4. Material shimmer border + Selection / Hint / Hover highlights
    let pad = face.w * 0.04;
    if !is_hidden && !is_selected && material != TileMaterial::Normal {
        let (m_col, thick) = match material {
            TileMaterial::Gold => (
                Color::from_rgba(255, 192, 16, if is_free { 255 } else { 140 }),
                3.2,
            ),
            TileMaterial::Jade => (
                Color::from_rgba(36, 198, 118, if is_free { 235 } else { 115 }),
                2.5,
            ),
            TileMaterial::Joker => (
                Color::from_rgba(196, 128, 242, if is_free { 235 } else { 120 }),
                2.6,
            ),
            TileMaterial::Glass => (
                Color::from_rgba(132, 232, 255, if is_free { 245 } else { 125 }),
                2.8,
            ),
            TileMaterial::Bomb => (
                Color::from_rgba(255, 108, 46, if is_free { 250 } else { 130 }),
                3.0,
            ),
            TileMaterial::Prism => (
                Color::from_rgba(192, 118, 255, if is_free { 245 } else { 125 }),
                2.8,
            ),
            TileMaterial::Normal | TileMaterial::Stone => (BLANK, 1.0),
        };
        draw_rectangle_lines(
            face.x + pad * 0.35,
            face.y + pad * 0.35,
            face.w - pad * 0.7,
            face.h - pad * 0.7,
            thick,
            m_col,
        );
    }

    if is_selected {
        draw_rectangle_lines(
            face.x + pad * 0.3,
            face.y + pad * 0.3,
            face.w - pad * 0.6,
            face.h - pad * 0.6,
            3.5,
            Color::from_rgba(245, 192, 42, 255),
        );
        draw_rectangle_lines(
            face.x - 1.5,
            face.y - 1.5,
            face.w + 3.0,
            face.h + 3.0,
            2.0,
            Color::from_rgba(255, 232, 130, 210),
        );
    } else if is_hinted {
        let pulse = ((get_time() * 6.0).sin() * 0.5 + 0.5) as f32;
        let glow = Color::from_rgba(52, 232, 192, (145.0 + pulse * 110.0) as u8);
        draw_rectangle_lines(
            face.x + pad * 0.3,
            face.y + pad * 0.3,
            face.w - pad * 0.6,
            face.h - pad * 0.6,
            3.5,
            glow,
        );
    } else if is_hovered && is_free {
        draw_rectangle_lines(
            face.x + pad * 0.5,
            face.y + pad * 0.5,
            face.w - pad,
            face.h - pad,
            2.0,
            Color::from_rgba(245, 205, 88, 170),
        );
    }
}

fn with_alpha(c: Color, alpha: u8) -> Color {
    Color::new(c.r, c.g, c.b, alpha as f32 / 255.0)
}

fn draw_tile_artwork(
    assets: &TileAssets,
    settings: &VisualSettings,
    kind: TileKind,
    face: Rect,
    art_tint: Color,
    corner_alpha: u8,
    is_free: bool,
) {
    let s = face.w.min(face.h);

    let corner_col = match kind {
        TileKind::Dragon(DragonKind::Red) => Color::from_rgba(196, 36, 40, corner_alpha),
        TileKind::Dragon(DragonKind::Green) => Color::from_rgba(26, 132, 66, corner_alpha),
        TileKind::Dragon(DragonKind::Blue) => Color::from_rgba(32, 92, 186, corner_alpha),
        _ => with_alpha(kind.suit().color(), corner_alpha),
    };

    // Draw main emblem FIRST so the high-visibility corner badge sits cleanly on top if enlarged
    match kind {
        TileKind::Bamboo(1) => {
            let sz = face.w * 0.80;
            let dest = Rect::new(
                face.x + (face.w - sz) * 0.5,
                face.y + (face.h - sz) * 0.55,
                sz,
                sz,
            );
            assets.draw_suit_cell(1, 0, dest, art_tint);
        }
        TileKind::Bamboo(n) => {
            draw_bamboo_pips(assets, n, face, art_tint);
        }
        TileKind::Circle(1) => {
            let sz = face.w * 0.78;
            let dest = Rect::new(
                face.x + (face.w - sz) * 0.5,
                face.y + (face.h - sz) * 0.55,
                sz,
                sz,
            );
            assets.draw_suit_cell(1, 1, dest, art_tint);
        }
        TileKind::Circle(n) => {
            draw_circle_pips(assets, n, face, art_tint);
        }
        TileKind::Character(n) => {
            let digit = format!("{n}");
            let scale = match settings.digit_size {
                DigitSize::Normal => 0.52,
                DigitSize::Large => 0.60,
                DigitSize::ExtraLarge => 0.68,
            };
            let fs = (s * scale).clamp(18.0, 56.0);
            let dims = measure_text(&digit, None, fs as u16, 1.0);
            let cx = face.x + face.w * 0.54;
            draw_text(
                &digit,
                cx - dims.width * 0.5,
                face.y + face.h * 0.44,
                fs,
                corner_col,
            );

            let wan_sz = face.w * 0.58;
            let wan_dest = Rect::new(
                face.x + (face.w - wan_sz) * 0.5,
                face.y + face.h * 0.47,
                wan_sz,
                wan_sz,
            );
            assets.draw_honor_cell(3, 1, wan_dest, art_tint);
        }
        TileKind::Wind(dir) => {
            let col = match dir {
                WindDir::East => 0,
                WindDir::South => 1,
                WindDir::West => 2,
                WindDir::North => 3,
            };
            let sz = face.w * 0.74;
            let dest = Rect::new(
                face.x + (face.w - sz) * 0.54,
                face.y + (face.h - sz) * 0.56,
                sz,
                sz,
            );
            assets.draw_honor_cell(col, 0, dest, art_tint);
        }
        TileKind::Dragon(dk) => {
            let col = match dk {
                DragonKind::Red => 0,
                DragonKind::Green => 1,
                DragonKind::Blue => 2,
            };
            let sz = face.w * 0.74;
            let dest = Rect::new(
                face.x + (face.w - sz) * 0.54,
                face.y + (face.h - sz) * 0.56,
                sz,
                sz,
            );
            assets.draw_honor_cell(col, 1, dest, art_tint);
        }
        TileKind::Season(n) => {
            let col = ((n.saturating_sub(1)) % 4) as u32;
            let sz = face.w * 0.76;
            let dest = Rect::new(
                face.x + (face.w - sz) * 0.52,
                face.y + (face.h - sz) * 0.56,
                sz,
                sz,
            );
            assets.draw_honor_cell(col, 2, dest, art_tint);
        }
    }

    // Corner index rendered on top with optional high-contrast pill for accessibility
    let lbl = kind.short_label();
    let (fs, draw_badge) = match settings.digit_size {
        DigitSize::Normal => ((s * 0.25).clamp(11.0, 22.0), false),
        DigitSize::Large => ((s * 0.34).clamp(15.0, 30.0), true),
        DigitSize::ExtraLarge => ((s * 0.44).clamp(19.0, 38.0), true),
    };
    let dims = measure_text(lbl, None, fs as u16, 1.0);
    let bx = face.x + face.w * 0.06;
    let by = face.y + face.h * 0.04;

    if draw_badge {
        let pad_x = (fs * 0.22).max(4.0);
        let pad_y = (fs * 0.16).max(3.0);
        let pill_w = dims.width + pad_x * 2.0;
        let pill_h = dims.height + pad_y * 2.0;
        let pill_bg = if is_free {
            Color::from_rgba(255, 252, 240, 238)
        } else {
            Color::from_rgba(160, 158, 150, 200)
        };
        draw_rectangle(bx, by, pill_w, pill_h, pill_bg);
        draw_rectangle_lines(
            bx,
            by,
            pill_w,
            pill_h,
            1.5,
            Color::new(corner_col.r, corner_col.g, corner_col.b, corner_col.a * 0.65),
        );
        // Subtle bold double-pass text for crispness
        let tx = bx + pad_x;
        let ty = by + pad_y + dims.height * 0.88;
        draw_text(lbl, tx + 0.8, ty, fs, corner_col);
        draw_text(lbl, tx, ty, fs, corner_col);
    } else {
        draw_text(
            lbl,
            bx + face.w * 0.03,
            by + font_baseline_offset(fs),
            fs,
            corner_col,
        );
    }
}

fn font_baseline_offset(fs: f32) -> f32 {
    fs * 0.82
}

fn draw_bamboo_pips(assets: &TileAssets, n: u8, face: Rect, tint: Color) {
    let area_x = face.x + face.w * 0.14;
    let area_y = face.y + face.h * 0.18;
    let area_w = face.w * 0.74;
    let area_h = face.h * 0.70;

    let (cols, rows) = match n {
        2 => (2, 1),
        3 => (3, 1),
        4 => (2, 2),
        5 | 6 => (3, 2),
        _ => (3, 3),
    };

    let cell_w = area_w / cols as f32;
    let cell_h = area_h / rows as f32;
    let pip_sz = cell_w.min(cell_h) * 1.12;

    let mut drawn = 0u8;
    for r in 0..rows {
        let remaining = (n - drawn) as usize;
        let in_row = remaining.min(cols);
        let ry = area_y + (r as f32 + 0.5) * cell_h;
        for c in 0..in_row {
            let rx = if in_row == 1 {
                area_x + area_w * 0.5
            } else {
                let span = (in_row - 1) as f32 * cell_w;
                area_x + (area_w - span) * 0.5 + (c as f32) * cell_w
            };
            let dest = Rect::new(rx - pip_sz * 0.5, ry - pip_sz * 0.5, pip_sz, pip_sz);
            assets.draw_suit_cell(0, 0, dest, tint);
            drawn += 1;
        }
    }
}

fn draw_circle_pips(assets: &TileAssets, n: u8, face: Rect, tint: Color) {
    let area_x = face.x + face.w * 0.14;
    let area_y = face.y + face.h * 0.18;
    let area_w = face.w * 0.74;
    let area_h = face.h * 0.70;

    let (cols, rows) = match n {
        2 => (1, 2),
        3 => (3, 1),
        4 => (2, 2),
        5 | 6 => (2, 3),
        _ => (3, 3),
    };

    let cell_w = area_w / cols as f32;
    let cell_h = area_h / rows as f32;
    let pip_sz = cell_w.min(cell_h) * 0.90;

    let mut drawn = 0u8;
    for r in 0..rows {
        let remaining = (n - drawn) as usize;
        let in_row = remaining.min(cols);
        let ry = area_y + (r as f32 + 0.5) * cell_h;
        for c in 0..in_row {
            let rx = if in_row == 1 {
                area_x + area_w * 0.5
            } else {
                let span = (in_row - 1) as f32 * cell_w;
                area_x + (area_w - span) * 0.5 + (c as f32) * cell_w
            };
            let dest = Rect::new(rx - pip_sz * 0.5, ry - pip_sz * 0.5, pip_sz, pip_sz);
            assets.draw_suit_cell(0, 1, dest, tint);
            drawn += 1;
        }
    }
}

/// Renders an illustrated 2.5D Mahjong power tile (for Talismans & Rule Seals)
/// used in the top HUD tray, Shop cards, and Codex gallery.
#[allow(clippy::too_many_arguments)]
pub fn draw_power_tile_25d(
    assets: &TileAssets,
    dest: Rect,
    rarity_col: Color,
    is_seal: bool,
    art_id: usize,
    level: u8,
    badge_text: &str,
    pop: f32,
    hovered: bool,
    silenced: bool,
) {
    let lift = pop * 11.0;
    let scale = 1.0 + pop * 0.14 + if hovered { 0.05 } else { 0.0 };
    let dw = dest.w * scale;
    let dh = dest.h * scale;
    let dx = dest.x - (dw - dest.w) * 0.5;
    let dy = dest.y - (dh - dest.h) * 0.5 - lift;

    // Soft outer glow border when hovered or triggered
    if pop > 0.05 || hovered {
        let glow = if pop > 0.05 {
            Color::new(1.0, 0.88, 0.30, (0.45 + pop * 0.5).clamp(0.0, 0.95))
        } else {
            Color::new(rarity_col.r, rarity_col.g, rarity_col.b, 0.88)
        };
        draw_rectangle_lines(dx - 2.0, dy - 2.0, dw + 4.0, dh + 4.0, if pop > 0.05 { 3.5 } else { 2.5 }, glow);
    }

    // Subtle rarity-tinted ivory tile body
    let tile_tint = if silenced {
        Color::from_rgba(148, 138, 140, 225)
    } else if is_seal {
        Color::from_rgba(246, 228, 242, 255)
    } else {
        Color::new(
            0.90 + rarity_col.r * 0.10,
            0.90 + rarity_col.g * 0.10,
            0.90 + rarity_col.b * 0.10,
            1.0,
        )
    };

    draw_texture_ex(
        &assets.tile_blank,
        dx,
        dy,
        tile_tint,
        DrawTextureParams {
            dest_size: Some(vec2(dw, dh)),
            ..Default::default()
        },
    );

    let face_w = dw * TILE_FACE_W_RATIO;
    let face_h = dh * TILE_FACE_H_RATIO;
    let art_tint = if silenced {
        Color::from_rgba(130, 120, 122, 200)
    } else {
        WHITE
    };

    // Centered illustrated emblem inside flat tile face
    let art_sz = (face_w * 0.80).min(face_h * 0.68);
    let art_rect = Rect::new(
        dx + (face_w - art_sz) * 0.5,
        dy + (face_h - art_sz) * 0.38,
        art_sz,
        art_sz,
    );
    if is_seal {
        assets.draw_seal_emblem(art_id, art_rect, art_tint);
    } else {
        assets.draw_talisman_emblem(art_id, art_rect, art_tint);
    }

    // Compact rarity/level pill top-right
    if face_w >= 34.0 {
        let tag = if is_seal {
            "S"
        } else {
            match level {
                2 => "II",
                3 => "III",
                _ => "I",
            }
        };
        let pill_w = if tag.len() >= 3 { 24.0 } else { 18.0 };
        let px = dx + face_w - pill_w - 2.0;
        let py = dy + 2.0;
        draw_rectangle(px, py, pill_w, 15.0, rarity_col);
        draw_text(
            tag,
            px + 3.0,
            py + 12.5,
            14.0,
            Color::from_rgba(18, 18, 18, 255),
        );
    }

    // Readable bottom effect pill
    if !badge_text.is_empty() && face_w >= 38.0 {
        let mut b_fs = (face_w * 0.28).clamp(11.0, 15.0);
        while b_fs > 10.0
            && measure_text(badge_text, None, b_fs as u16, 1.0).width > face_w - 4.0
        {
            b_fs -= 1.0;
        }
        let bd = measure_text(badge_text, None, b_fs as u16, 1.0);
        let bw = (bd.width + 6.0).min(face_w - 2.0);
        let bh = b_fs + 4.0;
        let bx = dx + (face_w - bw) * 0.5;
        let by = dy + face_h - bh - 1.0;
        draw_rectangle(bx, by, bw, bh, Color::from_rgba(14, 24, 20, 232));
        draw_text(
            badge_text,
            bx + (bw - bd.width) * 0.5,
            by + bh - 3.0,
            b_fs,
            Color::from_rgba(255, 228, 118, 255),
        );
    }

    if silenced {
        draw_line(dx + 4.0, dy + 4.0, dx + face_w - 4.0, dy + face_h - 4.0, 2.5, RED);
        draw_line(dx + face_w - 4.0, dy + 4.0, dx + 4.0, dy + face_h - 4.0, 2.5, RED);
    }
}

/// Renders an arcane 2.5D Mahjong Spell tile (consumable active powers)
/// used in the right-flank Spell Dock, Shop cards, Codex, and Unlock Recap.
#[allow(clippy::too_many_arguments)]
pub fn draw_spell_tile_25d(
    assets: &TileAssets,
    dest: Rect,
    rarity_col: Color,
    spell_id: usize,
    badge_text: &str,
    pop: f32,
    hovered: bool,
    disabled: bool,
) {
    let lift = pop * 10.0;
    let scale = 1.0 + pop * 0.14 + if hovered && !disabled { 0.06 } else { 0.0 };
    let dw = dest.w * scale;
    let dh = dest.h * scale;
    let dx = dest.x - (dw - dest.w) * 0.5;
    let dy = dest.y - (dh - dest.h) * 0.5 - lift;

    if pop > 0.05 || (hovered && !disabled) {
        let glow = if pop > 0.05 {
            Color::new(0.62, 0.78, 1.0, (0.50 + pop * 0.45).clamp(0.0, 0.95))
        } else {
            Color::new(rarity_col.r, rarity_col.g, rarity_col.b, 0.92)
        };
        draw_rectangle_lines(
            dx - 2.5,
            dy - 2.5,
            dw + 5.0,
            dh + 5.0,
            if pop > 0.05 { 3.5 } else { 2.8 },
            glow,
        );
    }

    let tile_tint = if disabled {
        Color::from_rgba(142, 144, 158, 210)
    } else {
        Color::from_rgba(222, 228, 252, 255)
    };

    draw_texture_ex(
        &assets.tile_blank,
        dx,
        dy,
        tile_tint,
        DrawTextureParams {
            dest_size: Some(vec2(dw, dh)),
            ..Default::default()
        },
    );

    let face_w = dw * TILE_FACE_W_RATIO;
    let face_h = dh * TILE_FACE_H_RATIO;
    let art_tint = if disabled {
        Color::from_rgba(140, 140, 155, 190)
    } else {
        WHITE
    };

    // Subtle arcane indigo frame inside the tile face
    draw_rectangle_lines(
        dx + 2.5,
        dy + 2.5,
        face_w - 5.0,
        face_h - 5.0,
        1.6,
        Color::new(rarity_col.r, rarity_col.g, rarity_col.b, if disabled { 0.35 } else { 0.75 }),
    );

    // Centered vector spell emblem
    let art_sz = (face_w * 0.80).min(face_h * 0.66);
    let art_rect = Rect::new(
        dx + (face_w - art_sz) * 0.5,
        dy + (face_h - art_sz) * 0.42,
        art_sz,
        art_sz,
    );
    assets.draw_spell_emblem(spell_id, art_rect, art_tint);

    // Top-right "ARC" pill
    if face_w >= 34.0 {
        let tag = "ARC";
        let pill_w = 27.0;
        let px = dx + face_w - pill_w - 2.0;
        let py = dy + 2.0;
        draw_rectangle(px, py, pill_w, 14.0, rarity_col);
        draw_text(tag, px + 3.0, py + 11.5, 12.0, Color::from_rgba(16, 18, 26, 255));
    }

    // Auto-fitting bottom effect pill
    if !badge_text.is_empty() && face_w >= 38.0 {
        let mut b_fs = (face_w * 0.27).clamp(11.0, 15.0);
        while b_fs > 10.0
            && measure_text(badge_text, None, b_fs as u16, 1.0).width > face_w - 4.0
        {
            b_fs -= 1.0;
        }
        let bd = measure_text(badge_text, None, b_fs as u16, 1.0);
        let bw = (bd.width + 6.0).min(face_w - 2.0);
        let bh = b_fs + 4.0;
        let bx = dx + (face_w - bw) * 0.5;
        let by = dy + face_h - bh - 1.5;
        draw_rectangle(bx, by, bw, bh, Color::from_rgba(18, 20, 42, 238));
        draw_text(
            badge_text,
            bx + (bw - bd.width) * 0.5,
            by + bh - 3.0,
            b_fs,
            Color::from_rgba(182, 224, 255, 255),
        );
    }
}

fn tint_mul(c: Color, tint: Color) -> Color {
    Color::new(c.r * tint.r, c.g * tint.g, c.b * tint.b, c.a * tint.a)
}

fn draw_star(cx: f32, cy: f32, outer_r: f32, inner_r: f32, points: usize, rot: f32, col: Color) {
    let total = points * 2;
    let step = std::f32::consts::TAU / total as f32;
    let center = vec2(cx, cy);
    for i in 0..total {
        let r0 = if i % 2 == 0 { outer_r } else { inner_r };
        let r1 = if (i + 1) % 2 == 0 { outer_r } else { inner_r };
        let a0 = rot + i as f32 * step;
        let a1 = rot + (i + 1) as f32 * step;
        draw_triangle(
            center,
            vec2(cx + a0.cos() * r0, cy + a0.sin() * r0),
            vec2(cx + a1.cos() * r1, cy + a1.sin() * r1),
            col,
        );
    }
}

fn draw_arc_stroke(cx: f32, cy: f32, radius: f32, start_ang: f32, end_ang: f32, thick: f32, col: Color) {
    let segs = 20;
    let mut prev = vec2(cx + start_ang.cos() * radius, cy + start_ang.sin() * radius);
    for i in 1..=segs {
        let t = i as f32 / segs as f32;
        let a = start_ang + (end_ang - start_ang) * t;
        let next = vec2(cx + a.cos() * radius, cy + a.sin() * radius);
        draw_line(prev.x, prev.y, next.x, next.y, thick, col);
        prev = next;
    }
}

fn draw_extended_talisman_emblem(id: usize, dest: Rect, tint: Color) {
    let cx = dest.x + dest.w * 0.5;
    let cy = dest.y + dest.h * 0.5;
    let s = dest.w.min(dest.h);
    let tc = |r: u8, g: u8, b: u8| tint_mul(Color::from_rgba(r, g, b, 255), tint);
    let gold = tc(232, 184, 52);
    let gold_hi = tc(255, 232, 132);
    let jade = tc(34, 168, 102);
    let jade_dk = tc(18, 96, 62);
    let ink = tc(32, 30, 34);
    let indigo = tc(68, 72, 198);
    let cyan = tc(72, 222, 228);

    match id {
        20 => {
            // Pic du Nuage: jade mountain peaks + golden clouds
            draw_triangle(
                vec2(cx - s * 0.42, cy + s * 0.28),
                vec2(cx - s * 0.08, cy - s * 0.30),
                vec2(cx + s * 0.24, cy + s * 0.28),
                jade_dk,
            );
            draw_triangle(
                vec2(cx - s * 0.14, cy + s * 0.30),
                vec2(cx + s * 0.14, cy - s * 0.38),
                vec2(cx + s * 0.44, cy + s * 0.30),
                jade,
            );
            draw_triangle(
                vec2(cx + s * 0.04, cy - s * 0.16),
                vec2(cx + s * 0.14, cy - s * 0.38),
                vec2(cx + s * 0.24, cy - s * 0.16),
                tc(246, 248, 242),
            );
            draw_circle(cx - s * 0.22, cy + s * 0.24, s * 0.13, gold_hi);
            draw_circle(cx - s * 0.06, cy + s * 0.20, s * 0.14, tc(255, 252, 240));
            draw_circle(cx + s * 0.14, cy + s * 0.25, s * 0.13, gold_hi);
            draw_circle(cx + s * 0.28, cy + s * 0.28, s * 0.11, tc(255, 252, 240));
        }
        21 => {
            // Sagesse Impaire: golden scroll + 3 bright stars
            draw_rectangle(cx - s * 0.30, cy - s * 0.28, s * 0.60, s * 0.56, tc(246, 224, 152));
            draw_rectangle_lines(cx - s * 0.30, cy - s * 0.28, s * 0.60, s * 0.56, 2.0, tc(142, 92, 24));
            draw_rectangle(cx - s * 0.38, cy - s * 0.34, s * 0.76, s * 0.11, tc(164, 52, 42));
            draw_rectangle(cx - s * 0.38, cy + s * 0.23, s * 0.76, s * 0.11, tc(164, 52, 42));
            draw_star(cx, cy - s * 0.09, s * 0.10, s * 0.045, 5, -1.57, tc(214, 128, 16));
            draw_star(cx - s * 0.15, cy + s * 0.09, s * 0.09, s * 0.04, 5, -1.57, tc(214, 128, 16));
            draw_star(cx + s * 0.15, cy + s * 0.09, s * 0.09, s * 0.04, 5, -1.57, tc(214, 128, 16));
        }
        22 => {
            // Prisme Yin-Yang: rainbow faceted diamond + yin-yang twin dots
            draw_triangle(vec2(cx, cy - s * 0.42), vec2(cx - s * 0.36, cy), vec2(cx, cy), tc(232, 82, 138));
            draw_triangle(vec2(cx, cy - s * 0.42), vec2(cx + s * 0.36, cy), vec2(cx, cy), tc(68, 198, 232));
            draw_triangle(vec2(cx, cy + s * 0.42), vec2(cx - s * 0.36, cy), vec2(cx, cy), tc(248, 206, 62));
            draw_triangle(vec2(cx, cy + s * 0.42), vec2(cx + s * 0.36, cy), vec2(cx, cy), tc(138, 86, 224));
            draw_poly_lines(cx, cy, 4, s * 0.42, 0.0, 2.2, gold_hi);
            draw_circle(cx, cy, s * 0.16, tc(248, 246, 240));
            draw_circle(cx, cy - s * 0.07, s * 0.055, ink);
            draw_circle(cx, cy + s * 0.07, s * 0.055, gold);
        }
        23 => {
            // Encre Eternelle: dark inkstone + golden calligraphy brush
            draw_ellipse(cx, cy + s * 0.22, s * 0.36, s * 0.18, 0.0, ink);
            draw_ellipse_lines(cx, cy + s * 0.22, s * 0.36, s * 0.18, 0.0, 2.0, gold);
            draw_ellipse(cx, cy + s * 0.20, s * 0.24, s * 0.10, 0.0, tc(42, 54, 78));
            draw_line(cx - s * 0.16, cy + s * 0.16, cx + s * 0.26, cy - s * 0.36, s * 0.10, tc(128, 72, 28));
            draw_line(cx - s * 0.14, cy + s * 0.14, cx + s * 0.26, cy - s * 0.36, s * 0.04, gold);
            draw_triangle(
                vec2(cx - s * 0.22, cy + s * 0.24),
                vec2(cx - s * 0.18, cy + s * 0.06),
                vec2(cx - s * 0.06, cy + s * 0.18),
                gold_hi,
            );
        }
        24 => {
            // Fourneau d'Or: bronze-gold cauldron + roaring amber flame
            draw_triangle(
                vec2(cx - s * 0.22, cy + s * 0.02),
                vec2(cx, cy - s * 0.42),
                vec2(cx + s * 0.22, cy + s * 0.02),
                tc(238, 108, 32),
            );
            draw_triangle(
                vec2(cx - s * 0.12, cy + s * 0.04),
                vec2(cx, cy - s * 0.26),
                vec2(cx + s * 0.12, cy + s * 0.04),
                gold_hi,
            );
            draw_ellipse(cx, cy + s * 0.14, s * 0.34, s * 0.22, 0.0, tc(176, 114, 34));
            draw_ellipse_lines(cx, cy + s * 0.14, s * 0.34, s * 0.22, 0.0, 2.2, gold_hi);
            draw_rectangle(cx - s * 0.38, cy - s * 0.02, s * 0.76, s * 0.10, tc(132, 78, 22));
            draw_circle(cx - s * 0.20, cy + s * 0.34, s * 0.07, tc(112, 68, 20));
            draw_circle(cx + s * 0.20, cy + s * 0.34, s * 0.07, tc(112, 68, 20));
        }
        25 => {
            // Grimoire Arcane: open indigo book + floating golden rune
            draw_triangle(
                vec2(cx, cy + s * 0.26),
                vec2(cx - s * 0.40, cy + s * 0.10),
                vec2(cx - s * 0.34, cy - s * 0.22),
                indigo,
            );
            draw_triangle(
                vec2(cx, cy + s * 0.26),
                vec2(cx + s * 0.40, cy + s * 0.10),
                vec2(cx + s * 0.34, cy - s * 0.22),
                indigo,
            );
            draw_rectangle(cx - s * 0.30, cy - s * 0.10, s * 0.28, s * 0.28, tc(246, 242, 228));
            draw_rectangle(cx + s * 0.02, cy - s * 0.10, s * 0.28, s * 0.28, tc(238, 234, 218));
            draw_line(cx, cy - s * 0.12, cx, cy + s * 0.28, 2.5, gold);
            draw_star(cx, cy - s * 0.26, s * 0.16, s * 0.07, 4, 0.78, gold_hi);
        }
        26 => {
            // Catalyseur Runique: glowing orb + tilted golden orbit
            draw_ellipse_lines(cx, cy, s * 0.42, s * 0.16, -0.35, 2.8, gold);
            draw_circle(cx, cy, s * 0.24, indigo);
            draw_circle(cx, cy, s * 0.19, cyan);
            draw_circle(cx - s * 0.06, cy - s * 0.06, s * 0.07, tc(236, 252, 255));
            draw_arc_stroke(cx, cy, s * 0.34, 0.2, 2.4, 2.2, gold_hi);
        }
        27 => {
            // Vide Zen: calligraphic Zen Enso circle
            draw_arc_stroke(cx, cy, s * 0.30, -2.5, 2.4, s * 0.14, ink);
            draw_arc_stroke(cx, cy, s * 0.30, -2.2, 1.9, s * 0.055, gold);
            draw_circle(cx, cy, s * 0.06, gold_hi);
        }
        28 => {
            // Coeur de Jade: faceted emerald heart gem
            draw_circle(cx - s * 0.16, cy - s * 0.10, s * 0.20, jade);
            draw_circle(cx + s * 0.16, cy - s * 0.10, s * 0.20, jade);
            draw_triangle(
                vec2(cx - s * 0.35, cy - s * 0.03),
                vec2(cx + s * 0.35, cy - s * 0.03),
                vec2(cx, cy + s * 0.38),
                jade_dk,
            );
            draw_triangle(
                vec2(cx - s * 0.30, cy - s * 0.05),
                vec2(cx, cy - s * 0.10),
                vec2(cx, cy + s * 0.32),
                tc(68, 224, 146),
            );
            draw_circle(cx - s * 0.18, cy - s * 0.15, s * 0.06, tc(210, 255, 228));
            draw_circle_lines(cx - s * 0.16, cy - s * 0.10, s * 0.20, 1.6, gold);
        }
        29 => {
            // Copiste Imperial: twin golden mirrors facing each other
            draw_ellipse(cx - s * 0.18, cy, s * 0.19, s * 0.28, 0.0, tc(134, 212, 238));
            draw_ellipse_lines(cx - s * 0.18, cy, s * 0.19, s * 0.28, 0.0, 3.0, gold);
            draw_ellipse(cx + s * 0.18, cy, s * 0.19, s * 0.28, 0.0, tc(164, 232, 248));
            draw_ellipse_lines(cx + s * 0.18, cy, s * 0.19, s * 0.28, 0.0, 3.0, gold_hi);
            draw_star(cx, cy, s * 0.13, s * 0.05, 4, 0.0, gold_hi);
        }
        30 => {
            // Harmonie des Elements: 3 colored elemental orbs inside a golden triangle
            draw_triangle_lines(
                vec2(cx, cy - s * 0.36),
                vec2(cx - s * 0.36, cy + s * 0.26),
                vec2(cx + s * 0.36, cy + s * 0.26),
                2.5,
                gold_hi,
            );
            draw_circle(cx, cy - s * 0.24, s * 0.15, tc(232, 68, 72));
            draw_circle(cx - s * 0.22, cy + s * 0.16, s * 0.15, jade);
            draw_circle(cx + s * 0.22, cy + s * 0.16, s * 0.15, tc(68, 148, 236));
            draw_circle(cx, cy + s * 0.04, s * 0.09, gold_hi);
        }
        31 => {
            // Eclat de Cristal: faceted radiant diamond crystal prism
            draw_triangle(
                vec2(cx, cy - s * 0.44),
                vec2(cx - s * 0.32, cy - s * 0.06),
                vec2(cx, cy + s * 0.02),
                tc(156, 244, 255),
            );
            draw_triangle(
                vec2(cx, cy - s * 0.44),
                vec2(cx + s * 0.32, cy - s * 0.06),
                vec2(cx, cy + s * 0.02),
                cyan,
            );
            draw_triangle(
                vec2(cx - s * 0.32, cy - s * 0.06),
                vec2(cx, cy + s * 0.42),
                vec2(cx, cy + s * 0.02),
                tc(56, 152, 224),
            );
            draw_triangle(
                vec2(cx + s * 0.32, cy - s * 0.06),
                vec2(cx, cy + s * 0.42),
                vec2(cx, cy + s * 0.02),
                indigo,
            );
            draw_poly_lines(cx, cy - s * 0.01, 4, s * 0.36, 0.0, 2.0, gold_hi);
            draw_star(cx - s * 0.26, cy - s * 0.26, s * 0.11, s * 0.04, 4, 0.0, gold_hi);
        }
        32 => {
            // Horloge Celeste: celestial astrolabe clock face with golden hands
            draw_circle(cx, cy, s * 0.36, tc(24, 34, 62));
            draw_circle_lines(cx, cy, s * 0.36, 3.0, gold);
            draw_circle_lines(cx, cy, s * 0.26, 1.5, cyan);
            for i in 0..8 {
                let a = i as f32 * std::f32::consts::FRAC_PI_4;
                draw_circle(cx + a.cos() * s * 0.31, cy + a.sin() * s * 0.31, 2.2, gold_hi);
            }
            draw_line(cx, cy, cx, cy - s * 0.24, 3.0, gold_hi);
            draw_line(cx, cy, cx + s * 0.18, cy + s * 0.08, 2.6, cyan);
            draw_circle(cx, cy, s * 0.055, gold_hi);
        }
        _ => {
            // 33 Miroir Imperial: ornate octagonal golden mirror with violet-gold core star
            draw_poly(cx, cy, 8, s * 0.38, 22.5, gold);
            draw_poly(cx, cy, 8, s * 0.28, 22.5, tc(56, 32, 92));
            draw_poly_lines(cx, cy, 8, s * 0.38, 22.5, 2.2, gold_hi);
            draw_star(cx, cy, s * 0.24, s * 0.09, 8, 0.0, tc(242, 168, 255));
            draw_star(cx, cy, s * 0.12, s * 0.05, 4, 0.78, gold_hi);
        }
    }
}

fn draw_extended_seal_emblem(id: usize, dest: Rect, tint: Color) {
    let cx = dest.x + dest.w * 0.5;
    let cy = dest.y + dest.h * 0.5;
    let r = dest.w.min(dest.h) * 0.44;
    let vermilion = tint_mul(Color::from_rgba(196, 42, 42, 255), tint);
    let dark_red = tint_mul(Color::from_rgba(128, 22, 26, 255), tint);
    let gold = tint_mul(Color::from_rgba(255, 220, 108, 255), tint);
    let ivory = tint_mul(Color::from_rgba(252, 240, 218, 255), tint);

    // Round Japanese hanko medallion base
    draw_circle(cx, cy, r, vermilion);
    draw_circle_lines(cx, cy, r, 2.8, gold);
    draw_circle_lines(cx, cy, r * 0.80, 1.4, dark_red);

    match id {
        8 => {
            // Sceau des Arcanes: 6-point star + scroll bar
            draw_star(cx, cy - r * 0.06, r * 0.46, r * 0.20, 6, -1.57, gold);
            draw_rectangle(cx - r * 0.42, cy + r * 0.34, r * 0.84, r * 0.14, ivory);
        }
        9 => {
            // Sceau du Vortex: golden swirling spiral
            draw_arc_stroke(cx, cy, r * 0.56, 0.0, 4.4, 3.0, gold);
            draw_arc_stroke(cx, cy, r * 0.32, 2.1, 6.2, 2.6, ivory);
            draw_circle(cx, cy, r * 0.13, gold);
        }
        10 => {
            // Sceau d'Eternite: golden infinity knot
            draw_circle_lines(cx - r * 0.28, cy, r * 0.28, 3.2, gold);
            draw_circle_lines(cx + r * 0.28, cy, r * 0.28, 3.2, gold);
            draw_circle(cx, cy, r * 0.12, ivory);
        }
        11 => {
            // Sceau de la Forge: golden anvil + spark
            draw_rectangle(cx - r * 0.46, cy + r * 0.10, r * 0.92, r * 0.20, gold);
            draw_rectangle(cx - r * 0.26, cy + r * 0.30, r * 0.52, r * 0.22, ivory);
            draw_star(cx, cy - r * 0.26, r * 0.34, r * 0.12, 4, 0.78, gold);
        }
        12 => {
            // Sceau de Resonance: concentric twin golden sound-wave rings + chime
            draw_circle_lines(cx, cy, r * 0.62, 2.4, gold);
            draw_circle_lines(cx, cy, r * 0.40, 2.2, ivory);
            draw_circle(cx, cy, r * 0.18, gold);
        }
        _ => {
            // 13 Sceau de l'Aurore: rising golden sun rays above horizon bar
            draw_circle(cx, cy + r * 0.04, r * 0.32, gold);
            for i in 0..5 {
                let a = -std::f32::consts::PI + (i as f32 + 1.0) * (std::f32::consts::PI / 6.0);
                draw_line(
                    cx + a.cos() * r * 0.40,
                    cy + r * 0.04 + a.sin() * r * 0.40,
                    cx + a.cos() * r * 0.68,
                    cy + r * 0.04 + a.sin() * r * 0.68,
                    2.6,
                    ivory,
                );
            }
            draw_rectangle(cx - r * 0.58, cy + r * 0.18, r * 1.16, r * 0.18, dark_red);
            draw_line(cx - r * 0.56, cy + r * 0.18, cx + r * 0.56, cy + r * 0.18, 2.2, gold);
        }
    }
}

fn draw_spell_vector_emblem(id: usize, dest: Rect, tint: Color) {
    let cx = dest.x + dest.w * 0.5;
    let cy = dest.y + dest.h * 0.5;
    let s = dest.w.min(dest.h);
    let tc = |r: u8, g: u8, b: u8| tint_mul(Color::from_rgba(r, g, b, 255), tint);
    let gold = tc(246, 198, 48);
    let gold_hi = tc(255, 238, 152);
    let jade = tc(42, 202, 122);
    let indigo = tc(76, 72, 212);
    let cyan = tc(72, 232, 240);
    let crimson = tc(214, 46, 56);

    match id {
        0 => {
            // Touche d'Or: gilded tile + golden brush
            draw_rectangle(cx - s * 0.30, cy - s * 0.16, s * 0.44, s * 0.50, tc(252, 212, 68));
            draw_rectangle_lines(cx - s * 0.30, cy - s * 0.16, s * 0.44, s * 0.50, 2.2, tc(142, 86, 16));
            draw_line(cx + s * 0.04, cy + s * 0.04, cx + s * 0.36, cy - s * 0.36, s * 0.11, tc(138, 76, 28));
            draw_star(cx - s * 0.12, cy - s * 0.24, s * 0.14, s * 0.05, 4, 0.0, gold_hi);
            draw_star(cx + s * 0.24, cy + s * 0.20, s * 0.10, s * 0.04, 4, 0.4, gold_hi);
        }
        1 => {
            // Souffle de Jade: emerald lotus + wind swirl
            draw_ellipse(cx, cy - s * 0.04, s * 0.15, s * 0.28, 0.0, jade);
            draw_ellipse(cx - s * 0.18, cy + s * 0.04, s * 0.14, s * 0.24, -0.55, tc(72, 226, 148));
            draw_ellipse(cx + s * 0.18, cy + s * 0.04, s * 0.14, s * 0.24, 0.55, tc(72, 226, 148));
            draw_arc_stroke(cx, cy + s * 0.02, s * 0.38, 0.3, 3.0, 2.6, tc(138, 248, 206));
        }
        2 => {
            // Masque Arcane: purple-gold jester mask
            draw_triangle(vec2(cx - s * 0.26, cy - s * 0.04), vec2(cx - s * 0.40, cy - s * 0.36), vec2(cx - s * 0.04, cy - s * 0.18), indigo);
            draw_triangle(vec2(cx + s * 0.26, cy - s * 0.04), vec2(cx + s * 0.40, cy - s * 0.36), vec2(cx + s * 0.04, cy - s * 0.18), tc(176, 68, 226));
            draw_circle(cx - s * 0.40, cy - s * 0.36, s * 0.07, gold_hi);
            draw_circle(cx + s * 0.40, cy - s * 0.36, s * 0.07, gold_hi);
            draw_ellipse(cx, cy + s * 0.08, s * 0.28, s * 0.26, 0.0, tc(246, 238, 255));
            draw_ellipse_lines(cx, cy + s * 0.08, s * 0.28, s * 0.26, 0.0, 2.2, gold);
            draw_circle(cx - s * 0.10, cy + s * 0.04, s * 0.06, indigo);
            draw_circle(cx + s * 0.10, cy + s * 0.04, s * 0.06, tc(176, 68, 226));
            draw_arc_stroke(cx, cy + s * 0.12, s * 0.12, 0.3, 2.8, 2.4, crimson);
        }
        3 => {
            // Foudre Celere: sharp golden lightning bolt
            draw_triangle(
                vec2(cx - s * 0.06, cy - s * 0.42),
                vec2(cx + s * 0.22, cy - s * 0.42),
                vec2(cx - s * 0.22, cy + s * 0.04),
                gold,
            );
            draw_triangle(
                vec2(cx - s * 0.22, cy + s * 0.04),
                vec2(cx + s * 0.10, cy - s * 0.02),
                vec2(cx - s * 0.04, cy + s * 0.08),
                gold_hi,
            );
            draw_triangle(
                vec2(cx - s * 0.06, cy - s * 0.02),
                vec2(cx + s * 0.24, cy - s * 0.04),
                vec2(cx - s * 0.18, cy + s * 0.42),
                gold_hi,
            );
        }
        4 => {
            // Pluie de Pieces: 3 overlapping antique coins
            for (ox, oy) in [(-0.18f32, 0.14f32), (0.18, 0.10), (0.0, -0.18)] {
                let x = cx + ox * s;
                let y = cy + oy * s;
                let r = s * 0.21;
                draw_circle(x, y, r, gold);
                draw_circle_lines(x, y, r, 2.0, tc(148, 92, 16));
                draw_rectangle(x - r * 0.28, y - r * 0.28, r * 0.56, r * 0.56, tc(88, 56, 12));
            }
        }
        5 => {
            // Tempo Infini: ascending cyan-gold wind chevrons
            for (i, col) in [(0, gold), (1, cyan), (2, gold_hi)] {
                let y = cy + (1 - i as i32) as f32 * s * 0.22;
                draw_line(cx - s * 0.30, y + s * 0.12, cx, y - s * 0.14, 4.0, col);
                draw_line(cx, y - s * 0.14, cx + s * 0.30, y + s * 0.12, 4.0, col);
            }
        }
        6 => {
            // Eclipse Rouge: fiery crimson corona + dark moon
            draw_circle(cx, cy, s * 0.38, crimson);
            draw_circle(cx, cy, s * 0.31, gold);
            draw_circle(cx + s * 0.03, cy, s * 0.25, tc(28, 12, 22));
            draw_star(cx - s * 0.24, cy - s * 0.20, s * 0.12, s * 0.04, 4, 0.0, gold_hi);
        }
        7 => {
            // Alignement Zen: gold-rimmed emerald & ivory yin-yang mirror
            draw_circle(cx, cy, s * 0.36, tc(248, 246, 236));
            draw_arc_stroke(cx, cy, s * 0.18, -1.57, 1.57, s * 0.36, jade);
            draw_circle(cx, cy - s * 0.18, s * 0.18, tc(248, 246, 236));
            draw_circle(cx, cy + s * 0.18, s * 0.18, jade);
            draw_circle(cx, cy - s * 0.18, s * 0.06, jade);
            draw_circle(cx, cy + s * 0.18, s * 0.06, tc(248, 246, 236));
            draw_circle_lines(cx, cy, s * 0.36, 3.0, gold);
        }
        8 => {
            // Brise-Boss: cracked crimson seal split by golden slash
            draw_poly(cx, cy, 8, s * 0.36, 22.0, crimson);
            draw_poly_lines(cx, cy, 8, s * 0.36, 22.0, 2.5, gold);
            draw_line(cx - s * 0.36, cy + s * 0.32, cx + s * 0.36, cy - s * 0.32, 5.5, gold_hi);
            draw_star(cx, cy, s * 0.18, s * 0.07, 4, 0.78, tc(255, 250, 228));
        }
        9 => {
            // Forge Astrale: indigo-gold anvil + hammer + starry sparks
            draw_rectangle(cx - s * 0.34, cy + s * 0.08, s * 0.68, s * 0.18, indigo);
            draw_rectangle(cx - s * 0.20, cy + s * 0.26, s * 0.40, s * 0.14, tc(52, 48, 138));
            draw_rectangle_lines(cx - s * 0.34, cy + s * 0.08, s * 0.68, s * 0.18, 1.8, gold);
            draw_line(cx - s * 0.18, cy - s * 0.04, cx + s * 0.20, cy - s * 0.34, 4.0, tc(142, 86, 32));
            draw_rectangle(cx - s * 0.26, cy - s * 0.30, s * 0.26, s * 0.15, gold);
            draw_star(cx - s * 0.06, cy - s * 0.02, s * 0.16, s * 0.06, 5, -0.3, gold_hi);
        }
        10 => {
            // Onde de Choc: twin cyan-gold shockwave rings + double sparks
            draw_circle_lines(cx, cy, s * 0.38, 2.8, cyan);
            draw_circle_lines(cx, cy, s * 0.22, 2.4, gold_hi);
            draw_line(cx - s * 0.30, cy - s * 0.18, cx - s * 0.04, cy + s * 0.02, 3.0, gold);
            draw_line(cx + s * 0.30, cy + s * 0.18, cx + s * 0.04, cy - s * 0.02, 3.0, gold);
            draw_star(cx, cy, s * 0.15, s * 0.06, 4, 0.0, gold_hi);
        }
        _ => {
            // 11 Voeu Imperial: radiant 8-point imperial star + twin golden crescents
            draw_arc_stroke(cx, cy, s * 0.38, -2.4, -0.7, 3.2, gold);
            draw_arc_stroke(cx, cy, s * 0.38, 0.7, 2.4, 3.2, gold);
            draw_star(cx, cy, s * 0.32, s * 0.13, 8, 0.0, tc(255, 198, 72));
            draw_star(cx, cy, s * 0.16, s * 0.07, 4, 0.78, tc(255, 250, 220));
        }
    }
}

fn draw_imperial_crest(dest: Rect, tint: Color) {
    let cx = dest.x + dest.w * 0.5;
    let cy = dest.y + dest.h * 0.5;
    let r = dest.w.min(dest.h) * 0.44;
    let gold = tint_mul(Color::from_rgba(246, 198, 56, 255), tint);
    let gold_hi = tint_mul(Color::from_rgba(255, 236, 138, 255), tint);
    let jade = tint_mul(Color::from_rgba(32, 148, 92, 255), tint);
    draw_star(cx, cy, r * 1.05, r * 0.72, 12, 0.0, gold);
    draw_circle(cx, cy, r * 0.68, jade);
    draw_circle_lines(cx, cy, r * 0.68, 3.0, gold_hi);
    draw_star(cx, cy, r * 0.46, r * 0.20, 5, -1.57, gold_hi);
}
