use macroquad::prelude::*;
use crate::tiles::{
    draw_power_tile_25d, draw_spell_tile_25d, draw_tile_25d, DragonKind, Suit, TileAssets,
    TileKind, TileMaterial, VisualSettings, WindDir,
};

/// Wraps `text` into lines that fit within `max_w` pixels at `font_size`.
pub fn wrap_text(text: &str, max_w: f32, font_size: f32) -> Vec<String> {
    let max_w = max_w.max(24.0);
    let mut lines = Vec::new();
    for para in text.split('\n') {
        let mut current = String::new();
        for word in para.split_whitespace() {
            let candidate = if current.is_empty() {
                word.to_string()
            } else {
                format!("{current} {word}")
            };
            let dims = measure_text(&candidate, None, font_size as u16, 1.0);
            if dims.width <= max_w || current.is_empty() {
                current = candidate;
            } else {
                lines.push(current);
                current = word.to_string();
            }
        }
        if !current.is_empty() {
            lines.push(current);
        }
    }
    if lines.is_empty() {
        lines.push(String::new());
    }
    lines
}

/// Draws left-aligned wrapped text and returns the Y baseline below the last line.
pub fn draw_wrapped_text(
    text: &str,
    x: f32,
    y: f32,
    max_w: f32,
    font_size: f32,
    line_h: f32,
    color: Color,
) -> f32 {
    let lines = wrap_text(text, max_w, font_size);
    let mut cy = y;
    for line in lines {
        draw_text(&line, x, cy, font_size, color);
        cy += line_h;
    }
    cy
}

/// Draws horizontally centered wrapped text around `cx` and returns the Y baseline below the last line.
pub fn draw_centered_wrapped_text(
    text: &str,
    cx: f32,
    y: f32,
    max_w: f32,
    font_size: f32,
    line_h: f32,
    color: Color,
) -> f32 {
    let lines = wrap_text(text, max_w, font_size);
    let mut cy = y;
    for line in lines {
        let dims = measure_text(&line, None, font_size as u16, 1.0);
        draw_text(&line, cx - dims.width * 0.5, cy, font_size, color);
        cy += line_h;
    }
    cy
}

/// Draws a crisp floating tooltip clamped inside the viewport bounds.
pub fn draw_tooltip(
    anchor_x: f32,
    anchor_y: f32,
    title: &str,
    subtitle: &str,
    body: &str,
    accent: Color,
) {
    let sw = screen_width();
    let sh = screen_height();
    let narrow = sw < 540.0;
    let body_fs = if narrow { 17.0 } else { 20.0 };
    let title_fs = if narrow { 20.0 } else { 24.0 };
    let sub_fs = if narrow { 15.0 } else { 18.0 };
    let max_text_w = (sw - 48.0).clamp(210.0, 420.0);
    let body_lines = wrap_text(body, max_text_w, body_fs);
    let title_lines = wrap_text(title, max_text_w, title_fs);

    let box_w = max_text_w + 32.0;
    let box_h = 26.0
        + title_lines.len() as f32 * (title_fs + 4.0)
        + if subtitle.is_empty() { 0.0 } else { sub_fs + 6.0 }
        + body_lines.len() as f32 * (body_fs + 5.0)
        + 14.0;

    let margin = 10.0;
    let mut bx = anchor_x - box_w * 0.5;
    let mut by = anchor_y + 12.0;
    if bx < margin {
        bx = margin;
    }
    if bx + box_w > sw - margin {
        bx = sw - margin - box_w;
    }
    if by + box_h > sh - margin {
        by = (anchor_y - box_h - 12.0).max(margin);
    }

    draw_rectangle(
        bx + 4.0,
        by + 5.0,
        box_w,
        box_h,
        Color::from_rgba(2, 6, 5, 175),
    );
    draw_rectangle(bx, by, box_w, box_h, Color::from_rgba(16, 34, 26, 250));
    draw_rectangle(bx, by, box_w, 6.0, accent);
    draw_rectangle_lines(bx, by, box_w, box_h, 2.0, Color::from_rgba(232, 198, 92, 240));

    let mut cy = by + title_fs + 8.0;
    for line in title_lines {
        draw_text(&line, bx + 16.0, cy, title_fs, Color::from_rgba(255, 232, 134, 255));
        cy += title_fs + 4.0;
    }
    if !subtitle.is_empty() {
        draw_text(
            subtitle,
            bx + 16.0,
            cy - 2.0,
            sub_fs,
            Color::from_rgba(196, 214, 202, 225),
        );
        cy += sub_fs + 6.0;
    }
    for line in body_lines {
        draw_text(&line, bx + 16.0, cy, body_fs, Color::from_rgba(240, 246, 240, 245));
        cy += body_fs + 5.0;
    }
}

pub struct Button {
    pub rect: Rect,
    pub label: String,
    pub bg: Color,
    pub hover_bg: Color,
    pub text_col: Color,
    pub enabled: bool,
}

impl Button {
    pub fn new(rect: Rect, label: impl Into<String>, bg: Color) -> Self {
        let hover_bg = Color::new(
            (bg.r + 0.10).min(1.0),
            (bg.g + 0.10).min(1.0),
            (bg.b + 0.10).min(1.0),
            bg.a,
        );
        Self {
            rect,
            label: label.into(),
            bg,
            hover_bg,
            text_col: Color::from_rgba(248, 245, 234, 255),
            enabled: true,
        }
    }

    pub fn is_hovered(&self) -> bool {
        if !self.enabled {
            return false;
        }
        let (mx, my) = mouse_position();
        self.rect.contains(Vec2::new(mx, my))
    }

    pub fn draw_and_check(&self) -> bool {
        let hovered = self.is_hovered();
        let pressed = hovered && is_mouse_button_pressed(MouseButton::Left);

        let fill = if !self.enabled {
            Color::from_rgba(62, 70, 66, 200)
        } else if hovered {
            self.hover_bg
        } else {
            self.bg
        };

        draw_rectangle(
            self.rect.x + 2.0,
            self.rect.y + 3.0,
            self.rect.w,
            self.rect.h,
            Color::from_rgba(6, 12, 10, 120),
        );
        draw_rectangle(self.rect.x, self.rect.y, self.rect.w, self.rect.h, fill);

        let border = if !self.enabled {
            Color::from_rgba(95, 105, 100, 180)
        } else if hovered {
            Color::from_rgba(255, 214, 92, 255)
        } else {
            Color::from_rgba(210, 196, 154, 180)
        };
        draw_rectangle_lines(
            self.rect.x,
            self.rect.y,
            self.rect.w,
            self.rect.h,
            2.5,
            border,
        );

        let mut fs = (self.rect.h * 0.54).clamp(18.0, 30.0);
        while fs > 11.0
            && measure_text(&self.label, None, fs as u16, 1.0).width > self.rect.w - 8.0
        {
            fs -= 1.0;
        }
        let dims = measure_text(&self.label, None, fs as u16, 1.0);
        let tx = self.rect.x + (self.rect.w - dims.width) * 0.5;
        let ty = self.rect.y + (self.rect.h + dims.height * 0.65) * 0.5;
        let tcol = if self.enabled {
            self.text_col
        } else {
            Color::from_rgba(155, 160, 155, 200)
        };
        draw_text(&self.label, tx, ty, fs, tcol);

        pressed
    }
}

#[derive(Clone, Debug)]
pub struct FloatingText {
    pub text: String,
    pub x: f32,
    pub y: f32,
    pub vy: f32,
    pub life: f32,
    pub max_life: f32,
    pub color: Color,
    pub font_size: f32,
}

impl FloatingText {
    pub fn new(text: impl Into<String>, x: f32, y: f32, color: Color, font_size: f32) -> Self {
        Self {
            text: text.into(),
            x,
            y,
            vy: -56.0,
            life: 1.2,
            max_life: 1.2,
            color,
            font_size,
        }
    }

    pub fn update_and_draw(items: &mut Vec<FloatingText>, dt: f32) {
        items.retain_mut(|ft| {
            ft.life -= dt;
            ft.y += ft.vy * dt;
            ft.vy *= 0.96;
            if ft.life <= 0.0 {
                return false;
            }
            let progress = 1.0 - (ft.life / ft.max_life);
            let alpha = (ft.life / ft.max_life).clamp(0.0, 1.0);
            let pop_scale = if progress < 0.18 {
                1.0 + (1.0 - progress / 0.18) * 0.28
            } else {
                1.0
            };
            let fs = ft.font_size * pop_scale;
            let col = Color::new(ft.color.r, ft.color.g, ft.color.b, alpha);
            let shadow = Color::new(0.03, 0.05, 0.04, alpha * 0.9);
            let dims = measure_text(&ft.text, None, fs as u16, 1.0);
            let tx = ft.x - dims.width * 0.5;
            draw_text(&ft.text, tx + 2.0, ft.y + 2.0, fs, shadow);
            draw_text(&ft.text, tx, ft.y, fs, col);
            true
        });
    }
}

/// Visual burst particles (golden sparks, jade petals) on tile removal and level clears.
#[derive(Clone, Debug)]
pub struct Particle {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub size: f32,
    pub life: f32,
    pub max_life: f32,
    pub color: Color,
}

impl Particle {
    pub fn spawn_burst(
        list: &mut Vec<Particle>,
        cx: f32,
        cy: f32,
        count: usize,
        base_col: Color,
        speed_scale: f32,
    ) {
        let mut seed = ((cx as u32).wrapping_mul(73856093))
            ^ ((cy as u32).wrapping_mul(19349663))
            ^ ((get_time() * 10000.0) as u32);
        let mut next_f = || -> f32 {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            ((seed >> 8) as f32) / ((1u32 << 24) as f32)
        };

        for i in 0..count {
            let angle =
                (i as f32 / count as f32) * std::f32::consts::TAU + (next_f() - 0.5) * 0.45;
            let speed = (65.0 + next_f() * 165.0) * speed_scale;
            let life = 0.45 + next_f() * 0.50;
            let col = if i % 3 == 0 {
                Color::from_rgba(255, 224, 110, 255)
            } else {
                base_col
            };
            list.push(Particle {
                x: cx + (next_f() - 0.5) * 14.0,
                y: cy + (next_f() - 0.5) * 14.0,
                vx: angle.cos() * speed,
                vy: angle.sin() * speed - 38.0,
                size: 3.5 + next_f() * 5.0,
                life,
                max_life: life,
                color: col,
            });
        }
    }

    pub fn update_and_draw(list: &mut Vec<Particle>, dt: f32) {
        list.retain_mut(|p| {
            p.life -= dt;
            if p.life <= 0.0 {
                return false;
            }
            p.x += p.vx * dt;
            p.y += p.vy * dt;
            p.vy += 240.0 * dt;
            p.vx *= 0.97;
            let alpha = (p.life / p.max_life).clamp(0.0, 1.0);
            let sz = p.size * (0.4 + 0.6 * alpha);
            let c = Color::new(p.color.r, p.color.g, p.color.b, alpha);
            draw_poly(p.x, p.y, 4, sz, (p.life * 6.0).to_degrees(), c);
            true
        });
    }
}

/// Curved-arc glowing coins and score orbs flying into the HUD counters.
#[derive(Clone, Debug)]
pub struct FlyingToken {
    pub start_x: f32,
    pub start_y: f32,
    pub target_x: f32,
    pub target_y: f32,
    pub arc_height: f32,
    pub progress: f32,
    pub duration: f32,
    pub color: Color,
    pub is_coin: bool,
}

impl FlyingToken {
    pub fn spawn_score_orbs(
        list: &mut Vec<FlyingToken>,
        sx: f32,
        sy: f32,
        tx: f32,
        ty: f32,
        count: usize,
        color: Color,
    ) {
        let n = count.clamp(1, 14);
        for i in 0..n {
            let spread = (i as f32 - (n as f32 - 1.0) * 0.5) * 18.0;
            list.push(FlyingToken {
                start_x: sx + spread * 0.5,
                start_y: sy,
                target_x: tx,
                target_y: ty,
                arc_height: 55.0 + spread.abs() * 0.8 + (i % 3) as f32 * 22.0,
                progress: -(i as f32 * 0.045),
                duration: 0.52 + (i % 3) as f32 * 0.06,
                color,
                is_coin: false,
            });
        }
    }

    pub fn spawn_coins(
        list: &mut Vec<FlyingToken>,
        sx: f32,
        sy: f32,
        tx: f32,
        ty: f32,
        count: usize,
    ) {
        let n = count.clamp(1, 10);
        for i in 0..n {
            let spread = (i as f32 - (n as f32 - 1.0) * 0.5) * 24.0;
            list.push(FlyingToken {
                start_x: sx + spread * 0.4,
                start_y: sy,
                target_x: tx,
                target_y: ty,
                arc_height: 75.0 + (i % 2) as f32 * 30.0,
                progress: -(i as f32 * 0.065),
                duration: 0.62 + (i % 2) as f32 * 0.08,
                color: Color::from_rgba(255, 212, 48, 255),
                is_coin: true,
            });
        }
    }

    pub fn update_and_draw(list: &mut Vec<FlyingToken>, dt: f32) {
        list.retain_mut(|tk| {
            tk.progress += dt / tk.duration;
            if tk.progress < 0.0 {
                return true;
            }
            if tk.progress >= 1.0 {
                return false;
            }
            let t = tk.progress;
            let eased = t * t * (3.0 - 2.0 * t);
            let x = tk.start_x + (tk.target_x - tk.start_x) * eased;
            let y = tk.start_y + (tk.target_y - tk.start_y) * eased
                - (t * std::f32::consts::PI).sin() * tk.arc_height;

            if tk.is_coin {
                draw_circle(x + 1.5, y + 2.0, 9.5, Color::from_rgba(12, 8, 2, 130));
                draw_circle(x, y, 9.5, Color::from_rgba(252, 206, 42, 255));
                draw_circle_lines(x, y, 9.5, 2.0, Color::from_rgba(164, 102, 14, 255));
                draw_text("P", x - 4.0, y + 4.5, 13.0, Color::from_rgba(120, 68, 8, 255));
            } else {
                draw_circle(x, y, 10.5, Color::new(tk.color.r, tk.color.g, tk.color.b, 0.28));
                draw_circle(x, y, 5.5, tk.color);
                draw_circle(x, y, 2.5, WHITE);
            }
            true
        });
    }
}

/// Expanding golden resonance ring synchronized with the temple gong or big combos.
#[derive(Clone, Debug)]
pub struct Shockwave {
    pub x: f32,
    pub y: f32,
    pub radius: f32,
    pub max_radius: f32,
    pub life: f32,
    pub max_life: f32,
    pub color: Color,
}

impl Shockwave {
    pub fn new(x: f32, y: f32, max_radius: f32, color: Color) -> Self {
        Self {
            x,
            y,
            radius: 16.0,
            max_radius,
            life: 0.85,
            max_life: 0.85,
            color,
        }
    }

    pub fn update_and_draw(waves: &mut Vec<Shockwave>, dt: f32) {
        waves.retain_mut(|w| {
            w.life -= dt;
            if w.life <= 0.0 {
                return false;
            }
            let t = 1.0 - (w.life / w.max_life);
            let eased = 1.0 - (1.0 - t).powi(3);
            w.radius = 16.0 + eased * w.max_radius;
            let alpha = (w.life / w.max_life).clamp(0.0, 1.0) * 0.75;
            let c = Color::new(w.color.r, w.color.g, w.color.b, alpha);
            draw_circle_lines(w.x, w.y, w.radius, 4.5 * (1.0 - t * 0.6), c);
            true
        });
    }
}

/// Formats seconds as `MM:SS`, or `--:--` when no record exists yet (`0`).
pub fn format_duration(secs: u32) -> String {
    if secs == 0 {
        return "--:--".to_string();
    }
    let m = secs / 60;
    let s = secs % 60;
    format!("{m:02}:{s:02}")
}

/// Formats a score concisely for compact badges (`4250`, `12.4k`, `1.2M`).
pub fn format_compact_score(score: i64) -> String {
    if score >= 1_000_000 {
        format!("{:.1}M", score as f64 / 1_000_000.0)
    } else if score >= 10_000 {
        format!("{:.1}k", score as f64 / 1_000.0)
    } else {
        format!("{score}")
    }
}

/// Draws a crisp 5-point vector star centered at `(cx, cy)` without relying on font glyphs.
pub fn draw_star_5(cx: f32, cy: f32, outer_r: f32, inner_r: f32, color: Color) {
    let center = Vec2::new(cx, cy);
    let mut pts = [Vec2::ZERO; 10];
    for i in 0..10 {
        let angle = -std::f32::consts::FRAC_PI_2 + i as f32 * (std::f32::consts::PI / 5.0);
        let r = if i % 2 == 0 { outer_r } else { inner_r };
        pts[i] = Vec2::new(cx + angle.cos() * r, cy + angle.sin() * r);
    }
    for i in 0..10 {
        let next = (i + 1) % 10;
        draw_triangle(center, pts[i], pts[next], color);
    }
}

/// Rarity classification for Talismans, Rule Seals, and Special Tiles.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CardRarity {
    Commun,
    Rare,
    Epique,
    Legendaire,
}

impl CardRarity {
    pub fn label(self) -> &'static str {
        match self {
            CardRarity::Commun => "Commun",
            CardRarity::Rare => "Rare",
            CardRarity::Epique => "Epique",
            CardRarity::Legendaire => "Legendaire",
        }
    }

    pub fn short_tag(self) -> &'static str {
        match self {
            CardRarity::Commun => "C",
            CardRarity::Rare => "R",
            CardRarity::Epique => "E",
            CardRarity::Legendaire => "L",
        }
    }

    pub fn color(self) -> Color {
        match self {
            CardRarity::Commun => Color::from_rgba(154, 174, 162, 255),
            CardRarity::Rare => Color::from_rgba(72, 162, 242, 255),
            CardRarity::Epique => Color::from_rgba(188, 92, 242, 255),
            CardRarity::Legendaire => Color::from_rgba(255, 198, 52, 255),
        }
    }

    pub fn base_price(self) -> i32 {
        match self {
            CardRarity::Commun => 4,
            CardRarity::Rare => 6,
            CardRarity::Epique => 8,
            CardRarity::Legendaire => 11,
        }
    }
}

/// Functional category classification for Talismans.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TalismanCategory {
    Famille,
    Combo,
    Joker,
    Economie,
    Vitesse,
    Arcane,
    Legendaire,
}

impl TalismanCategory {
    pub fn label(self) -> &'static str {
        match self {
            TalismanCategory::Famille => "Famille",
            TalismanCategory::Combo => "Combo",
            TalismanCategory::Joker => "Joker",
            TalismanCategory::Economie => "Economie",
            TalismanCategory::Vitesse => "Vitesse",
            TalismanCategory::Arcane => "Arcane",
            TalismanCategory::Legendaire => "Legendaire",
        }
    }

    pub fn color(self) -> Color {
        match self {
            TalismanCategory::Famille => Color::from_rgba(52, 178, 108, 255),
            TalismanCategory::Combo => Color::from_rgba(72, 158, 232, 255),
            TalismanCategory::Joker => Color::from_rgba(176, 86, 224, 255),
            TalismanCategory::Economie => Color::from_rgba(232, 182, 46, 255),
            TalismanCategory::Vitesse => Color::from_rgba(44, 196, 188, 255),
            TalismanCategory::Arcane => Color::from_rgba(128, 136, 248, 255),
            TalismanCategory::Legendaire => Color::from_rgba(248, 108, 88, 255),
        }
    }
}

/// Visual icon displayed inside the ceremonial Unlock Recap modal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnlockVisual {
    Talisman(TalismanKind),
    Seal(RuleSealKind),
    Spell(SpellKind),
    Effect(ScoreEffectTier),
    Crest,
}

/// 6 unlockable visual & audio climax tiers triggered on high-scoring moves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScoreEffectTier {
    EtincelleBambou,
    FlammeOr,
    TonnerreJade,
    FureurDragon,
    SupernovaCeleste,
    EclipseCosmique,
}

impl ScoreEffectTier {
    pub fn all() -> [ScoreEffectTier; 6] {
        [
            ScoreEffectTier::EtincelleBambou,
            ScoreEffectTier::FlammeOr,
            ScoreEffectTier::TonnerreJade,
            ScoreEffectTier::FureurDragon,
            ScoreEffectTier::SupernovaCeleste,
            ScoreEffectTier::EclipseCosmique,
        ]
    }

    pub fn index(self) -> usize {
        match self {
            ScoreEffectTier::EtincelleBambou => 0,
            ScoreEffectTier::FlammeOr => 1,
            ScoreEffectTier::TonnerreJade => 2,
            ScoreEffectTier::FureurDragon => 3,
            ScoreEffectTier::SupernovaCeleste => 4,
            ScoreEffectTier::EclipseCosmique => 5,
        }
    }

    pub fn threshold(self) -> i64 {
        match self {
            ScoreEffectTier::EtincelleBambou => 150,
            ScoreEffectTier::FlammeOr => 400,
            ScoreEffectTier::TonnerreJade => 1_000,
            ScoreEffectTier::FureurDragon => 2_500,
            ScoreEffectTier::SupernovaCeleste => 6_000,
            ScoreEffectTier::EclipseCosmique => 15_000,
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            ScoreEffectTier::EtincelleBambou => "Etincelle Bambou",
            ScoreEffectTier::FlammeOr => "Flamme d'Or",
            ScoreEffectTier::TonnerreJade => "Tonnerre de Jade",
            ScoreEffectTier::FureurDragon => "Fureur du Dragon",
            ScoreEffectTier::SupernovaCeleste => "Supernova Celeste",
            ScoreEffectTier::EclipseCosmique => "Eclipse Cosmique",
        }
    }

    pub fn impact_banner(self) -> &'static str {
        match self {
            ScoreEffectTier::EtincelleBambou => "JOLI COUP !",
            ScoreEffectTier::FlammeOr => "GROS COUP !",
            ScoreEffectTier::TonnerreJade => "TONNERRE !",
            ScoreEffectTier::FureurDragon => "FUREUR !",
            ScoreEffectTier::SupernovaCeleste => "SUPERNOVA !",
            ScoreEffectTier::EclipseCosmique => "ECLIPSE DIVINE !",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            ScoreEffectTier::EtincelleBambou => "Onde emeraude et double clochette bambou des 150 pts.",
            ScoreEffectTier::FlammeOr => "Gerbe de flammes dorees et cloche en bronze des 400 pts.",
            ScoreEffectTier::TonnerreJade => "Eclairs de jade, tambour taiko et onde double des 1 000 pts.",
            ScoreEffectTier::FureurDragon => "Arpege guzheng, braises pourpres et cadre dragon des 2 500 pts.",
            ScoreEffectTier::SupernovaCeleste => "Rayons prismatiques et choeur cristallin des 6 000 pts.",
            ScoreEffectTier::EclipseCosmique => "Mandala cosmique, gong imperial et cascade stellaire des 15 000 pts.",
        }
    }

    pub fn sfx_description(self) -> &'static str {
        match self {
            ScoreEffectTier::EtincelleBambou => "Son : Double clochette bambou cristalline",
            ScoreEffectTier::FlammeOr => "Son : Cloche en bronze et harmoniques dorees",
            ScoreEffectTier::TonnerreJade => "Son : Frappe taiko grave + accord jade",
            ScoreEffectTier::FureurDragon => "Son : Arpege guzheng rapide + gong cuivre",
            ScoreEffectTier::SupernovaCeleste => "Son : Choeur harmonique majeur-9e etincelant",
            ScoreEffectTier::EclipseCosmique => "Son : Gong imperial profond + cascade celeste",
        }
    }

    pub fn accent(self) -> Color {
        match self {
            ScoreEffectTier::EtincelleBambou => Color::from_rgba(92, 224, 148, 255),
            ScoreEffectTier::FlammeOr => Color::from_rgba(255, 206, 68, 255),
            ScoreEffectTier::TonnerreJade => Color::from_rgba(52, 232, 208, 255),
            ScoreEffectTier::FureurDragon => Color::from_rgba(255, 92, 68, 255),
            ScoreEffectTier::SupernovaCeleste => Color::from_rgba(255, 132, 248, 255),
            ScoreEffectTier::EclipseCosmique => Color::from_rgba(168, 128, 255, 255),
        }
    }

    pub fn rarity(self) -> CardRarity {
        match self {
            ScoreEffectTier::EtincelleBambou => CardRarity::Commun,
            ScoreEffectTier::FlammeOr | ScoreEffectTier::TonnerreJade => CardRarity::Rare,
            ScoreEffectTier::FureurDragon | ScoreEffectTier::SupernovaCeleste => CardRarity::Epique,
            ScoreEffectTier::EclipseCosmique => CardRarity::Legendaire,
        }
    }

    pub fn unlock_condition(self) -> Option<UnlockCondition> {
        match self {
            ScoreEffectTier::EtincelleBambou => None,
            ScoreEffectTier::FlammeOr => Some(UnlockCondition::Move400),
            ScoreEffectTier::TonnerreJade => Some(UnlockCondition::Move1000),
            ScoreEffectTier::FureurDragon => Some(UnlockCondition::Move2500),
            ScoreEffectTier::SupernovaCeleste => Some(UnlockCondition::Move6000),
            ScoreEffectTier::EclipseCosmique => Some(UnlockCondition::Move15000),
        }
    }

    pub fn is_unlocked(self, meta: &MetaProgress) -> bool {
        self.unlock_condition()
            .is_none_or(|c| c.is_unlocked(meta))
    }

    /// Returns the highest *unlocked* score tier whose threshold is <= `score`.
    pub fn for_score(score: i64, meta: &MetaProgress) -> Option<ScoreEffectTier> {
        ScoreEffectTier::all()
            .into_iter()
            .rev()
            .find(|&t| t.is_unlocked(meta) && score >= t.threshold())
    }
}

/// One unlocked reward entry shown sequentially at the end of a game/run.
#[derive(Clone, Debug)]
pub struct UnlockRecapItem {
    pub category_label: String,
    pub challenge_title: String,
    pub reward_title: String,
    pub reward_subtitle: String,
    pub body: String,
    pub tip: String,
    pub accent: Color,
    pub visual: UnlockVisual,
}

/// 22 balanced progressive milestones unlocking cards, seals, spells, and Score-Tier VFX/SFX.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnlockCondition {
    // Early (0..=3)
    Combo4,
    Move400,
    CastSpells3,
    ReachAct2,
    // Mid (4..=11)
    Combo6,
    Move1000,
    Coins20,
    JokerPairs4,
    GoldPairs6,
    SpeedPairs5,
    ReachAct3,
    ClassicMaster,
    // Late (12..=17)
    Move2500,
    Triplets3,
    JadeHold4,
    DefeatBosses3,
    CastSpells10,
    Combo10,
    // Mastery (18..=21)
    Move6000,
    WinAscension,
    ReachAct5Endless,
    Move15000,
}

impl UnlockCondition {
    pub fn all() -> [UnlockCondition; 22] {
        [
            UnlockCondition::Combo4,
            UnlockCondition::Move400,
            UnlockCondition::CastSpells3,
            UnlockCondition::ReachAct2,
            UnlockCondition::Combo6,
            UnlockCondition::Move1000,
            UnlockCondition::Coins20,
            UnlockCondition::JokerPairs4,
            UnlockCondition::GoldPairs6,
            UnlockCondition::SpeedPairs5,
            UnlockCondition::ReachAct3,
            UnlockCondition::ClassicMaster,
            UnlockCondition::Move2500,
            UnlockCondition::Triplets3,
            UnlockCondition::JadeHold4,
            UnlockCondition::DefeatBosses3,
            UnlockCondition::CastSpells10,
            UnlockCondition::Combo10,
            UnlockCondition::Move6000,
            UnlockCondition::WinAscension,
            UnlockCondition::ReachAct5Endless,
            UnlockCondition::Move15000,
        ]
    }

    pub fn is_unlocked(self, meta: &MetaProgress) -> bool {
        match self {
            UnlockCondition::Combo4 => meta.best_combo >= 4,
            UnlockCondition::Move400 => meta.best_single_move >= 400,
            UnlockCondition::CastSpells3 => meta.total_spells_cast >= 3,
            UnlockCondition::ReachAct2 => meta.best_act >= 2,
            UnlockCondition::Combo6 => meta.best_combo >= 6,
            UnlockCondition::Move1000 => meta.best_single_move >= 1_000,
            UnlockCondition::Coins20 => meta.best_coins >= 20,
            UnlockCondition::JokerPairs4 => meta.total_joker_pairs >= 4,
            UnlockCondition::GoldPairs6 => meta.total_gold_pairs >= 6,
            UnlockCondition::SpeedPairs5 => meta.total_speed_pairs >= 5,
            UnlockCondition::ReachAct3 => meta.best_act >= 3,
            UnlockCondition::ClassicMaster => {
                meta.classic_wins >= 5 || meta.classic_purist_stars >= 3
            }
            UnlockCondition::Move2500 => meta.best_single_move >= 2_500,
            UnlockCondition::Triplets3 => meta.total_triplets >= 3,
            UnlockCondition::JadeHold4 => meta.best_jade_held >= 4,
            UnlockCondition::DefeatBosses3 => meta.total_bosses_defeated >= 3,
            UnlockCondition::CastSpells10 => meta.total_spells_cast >= 10,
            UnlockCondition::Combo10 => meta.best_combo >= 10,
            UnlockCondition::Move6000 => meta.best_single_move >= 6_000,
            UnlockCondition::WinAscension => meta.ascension_wins >= 1,
            UnlockCondition::ReachAct5Endless => meta.best_act >= 5,
            UnlockCondition::Move15000 => meta.best_single_move >= 15_000,
        }
    }

    pub fn progress_ratio(self, meta: &MetaProgress) -> f32 {
        let ratio = match self {
            UnlockCondition::Combo4 => meta.best_combo.max(0) as f32 / 4.0,
            UnlockCondition::Move400 => meta.best_single_move.max(0) as f32 / 400.0,
            UnlockCondition::CastSpells3 => meta.total_spells_cast as f32 / 3.0,
            UnlockCondition::ReachAct2 => meta.best_act.saturating_sub(1) as f32 / 1.0,
            UnlockCondition::Combo6 => meta.best_combo.max(0) as f32 / 6.0,
            UnlockCondition::Move1000 => meta.best_single_move.max(0) as f32 / 1_000.0,
            UnlockCondition::Coins20 => meta.best_coins.max(0) as f32 / 20.0,
            UnlockCondition::JokerPairs4 => meta.total_joker_pairs as f32 / 4.0,
            UnlockCondition::GoldPairs6 => meta.total_gold_pairs as f32 / 6.0,
            UnlockCondition::SpeedPairs5 => meta.total_speed_pairs as f32 / 5.0,
            UnlockCondition::ReachAct3 => meta.best_act.saturating_sub(1) as f32 / 2.0,
            UnlockCondition::ClassicMaster => {
                (meta.classic_wins as f32 / 5.0).max(meta.classic_purist_stars as f32 / 3.0)
            }
            UnlockCondition::Move2500 => meta.best_single_move.max(0) as f32 / 2_500.0,
            UnlockCondition::Triplets3 => meta.total_triplets as f32 / 3.0,
            UnlockCondition::JadeHold4 => meta.best_jade_held as f32 / 4.0,
            UnlockCondition::DefeatBosses3 => meta.total_bosses_defeated as f32 / 3.0,
            UnlockCondition::CastSpells10 => meta.total_spells_cast as f32 / 10.0,
            UnlockCondition::Combo10 => meta.best_combo.max(0) as f32 / 10.0,
            UnlockCondition::Move6000 => meta.best_single_move.max(0) as f32 / 6_000.0,
            UnlockCondition::WinAscension => meta.ascension_wins as f32,
            UnlockCondition::ReachAct5Endless => meta.best_act.saturating_sub(1) as f32 / 4.0,
            UnlockCondition::Move15000 => meta.best_single_move.max(0) as f32 / 15_000.0,
        };
        ratio.clamp(0.0, 1.0)
    }

    pub fn title(self) -> &'static str {
        match self {
            UnlockCondition::Combo4 => "Premiere Serie",
            UnlockCondition::Move400 => "Etincelle Doree",
            UnlockCondition::CastSpells3 => "Apprenti Mage",
            UnlockCondition::ReachAct2 => "Seuil des Brumes",
            UnlockCondition::Combo6 => "Serie d'Acier",
            UnlockCondition::Move1000 => "Frappe Imperiale",
            UnlockCondition::Coins20 => "Tresorier Zen",
            UnlockCondition::JokerPairs4 => "Pacte du Bouffon",
            UnlockCondition::GoldPairs6 => "Alchimiste d'Or",
            UnlockCondition::SpeedPairs5 => "Eclair d'Ivoire",
            UnlockCondition::ReachAct3 => "Pelerin des Cimes",
            UnlockCondition::ClassicMaster => "Sage du Classique",
            UnlockCondition::Move2500 => "Rage du Dragon",
            UnlockCondition::Triplets3 => "Harmonie Triple",
            UnlockCondition::JadeHold4 => "Gardien de Jade",
            UnlockCondition::DefeatBosses3 => "Tueur de Boss",
            UnlockCondition::CastSpells10 => "Maitre des Arcanes",
            UnlockCondition::Combo10 => "Danse Infinie",
            UnlockCondition::Move6000 => "Coup Celeste",
            UnlockCondition::WinAscension => "Maitre Ascension",
            UnlockCondition::ReachAct5Endless => "Marcheur d'Infini",
            UnlockCondition::Move15000 => "Empereur des Tuiles",
        }
    }

    pub fn requirement_text(self) -> &'static str {
        match self {
            UnlockCondition::Combo4 => "Atteindre un Combo x4",
            UnlockCondition::Move400 => "Marquer 400 pts en 1 coup",
            UnlockCondition::CastSpells3 => "Lancer 3 Sorts en Mode Ascension",
            UnlockCondition::ReachAct2 => "Atteindre l'Acte 2 en Ascension",
            UnlockCondition::Combo6 => "Atteindre un Combo x6",
            UnlockCondition::Move1000 => "Marquer 1 000 pts en 1 coup",
            UnlockCondition::Coins20 => "Detenir 20 Pieces en meme temps",
            UnlockCondition::JokerPairs4 => "Jouer 4 paires avec Joker",
            UnlockCondition::GoldPairs6 => "Jouer 6 paires contenant de l'Or",
            UnlockCondition::SpeedPairs5 => "Valider 5 paires rapides",
            UnlockCondition::ReachAct3 => "Atteindre l'Acte 3 en Ascension",
            UnlockCondition::ClassicMaster => "5 victoires Classique ou 3 Etoiles Puriste",
            UnlockCondition::Move2500 => "Marquer 2 500 pts en 1 coup",
            UnlockCondition::Triplets3 => "Realiser 3 Trios (Sceau Trio)",
            UnlockCondition::JadeHold4 => "Conserver 4 tuiles Jade actives sur un coup",
            UnlockCondition::DefeatBosses3 => "Vaincre 3 Boss d'Acte au total",
            UnlockCondition::CastSpells10 => "Lancer 10 Sorts en Mode Ascension",
            UnlockCondition::Combo10 => "Atteindre un Combo x10",
            UnlockCondition::Move6000 => "Marquer 6 000 pts en 1 coup",
            UnlockCondition::WinAscension => "Vaincre le Boss Final (Acte 4)",
            UnlockCondition::ReachAct5Endless => "Atteindre l'Acte 5 (Mode Infini)",
            UnlockCondition::Move15000 => "Marquer 15 000 pts en 1 seul coup",
        }
    }

    pub fn reward_text(self) -> &'static str {
        match self {
            UnlockCondition::Combo4 => "Bourse de Jade",
            UnlockCondition::Move400 => "Effet Flamme d'Or (VFX/SFX)",
            UnlockCondition::CastSpells3 => "Sort Masque Arcane",
            UnlockCondition::ReachAct2 => "Eclat de Cristal",
            UnlockCondition::Combo6 => "Phenix du Combo",
            UnlockCondition::Move1000 => "Tonnerre de Jade + Trone du Dragon",
            UnlockCondition::Coins20 => "Lingot Imperial",
            UnlockCondition::JokerPairs4 => "Masque du Bouffon",
            UnlockCondition::GoldPairs6 => "Fourneau d'Or + Sceau Forge",
            UnlockCondition::SpeedPairs5 => "Eclair de Jade + Horloge Celeste",
            UnlockCondition::ReachAct3 => "Miroir d'Or + Alchimie + Eclipse Rouge",
            UnlockCondition::ClassicMaster => "Bambou Millenaire + Souverain",
            UnlockCondition::Move2500 => "Fureur du Dragon + Harmonie Elements",
            UnlockCondition::Triplets3 => "Cloche des Triples + Echo Joker",
            UnlockCondition::JadeHold4 => "Coeur de Jade",
            UnlockCondition::DefeatBosses3 => "Vide Zen + Sort Brise-Boss",
            UnlockCondition::CastSpells10 => "Grimoire + Catalyseur + Forge Astrale",
            UnlockCondition::Combo10 => "Sceau d'Eternite + Encre Eternelle",
            UnlockCondition::Move6000 => "Supernova Celeste + Etoile + Resonance",
            UnlockCondition::WinAscension => "Couronne du Chaos + Sceau Aurore",
            UnlockCondition::ReachAct5Endless => "Miroir Imperial + Voeu Imperial",
            UnlockCondition::Move15000 => "Eclipse Cosmique + Copiste Imperial",
        }
    }

    pub fn primary_visual(self) -> UnlockVisual {
        match self {
            UnlockCondition::Combo4 => UnlockVisual::Talisman(TalismanKind::BourseJade),
            UnlockCondition::Move400 => UnlockVisual::Effect(ScoreEffectTier::FlammeOr),
            UnlockCondition::CastSpells3 => UnlockVisual::Spell(SpellKind::MasqueArcane),
            UnlockCondition::ReachAct2 => UnlockVisual::Talisman(TalismanKind::EclatDeCristal),
            UnlockCondition::Combo6 => UnlockVisual::Talisman(TalismanKind::PhenixCombo),
            UnlockCondition::Move1000 => UnlockVisual::Effect(ScoreEffectTier::TonnerreJade),
            UnlockCondition::Coins20 => UnlockVisual::Talisman(TalismanKind::LingotImperial),
            UnlockCondition::JokerPairs4 => UnlockVisual::Talisman(TalismanKind::MasqueBouffon),
            UnlockCondition::GoldPairs6 => UnlockVisual::Talisman(TalismanKind::FourneauOr),
            UnlockCondition::SpeedPairs5 => UnlockVisual::Talisman(TalismanKind::HorlogeCeleste),
            UnlockCondition::ReachAct3 => UnlockVisual::Talisman(TalismanKind::MiroirOr),
            UnlockCondition::ClassicMaster => UnlockVisual::Talisman(TalismanKind::BambouMillenaire),
            UnlockCondition::Move2500 => UnlockVisual::Effect(ScoreEffectTier::FureurDragon),
            UnlockCondition::Triplets3 => UnlockVisual::Talisman(TalismanKind::ClocheTriples),
            UnlockCondition::JadeHold4 => UnlockVisual::Talisman(TalismanKind::CoeurDeJade),
            UnlockCondition::DefeatBosses3 => UnlockVisual::Spell(SpellKind::BriseBoss),
            UnlockCondition::CastSpells10 => UnlockVisual::Talisman(TalismanKind::GrimoireArcane),
            UnlockCondition::Combo10 => UnlockVisual::Seal(RuleSealKind::SceauEternite),
            UnlockCondition::Move6000 => UnlockVisual::Effect(ScoreEffectTier::SupernovaCeleste),
            UnlockCondition::WinAscension => UnlockVisual::Talisman(TalismanKind::CouronneChaos),
            UnlockCondition::ReachAct5Endless => UnlockVisual::Talisman(TalismanKind::MiroirImperial),
            UnlockCondition::Move15000 => UnlockVisual::Effect(ScoreEffectTier::EclipseCosmique),
        }
    }

    pub fn reward_detail(self) -> (String, String, String, Color) {
        match self.primary_visual() {
            UnlockVisual::Talisman(t) => (
                self.reward_text().to_string(),
                format!("Talisman {} - {}", t.rarity().label(), t.category().label()),
                t.description().to_string(),
                t.rarity().color(),
            ),
            UnlockVisual::Seal(s) => (
                self.reward_text().to_string(),
                format!("Sceau de Regle - {}", s.rarity().label()),
                s.description().to_string(),
                s.accent(),
            ),
            UnlockVisual::Spell(sp) => (
                self.reward_text().to_string(),
                format!("Sort {} - Consommable", sp.rarity().label()),
                sp.description().to_string(),
                sp.accent(),
            ),
            UnlockVisual::Effect(ef) => (
                self.reward_text().to_string(),
                format!("Effet Visuel & Sonore (>= {} pts)", ef.threshold()),
                format!("{}  {}", ef.description(), ef.sfx_description()),
                ef.accent(),
            ),
            UnlockVisual::Crest => (
                self.reward_text().to_string(),
                "Recompense de Progression".to_string(),
                self.requirement_text().to_string(),
                Color::from_rgba(255, 214, 72, 255),
            ),
        }
    }

    pub fn progress_text(self, meta: &MetaProgress) -> String {
        if self.is_unlocked(meta) {
            return "DEBLOQUE".to_string();
        }
        match self {
            UnlockCondition::Combo4 => format!("x{} / x4", meta.best_combo.max(0)),
            UnlockCondition::Move400 => format!("{} / 400", meta.best_single_move),
            UnlockCondition::CastSpells3 => format!("{} / 3 sorts", meta.total_spells_cast),
            UnlockCondition::ReachAct2 => format!("Acte {} / 2", meta.best_act),
            UnlockCondition::Combo6 => format!("x{} / x6", meta.best_combo.max(0)),
            UnlockCondition::Move1000 => format!("{} / 1000", meta.best_single_move),
            UnlockCondition::Coins20 => format!("{} / 20 P", meta.best_coins),
            UnlockCondition::JokerPairs4 => format!("{} / 4", meta.total_joker_pairs),
            UnlockCondition::GoldPairs6 => format!("{} / 6 OR", meta.total_gold_pairs),
            UnlockCondition::SpeedPairs5 => format!("{} / 5", meta.total_speed_pairs),
            UnlockCondition::ReachAct3 => format!("Acte {} / 3", meta.best_act),
            UnlockCondition::ClassicMaster => {
                format!("{} / 5 v. ({}/3 *)", meta.classic_wins, meta.classic_purist_stars)
            }
            UnlockCondition::Move2500 => format!("{} / 2500", meta.best_single_move),
            UnlockCondition::Triplets3 => format!("{} / 3", meta.total_triplets),
            UnlockCondition::JadeHold4 => format!("{} / 4 Jade", meta.best_jade_held),
            UnlockCondition::DefeatBosses3 => format!("{} / 3 Boss", meta.total_bosses_defeated),
            UnlockCondition::CastSpells10 => format!("{} / 10 sorts", meta.total_spells_cast),
            UnlockCondition::Combo10 => format!("x{} / x10", meta.best_combo.max(0)),
            UnlockCondition::Move6000 => format!("{} / 6000", meta.best_single_move),
            UnlockCondition::WinAscension => format!("{} / 1 vict.", meta.ascension_wins),
            UnlockCondition::ReachAct5Endless => format!("Acte {} / 5", meta.best_act),
            UnlockCondition::Move15000 => format!("{} / 15000", meta.best_single_move),
        }
    }
}

/// Special tiles & Joker variants displayed in the Codex.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpecialTileCodex {
    TuileOr,
    TuileJade,
    TuileVerre,
    TuileBombe,
    TuilePrisme,
    JokerUniversel,
    JokerOr,
    JokerJade,
    BlocBeton,
}

impl SpecialTileCodex {
    pub fn all() -> [SpecialTileCodex; 9] {
        [
            SpecialTileCodex::TuileOr,
            SpecialTileCodex::TuileJade,
            SpecialTileCodex::TuileVerre,
            SpecialTileCodex::TuileBombe,
            SpecialTileCodex::TuilePrisme,
            SpecialTileCodex::JokerUniversel,
            SpecialTileCodex::JokerOr,
            SpecialTileCodex::JokerJade,
            SpecialTileCodex::BlocBeton,
        ]
    }

    pub fn title(self) -> &'static str {
        match self {
            SpecialTileCodex::TuileOr => "Tuile d'Or",
            SpecialTileCodex::TuileJade => "Tuile de Jade",
            SpecialTileCodex::TuileVerre => "Tuile de Verre",
            SpecialTileCodex::TuileBombe => "Tuile Bombe",
            SpecialTileCodex::TuilePrisme => "Tuile Prisme",
            SpecialTileCodex::JokerUniversel => "Joker Universel",
            SpecialTileCodex::JokerOr => "Joker d'Or",
            SpecialTileCodex::JokerJade => "Joker de Jade",
            SpecialTileCodex::BlocBeton => "Bloc de Beton",
        }
    }

    pub fn short_tag(self) -> &'static str {
        match self {
            SpecialTileCodex::TuileOr => "OR",
            SpecialTileCodex::TuileJade => "JADE",
            SpecialTileCodex::TuileVerre => "VERRE",
            SpecialTileCodex::TuileBombe => "BOMBE",
            SpecialTileCodex::TuilePrisme => "PRISME",
            SpecialTileCodex::JokerUniversel => "JOKER",
            SpecialTileCodex::JokerOr => "J-OR",
            SpecialTileCodex::JokerJade => "J-JADE",
            SpecialTileCodex::BlocBeton => "PIERRE",
        }
    }

    pub fn rarity(self) -> CardRarity {
        match self {
            SpecialTileCodex::TuileOr => CardRarity::Rare,
            SpecialTileCodex::TuileJade => CardRarity::Rare,
            SpecialTileCodex::TuileVerre => CardRarity::Rare,
            SpecialTileCodex::TuileBombe => CardRarity::Epique,
            SpecialTileCodex::TuilePrisme => CardRarity::Epique,
            SpecialTileCodex::JokerUniversel => CardRarity::Epique,
            SpecialTileCodex::JokerOr => CardRarity::Legendaire,
            SpecialTileCodex::JokerJade => CardRarity::Legendaire,
            SpecialTileCodex::BlocBeton => CardRarity::Commun,
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            SpecialTileCodex::TuileOr => "Paire OR: double la Base (x2) et rapporte +2 Pieces par tuile OR.",
            SpecialTileCodex::TuileJade => "Tant qu'une tuile Jade reste sur le plateau, chaque paire gagne +1 Mult.",
            SpecialTileCodex::TuileVerre => "x2 Mult par tuile Verre jouee. 25% de chance de SE BRISER apres le score !",
            SpecialTileCodex::TuileBombe => "Zone rayon 3: +25 Base par voisin et transforme jusqu'a 2 voisins en OR.",
            SpecialTileCodex::TuilePrisme => "Zone rayon 3: +1 Mult par voisin (+1 bonus si meme famille).",
            SpecialTileCodex::JokerUniversel => "S'associe avec N'IMPORTE quelle tuile libre et augmente toujours le Combo !",
            SpecialTileCodex::JokerOr => "Synergie ultime: Joker universel + effet OR (achete via Boutique sur un sac dore).",
            SpecialTileCodex::JokerJade => "Synergie rare: garde son bonus +1 Mult passif tout en restant un Joker libre.",
            SpecialTileCodex::BlocBeton => "Obstacle permanent du Mode Classique. Ne peut jamais etre retire ni melange.",
        }
    }

    pub fn detailed_tip(self) -> &'static str {
        match self {
            SpecialTileCodex::TuileOr => "Avec Miroir d'Or et Alchimie, une paire OR peut declencher un tour explosif.",
            SpecialTileCodex::TuileJade => "Retirez vos tuiles Jade en DERNIER pour profiter de leur bonus passif toute la manche.",
            SpecialTileCodex::TuileVerre => "Risque/Recompense pur : si elle se brise, elle redevient Normale dans votre Sac.",
            SpecialTileCodex::TuileBombe => "Survolez une Bombe pour voir sa zone d'explosion orange avant de la jouer !",
            SpecialTileCodex::TuilePrisme => "Survolez un Prisme pour visualiser ses voisins de resonance violette.",
            SpecialTileCodex::JokerUniversel => "Attention au Boss Oeil de Verite (Juge) qui neutralise tous les Jokers !",
            SpecialTileCodex::JokerOr => "Associez-le a Couronne du Chaos et Echo Joker pour des combos massifs.",
            SpecialTileCodex::JokerJade => "Aide a stabiliser les debuts de manche difficiles dans les Actes avances.",
            SpecialTileCodex::BlocBeton => "Tous les plateaux du Parcours sont garantis solvables sans melange malgre les blocs.",
        }
    }

    pub fn accent(self) -> Color {
        match self {
            SpecialTileCodex::TuileOr => Color::from_rgba(228, 178, 36, 255),
            SpecialTileCodex::TuileJade => Color::from_rgba(40, 178, 102, 255),
            SpecialTileCodex::TuileVerre => Color::from_rgba(118, 224, 255, 255),
            SpecialTileCodex::TuileBombe => Color::from_rgba(255, 112, 48, 255),
            SpecialTileCodex::TuilePrisme => Color::from_rgba(192, 116, 255, 255),
            SpecialTileCodex::JokerUniversel => Color::from_rgba(168, 78, 224, 255),
            SpecialTileCodex::JokerOr => Color::from_rgba(255, 206, 56, 255),
            SpecialTileCodex::JokerJade => Color::from_rgba(52, 212, 168, 255),
            SpecialTileCodex::BlocBeton => Color::from_rgba(126, 134, 130, 255),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CollectionTab {
    Talismans,
    Seals,
    Spells,
    Effects,
    SpecialTiles,
    Bosses,
    Unlocks,
}

/// Action returned by `draw_collection_modal`.
#[derive(Clone, Copy, Debug)]
pub struct CollectionAction {
    pub close: bool,
    pub preview_effect: Option<ScoreEffectTier>,
}

/// Active consumable spells held on the right flank (max 2, or 3 with Sceau des Arcanes).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpellKind {
    ToucheOr,
    SouffleJade,
    MasqueArcane,
    FoudreCelere,
    PluiePieces,
    TempoInfini,
    EclipseRouge,
    AlignementZen,
    BriseBoss,
    ForgeAstrale,
    OndeDeChoc,
    VoeuImperial,
}

impl SpellKind {
    pub fn all() -> [SpellKind; 12] {
        [
            SpellKind::ToucheOr,
            SpellKind::SouffleJade,
            SpellKind::MasqueArcane,
            SpellKind::FoudreCelere,
            SpellKind::PluiePieces,
            SpellKind::TempoInfini,
            SpellKind::EclipseRouge,
            SpellKind::AlignementZen,
            SpellKind::BriseBoss,
            SpellKind::ForgeAstrale,
            SpellKind::OndeDeChoc,
            SpellKind::VoeuImperial,
        ]
    }

    pub fn unlock_condition(self) -> Option<UnlockCondition> {
        match self {
            SpellKind::MasqueArcane => Some(UnlockCondition::CastSpells3),
            SpellKind::EclipseRouge => Some(UnlockCondition::ReachAct3),
            SpellKind::BriseBoss => Some(UnlockCondition::DefeatBosses3),
            SpellKind::ForgeAstrale => Some(UnlockCondition::CastSpells10),
            SpellKind::VoeuImperial => Some(UnlockCondition::ReachAct5Endless),
            _ => None,
        }
    }

    pub fn is_unlocked(self, meta: &MetaProgress) -> bool {
        self.unlock_condition()
            .is_none_or(|c| c.is_unlocked(meta))
    }

    pub fn index(self) -> usize {
        match self {
            SpellKind::ToucheOr => 0,
            SpellKind::SouffleJade => 1,
            SpellKind::MasqueArcane => 2,
            SpellKind::FoudreCelere => 3,
            SpellKind::PluiePieces => 4,
            SpellKind::TempoInfini => 5,
            SpellKind::EclipseRouge => 6,
            SpellKind::AlignementZen => 7,
            SpellKind::BriseBoss => 8,
            SpellKind::ForgeAstrale => 9,
            SpellKind::OndeDeChoc => 10,
            SpellKind::VoeuImperial => 11,
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            SpellKind::ToucheOr => "Touche d'Or",
            SpellKind::SouffleJade => "Souffle de Jade",
            SpellKind::MasqueArcane => "Masque Arcane",
            SpellKind::FoudreCelere => "Foudre Celere",
            SpellKind::PluiePieces => "Pluie de Pieces",
            SpellKind::TempoInfini => "Tempo Infini",
            SpellKind::EclipseRouge => "Eclipse Rouge",
            SpellKind::AlignementZen => "Alignement Zen",
            SpellKind::BriseBoss => "Brise-Boss",
            SpellKind::ForgeAstrale => "Forge Astrale",
            SpellKind::OndeDeChoc => "Onde de Choc",
            SpellKind::VoeuImperial => "Voeu Imperial",
        }
    }

    pub fn rarity(self) -> CardRarity {
        match self {
            SpellKind::ToucheOr | SpellKind::SouffleJade | SpellKind::PluiePieces => {
                CardRarity::Commun
            }
            SpellKind::FoudreCelere | SpellKind::TempoInfini | SpellKind::AlignementZen => {
                CardRarity::Rare
            }
            SpellKind::MasqueArcane | SpellKind::EclipseRouge | SpellKind::OndeDeChoc => {
                CardRarity::Epique
            }
            SpellKind::BriseBoss | SpellKind::ForgeAstrale | SpellKind::VoeuImperial => {
                CardRarity::Legendaire
            }
        }
    }

    pub fn price(self) -> i32 {
        match self.rarity() {
            CardRarity::Commun => 3,
            CardRarity::Rare => 4,
            CardRarity::Epique => 6,
            CardRarity::Legendaire => 7,
        }
    }

    pub fn sell_value(self) -> i32 {
        (self.price() / 2).max(2)
    }

    pub fn effect_badge(self) -> &'static str {
        match self {
            SpellKind::ToucheOr => "+2 OR",
            SpellKind::SouffleJade => "+2 JAD",
            SpellKind::MasqueArcane => "+1 JK",
            SpellKind::FoudreCelere => "AUTO",
            SpellKind::PluiePieces => "+P SP",
            SpellKind::TempoInfini => "+3CMB",
            SpellKind::EclipseRouge => "x3CPL",
            SpellKind::AlignementZen => "MIR3",
            SpellKind::BriseBoss => "STOP!",
            SpellKind::ForgeAstrale => "UPG+1",
            SpellKind::OndeDeChoc => "2PAIR",
            SpellKind::VoeuImperial => "2xTAL",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            SpellKind::ToucheOr => "Dore 2 tuiles libres (x2 Base & +2 P chacune).",
            SpellKind::SouffleJade => "Transforme 2 tuiles libres en Jade (+1 Mult passif).",
            SpellKind::MasqueArcane => "Transforme 1 tuile libre en JOKER universel.",
            SpellKind::FoudreCelere => "Joue automatiquement la meilleure paire libre !",
            SpellKind::PluiePieces => "Gagne +3 P (+1 P par tuile Or/Jade/Joker sur le plateau).",
            SpellKind::TempoInfini => "Ajoute +3 au Combo actuel et reinitialise le chrono.",
            SpellKind::EclipseRouge => "Prochain coup: +150 Base & x3 Mult !",
            SpellKind::AlignementZen => "3 prochains coups: regle Miroir active & +3 Mult.",
            SpellKind::BriseBoss => "Neutralise totalement le pouvoir du Boss cette manche !",
            SpellKind::ForgeAstrale => "Ameliore instantanement 1 Talisman actif (+1 Niv.) !",
            SpellKind::OndeDeChoc => "Joue 2 meilleures paires libres d'affilee (+2 Combo).",
            SpellKind::VoeuImperial => "Prochain coup: declenche TOUS vos Talismans 2 fois !",
        }
    }

    pub fn detailed_tip(self) -> &'static str {
        match self {
            SpellKind::ToucheOr => "Parfait avec Miroir d'Or, Fourneau d'Or et Alchimie.",
            SpellKind::SouffleJade => "Monstre de synergie avec Coeur de Jade !",
            SpellKind::MasqueArcane => "Utile pour sauver une impasse ou booster Couronne du Chaos.",
            SpellKind::FoudreCelere => "Declenche tous vos Talismans et Sceaux comme un coup normal.",
            SpellKind::PluiePieces => "Excellent avec Lingot Imperial pour gonfler la Base.",
            SpellKind::TempoInfini => "Franchissez rapidement le seuil du Phenix du Combo (x5).",
            SpellKind::EclipseRouge => "Gardez-le pour une paire OR, Saison ou Trio x3 !",
            SpellKind::AlignementZen => "Sauve des plateaux difficiles sans perdre votre Combo.",
            SpellKind::BriseBoss => "Annule meme Sceau du Silence et Oeil de Verite !",
            SpellKind::ForgeAstrale => "Ne consomme aucun argent pour monter un Talisman Niv.2/3.",
            SpellKind::OndeDeChoc => "Enchaine 2 explosions de score et remplit rapidement votre barre.",
            SpellKind::VoeuImperial => "Incroyable avec Sceau de Resonance et Copiste Imperial !",
        }
    }

    pub fn accent(self) -> Color {
        match self {
            SpellKind::ToucheOr => Color::from_rgba(246, 198, 48, 255),
            SpellKind::SouffleJade => Color::from_rgba(44, 208, 128, 255),
            SpellKind::MasqueArcane => Color::from_rgba(186, 78, 238, 255),
            SpellKind::FoudreCelere => Color::from_rgba(255, 226, 92, 255),
            SpellKind::PluiePieces => Color::from_rgba(236, 178, 42, 255),
            SpellKind::TempoInfini => Color::from_rgba(62, 224, 238, 255),
            SpellKind::EclipseRouge => Color::from_rgba(232, 62, 72, 255),
            SpellKind::AlignementZen => Color::from_rgba(88, 224, 186, 255),
            SpellKind::BriseBoss => Color::from_rgba(255, 118, 68, 255),
            SpellKind::ForgeAstrale => Color::from_rgba(134, 128, 252, 255),
            SpellKind::OndeDeChoc => Color::from_rgba(64, 232, 255, 255),
            SpellKind::VoeuImperial => Color::from_rgba(255, 208, 86, 255),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TalismanKind {
    // Original 8 (IDs 0..=7 preserved for save compatibility)
    JadePur,
    FlammeRouge,
    BoussoleOr,
    CouronneSolaire,
    SceauCombo,
    OeilSage,
    DragonEmpereur,
    SablierZen,
    // 12 Expanded Talismans (IDs 8..=19)
    BourseJade,
    LotusPair,
    BambouMillenaire,
    MiroirOr,
    ClocheTriples,
    EclairJade,
    MasqueBouffon,
    LingotImperial,
    PhenixCombo,
    TroneDragon,
    CouronneChaos,
    EtoileCeleste,
    // 10 New Arcane & Scaling Talismans (IDs 20..=29)
    PicDuNuage,
    SagesseImpaire,
    PrismeYinYang,
    EncreEternelle,
    FourneauOr,
    GrimoireArcane,
    CatalyseurRunique,
    VideZen,
    CoeurDeJade,
    CopisteImperial,
    // 4 New Symbiosis & Scaling Talismans (IDs 30..=33)
    HarmonieElements,
    EclatDeCristal,
    HorlogeCeleste,
    MiroirImperial,
    EclatBrise,
    CiseauxMoine,
    ChaudronAlchimique,
    ElanSequence,
    CoffreElargi,
    PatienceOr,
    EchoTampon,
    TransmutationReserve,
}

impl TalismanKind {
    pub fn is_reserve_exclusive(self) -> bool {
        matches!(
            self,
            TalismanKind::CoffreElargi
                | TalismanKind::PatienceOr
                | TalismanKind::EchoTampon
                | TalismanKind::TransmutationReserve
        )
    }

    pub fn all() -> [TalismanKind; 42] {
        [
            TalismanKind::JadePur,
            TalismanKind::FlammeRouge,
            TalismanKind::BoussoleOr,
            TalismanKind::CouronneSolaire,
            TalismanKind::SceauCombo,
            TalismanKind::OeilSage,
            TalismanKind::DragonEmpereur,
            TalismanKind::SablierZen,
            TalismanKind::BourseJade,
            TalismanKind::LotusPair,
            TalismanKind::BambouMillenaire,
            TalismanKind::MiroirOr,
            TalismanKind::ClocheTriples,
            TalismanKind::EclairJade,
            TalismanKind::MasqueBouffon,
            TalismanKind::LingotImperial,
            TalismanKind::PhenixCombo,
            TalismanKind::TroneDragon,
            TalismanKind::CouronneChaos,
            TalismanKind::EtoileCeleste,
            TalismanKind::PicDuNuage,
            TalismanKind::SagesseImpaire,
            TalismanKind::PrismeYinYang,
            TalismanKind::EncreEternelle,
            TalismanKind::FourneauOr,
            TalismanKind::GrimoireArcane,
            TalismanKind::CatalyseurRunique,
            TalismanKind::VideZen,
            TalismanKind::CoeurDeJade,
            TalismanKind::CopisteImperial,
            TalismanKind::HarmonieElements,
            TalismanKind::EclatDeCristal,
            TalismanKind::HorlogeCeleste,
            TalismanKind::MiroirImperial,
            TalismanKind::EclatBrise,
            TalismanKind::CiseauxMoine,
            TalismanKind::ChaudronAlchimique,
            TalismanKind::ElanSequence,
            TalismanKind::CoffreElargi,
            TalismanKind::PatienceOr,
            TalismanKind::EchoTampon,
            TalismanKind::TransmutationReserve,
        ]
    }

    pub fn index(self) -> usize {
        match self {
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
            TalismanKind::PicDuNuage => 20,
            TalismanKind::SagesseImpaire => 21,
            TalismanKind::PrismeYinYang => 22,
            TalismanKind::EncreEternelle => 23,
            TalismanKind::FourneauOr => 24,
            TalismanKind::GrimoireArcane => 25,
            TalismanKind::CatalyseurRunique => 26,
            TalismanKind::VideZen => 27,
            TalismanKind::CoeurDeJade => 28,
            TalismanKind::CopisteImperial => 29,
            TalismanKind::HarmonieElements => 30,
            TalismanKind::EclatDeCristal => 31,
            TalismanKind::HorlogeCeleste => 32,
            TalismanKind::MiroirImperial => 33,
            TalismanKind::EclatBrise => 34,
            TalismanKind::CiseauxMoine => 35,
            TalismanKind::ChaudronAlchimique => 36,
            TalismanKind::ElanSequence => 37,
            TalismanKind::CoffreElargi => 38,
            TalismanKind::PatienceOr => 39,
            TalismanKind::EchoTampon => 40,
            TalismanKind::TransmutationReserve => 41,
        }
    }

    pub fn sell_value(self, level: u8) -> i32 {
        ((self.rarity().base_price() + (level.saturating_sub(1) as i32) * 3) / 2).max(2)
    }

    pub fn effect_badge(self, level: u8) -> String {
        let lv = level.clamp(1, 3) as usize;
        match self {
            TalismanKind::JadePur => format!("+{}B", [0, 25, 45, 75][lv]),
            TalismanKind::FlammeRouge => format!("+{}M", lv),
            TalismanKind::BoussoleOr => format!("+{}M", [0, 2, 4, 7][lv]),
            TalismanKind::CouronneSolaire => format!("+{}M", [0, 2, 4, 6][lv]),
            TalismanKind::SceauCombo => format!("x{}st", lv + 1),
            TalismanKind::OeilSage => format!("+{}B", [0, 20, 40, 70][lv]),
            TalismanKind::DragonEmpereur => format!("x{}M", lv + 1),
            TalismanKind::SablierZen => ["", "x1.5", "x2M", "x2.5"][lv].to_string(),
            TalismanKind::BourseJade => format!("+{}P", lv),
            TalismanKind::LotusPair => format!("+{}B", [0, 30, 55, 90][lv]),
            TalismanKind::BambouMillenaire => format!("+{}M", [0, 2, 3, 5][lv]),
            TalismanKind::MiroirOr => format!("x{}OR", lv + 2),
            TalismanKind::ClocheTriples => format!("+{}M", [0, 3, 5, 8][lv]),
            TalismanKind::EclairJade => format!("+{}M", [0, 2, 4, 6][lv]),
            TalismanKind::MasqueBouffon => format!("+{}M/J", [0, 3, 5, 8][lv]),
            TalismanKind::LingotImperial => format!("+{}B/P", [0, 2, 4, 6][lv]),
            TalismanKind::PhenixCombo => ["", "x2M", "x2.5", "x3.5"][lv].to_string(),
            TalismanKind::TroneDragon => ["", "x2.5", "x3.5", "x5M"][lv].to_string(),
            TalismanKind::CouronneChaos => ["", "x2M", "x2.5", "x3M"][lv].to_string(),
            TalismanKind::EtoileCeleste => format!("x{}M*", lv + 1),
            TalismanKind::PicDuNuage => format!("+{}B/z", [0, 30, 55, 90][lv]),
            TalismanKind::SagesseImpaire => format!("+{}M*", [0, 1, 2, 3][lv]),
            TalismanKind::PrismeYinYang => ["", "x1.5", "x2M", "x2.5"][lv].to_string(),
            TalismanKind::EncreEternelle => format!("+{}B+", [0, 8, 14, 22][lv]),
            TalismanKind::FourneauOr => format!("+{}M+", lv),
            TalismanKind::GrimoireArcane => format!("+{}M/S", [0, 3, 5, 8][lv]),
            TalismanKind::CatalyseurRunique => ["", "x2S", "x2.5", "x3.5"][lv].to_string(),
            TalismanKind::VideZen => ["", "x1.35", "x1.6", "x1.9"][lv].to_string(),
            TalismanKind::CoeurDeJade => ["", "x1.15", "x1.25", "x1.35"][lv].to_string(),
            TalismanKind::CopisteImperial => "COPIE".to_string(),
            TalismanKind::HarmonieElements => format!("+{}M/F", [0, 3, 5, 8][lv]),
            TalismanKind::EclatDeCristal => format!("+{}Bz2", [0, 40, 75, 120][lv]),
            TalismanKind::HorlogeCeleste => format!("+{}M+", lv),
            TalismanKind::MiroirImperial => ["", "x1.8*", "x2.4*", "x3.2*"][lv].to_string(),
            TalismanKind::EclatBrise => ["", "+0.4xV", "+0.6xV", "+0.8xV"][lv].to_string(),
            TalismanKind::CiseauxMoine => ["", "+2M/P", "+3M/P", "+5M/P"][lv].to_string(),
            TalismanKind::ChaudronAlchimique => ["", "+8B/S", "+14B/S", "+22B/S"][lv].to_string(),
            TalismanKind::ElanSequence => ["", "+0.3xQ", "+0.5xQ", "+0.8xQ"][lv].to_string(),
            TalismanKind::CoffreElargi => ["", "+1R+15", "+2R+25", "+2R+40"][lv].to_string(),
            TalismanKind::PatienceOr => ["", "+2M/R", "+4M/R", "+6M/R"][lv].to_string(),
            TalismanKind::EchoTampon => ["", "x1.5R", "x2.0R", "x2.5R"][lv].to_string(),
            TalismanKind::TransmutationReserve => ["", "35%Or", "55%Or", "80%Or"][lv].to_string(),
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            TalismanKind::JadePur => "Jade Pur",
            TalismanKind::FlammeRouge => "Flamme Rouge",
            TalismanKind::BoussoleOr => "Boussole d'Or",
            TalismanKind::CouronneSolaire => "Couronne Solaire",
            TalismanKind::SceauCombo => "Sceau du Combo",
            TalismanKind::OeilSage => "Oeil du Sage",
            TalismanKind::DragonEmpereur => "Dragon Empereur",
            TalismanKind::SablierZen => "Sablier Zen",
            TalismanKind::BourseJade => "Bourse de Jade",
            TalismanKind::LotusPair => "Lotus des Pairs",
            TalismanKind::BambouMillenaire => "Bambou Millenaire",
            TalismanKind::MiroirOr => "Miroir d'Or",
            TalismanKind::ClocheTriples => "Cloche des Triples",
            TalismanKind::EclairJade => "Eclair de Jade",
            TalismanKind::MasqueBouffon => "Masque du Bouffon",
            TalismanKind::LingotImperial => "Lingot Imperial",
            TalismanKind::PhenixCombo => "Phenix du Combo",
            TalismanKind::TroneDragon => "Trone du Dragon",
            TalismanKind::CouronneChaos => "Couronne du Chaos",
            TalismanKind::EtoileCeleste => "Etoile Celeste",
            TalismanKind::PicDuNuage => "Pic du Nuage",
            TalismanKind::SagesseImpaire => "Sagesse Impaire",
            TalismanKind::PrismeYinYang => "Prisme Yin-Yang",
            TalismanKind::EncreEternelle => "Encre Eternelle",
            TalismanKind::FourneauOr => "Fourneau d'Or",
            TalismanKind::GrimoireArcane => "Grimoire Arcane",
            TalismanKind::CatalyseurRunique => "Catalyseur Runique",
            TalismanKind::VideZen => "Vide Zen",
            TalismanKind::CoeurDeJade => "Coeur de Jade",
            TalismanKind::CopisteImperial => "Copiste Imperial",
            TalismanKind::HarmonieElements => "Harmonie Elements",
            TalismanKind::EclatDeCristal => "Eclat de Cristal",
            TalismanKind::HorlogeCeleste => "Horloge Celeste",
            TalismanKind::MiroirImperial => "Miroir Imperial",
            TalismanKind::EclatBrise => "Eclat Brise",
            TalismanKind::CiseauxMoine => "Ciseaux du Moine",
            TalismanKind::ChaudronAlchimique => "Chaudron Alchimique",
            TalismanKind::ElanSequence => "Elan de Sequence",
            TalismanKind::CoffreElargi => "Coffre Elargi",
            TalismanKind::PatienceOr => "Patience d'Or",
            TalismanKind::EchoTampon => "Echo du Tampon",
            TalismanKind::TransmutationReserve => "Alchimie Tampon",
        }
    }

    pub fn rarity(self) -> CardRarity {
        match self {
            TalismanKind::JadePur
            | TalismanKind::FlammeRouge
            | TalismanKind::OeilSage
            | TalismanKind::BourseJade
            | TalismanKind::LotusPair
            | TalismanKind::PicDuNuage
            | TalismanKind::SagesseImpaire
            | TalismanKind::CoffreElargi => CardRarity::Commun,
            TalismanKind::BoussoleOr
            | TalismanKind::CouronneSolaire
            | TalismanKind::SceauCombo
            | TalismanKind::BambouMillenaire
            | TalismanKind::MiroirOr
            | TalismanKind::ClocheTriples
            | TalismanKind::EclairJade
            | TalismanKind::PrismeYinYang
            | TalismanKind::EncreEternelle
            | TalismanKind::EclatDeCristal
            | TalismanKind::EclatBrise
            | TalismanKind::CiseauxMoine
            | TalismanKind::PatienceOr => CardRarity::Rare,
            TalismanKind::SablierZen
            | TalismanKind::MasqueBouffon
            | TalismanKind::LingotImperial
            | TalismanKind::PhenixCombo
            | TalismanKind::FourneauOr
            | TalismanKind::GrimoireArcane
            | TalismanKind::CatalyseurRunique
            | TalismanKind::VideZen
            | TalismanKind::HarmonieElements
            | TalismanKind::HorlogeCeleste
            | TalismanKind::ChaudronAlchimique
            | TalismanKind::EchoTampon => CardRarity::Epique,
            TalismanKind::DragonEmpereur
            | TalismanKind::TroneDragon
            | TalismanKind::CouronneChaos
            | TalismanKind::EtoileCeleste
            | TalismanKind::CoeurDeJade
            | TalismanKind::CopisteImperial
            | TalismanKind::MiroirImperial
            | TalismanKind::ElanSequence
            | TalismanKind::TransmutationReserve => CardRarity::Legendaire,
        }
    }

    pub fn category(self) -> TalismanCategory {
        match self {
            TalismanKind::JadePur
            | TalismanKind::FlammeRouge
            | TalismanKind::BoussoleOr
            | TalismanKind::CouronneSolaire
            | TalismanKind::LotusPair
            | TalismanKind::BambouMillenaire
            | TalismanKind::SagesseImpaire
            | TalismanKind::PicDuNuage
            | TalismanKind::EclatDeCristal => TalismanCategory::Famille,
            TalismanKind::SceauCombo
            | TalismanKind::OeilSage
            | TalismanKind::ClocheTriples
            | TalismanKind::PhenixCombo
            | TalismanKind::PrismeYinYang
            | TalismanKind::EncreEternelle
            | TalismanKind::HarmonieElements => TalismanCategory::Combo,
            TalismanKind::MasqueBouffon | TalismanKind::CouronneChaos => TalismanCategory::Joker,
            TalismanKind::BourseJade
            | TalismanKind::MiroirOr
            | TalismanKind::LingotImperial
            | TalismanKind::FourneauOr
            | TalismanKind::EclatBrise
            | TalismanKind::CiseauxMoine
            | TalismanKind::ChaudronAlchimique
            | TalismanKind::CoffreElargi
            | TalismanKind::PatienceOr
            | TalismanKind::EchoTampon => TalismanCategory::Economie,
            TalismanKind::SablierZen | TalismanKind::EclairJade | TalismanKind::HorlogeCeleste => {
                TalismanCategory::Vitesse
            }
            TalismanKind::GrimoireArcane
            | TalismanKind::CatalyseurRunique
            | TalismanKind::VideZen => TalismanCategory::Arcane,
            TalismanKind::DragonEmpereur
            | TalismanKind::TroneDragon
            | TalismanKind::EtoileCeleste
            | TalismanKind::CoeurDeJade
            | TalismanKind::CopisteImperial
            | TalismanKind::MiroirImperial
            | TalismanKind::ElanSequence
            | TalismanKind::TransmutationReserve => TalismanCategory::Legendaire,
        }
    }

    pub fn unlock_condition(self) -> Option<UnlockCondition> {
        match self {
            TalismanKind::BourseJade => Some(UnlockCondition::Combo4),
            TalismanKind::EclatDeCristal => Some(UnlockCondition::ReachAct2),
            TalismanKind::BambouMillenaire => Some(UnlockCondition::ClassicMaster),
            TalismanKind::MiroirOr => Some(UnlockCondition::ReachAct3),
            TalismanKind::ClocheTriples => Some(UnlockCondition::Triplets3),
            TalismanKind::EclairJade => Some(UnlockCondition::SpeedPairs5),
            TalismanKind::HorlogeCeleste => Some(UnlockCondition::SpeedPairs5),
            TalismanKind::MasqueBouffon => Some(UnlockCondition::JokerPairs4),
            TalismanKind::LingotImperial => Some(UnlockCondition::Coins20),
            TalismanKind::PhenixCombo => Some(UnlockCondition::Combo6),
            TalismanKind::TroneDragon => Some(UnlockCondition::Move1000),
            TalismanKind::HarmonieElements => Some(UnlockCondition::Move2500),
            TalismanKind::CouronneChaos => Some(UnlockCondition::WinAscension),
            TalismanKind::EtoileCeleste => Some(UnlockCondition::Move6000),
            TalismanKind::EncreEternelle => Some(UnlockCondition::Combo10),
            TalismanKind::FourneauOr => Some(UnlockCondition::GoldPairs6),
            TalismanKind::GrimoireArcane => Some(UnlockCondition::CastSpells10),
            TalismanKind::CatalyseurRunique => Some(UnlockCondition::CastSpells10),
            TalismanKind::VideZen => Some(UnlockCondition::DefeatBosses3),
            TalismanKind::CoeurDeJade => Some(UnlockCondition::JadeHold4),
            TalismanKind::MiroirImperial => Some(UnlockCondition::ReachAct5Endless),
            TalismanKind::CopisteImperial => Some(UnlockCondition::Move15000),
            _ => None,
        }
    }

    pub fn is_unlocked(self, meta: &MetaProgress) -> bool {
        self.unlock_condition()
            .is_none_or(|c| c.is_unlocked(meta))
    }

    pub fn description_for_level(self, level: u8) -> String {
        let lv = level.clamp(1, 3);
        match (self, lv) {
            (TalismanKind::JadePur, 1) => "+25 Base sur Bambous & Cercles",
            (TalismanKind::JadePur, 2) => "+45 Base sur Bambous & Cercles",
            (TalismanKind::JadePur, _) => "+75 Base sur Bambous & Cercles",

            (TalismanKind::FlammeRouge, 1) => "+30 Base & +1 Mult sur Caracteres",
            (TalismanKind::FlammeRouge, 2) => "+50 Base & +2 Mult sur Caracteres",
            (TalismanKind::FlammeRouge, _) => "+80 Base & +3 Mult sur Caracteres",

            (TalismanKind::BoussoleOr, 1) => "+2 Mult sur Vents & Dragons",
            (TalismanKind::BoussoleOr, 2) => "+4 Mult sur Vents & Dragons",
            (TalismanKind::BoussoleOr, _) => "+7 Mult sur Vents & Dragons",

            (TalismanKind::CouronneSolaire, 1) => "+60 Base & +2 Mult sur Saisons",
            (TalismanKind::CouronneSolaire, 2) => "+100 Base & +4 Mult sur Saisons",
            (TalismanKind::CouronneSolaire, _) => "+150 Base & +6 Mult sur Saisons",

            (TalismanKind::SceauCombo, 1) => "Combo demarre a x2",
            (TalismanKind::SceauCombo, 2) => "Combo demarre a x3",
            (TalismanKind::SceauCombo, _) => "Combo demarre a x4",

            (TalismanKind::OeilSage, 1) => "+20 Base sur chaque paire",
            (TalismanKind::OeilSage, 2) => "+40 Base sur chaque paire",
            (TalismanKind::OeilSage, _) => "+70 Base sur chaque paire",

            (TalismanKind::DragonEmpereur, 1) => "x2 Mult sur Dragons & Saisons",
            (TalismanKind::DragonEmpereur, 2) => "x3 Mult sur Dragons & Saisons",
            (TalismanKind::DragonEmpereur, _) => "x4 Mult sur Dragons & Saisons",

            (TalismanKind::SablierZen, 1) => "x1.5 Mult si paire en < 3.5s",
            (TalismanKind::SablierZen, 2) => "x2.0 Mult si paire en < 3.5s",
            (TalismanKind::SablierZen, _) => "x2.5 Mult si paire en < 3.5s",

            (TalismanKind::BourseJade, 1) => "+1 Piece si Dragon/Saison ou Combo >= x4",
            (TalismanKind::BourseJade, 2) => "+2 Pieces si Dragon/Saison ou Combo >= x4",
            (TalismanKind::BourseJade, _) => "+3 Pieces si Dragon/Saison ou Combo >= x4",

            (TalismanKind::LotusPair, 1) => "+30 Base & +1 Mult sur chiffres pairs",
            (TalismanKind::LotusPair, 2) => "+55 Base & +2 Mult sur chiffres pairs",
            (TalismanKind::LotusPair, _) => "+90 Base & +3 Mult sur chiffres pairs",

            (TalismanKind::BambouMillenaire, 1) => "+40 Base & +2 Mult sur Bambous",
            (TalismanKind::BambouMillenaire, 2) => "+70 Base & +3 Mult sur Bambous",
            (TalismanKind::BambouMillenaire, _) => "+110 Base & +5 Mult sur Bambous",

            (TalismanKind::MiroirOr, 1) => "Paire OR: Base x1.5 & +1 Piece bonus",
            (TalismanKind::MiroirOr, 2) => "Paire OR: Base x2.0 & +2 Pieces bonus",
            (TalismanKind::MiroirOr, _) => "Paire OR: Base x2.5 & +3 Pieces bonus",

            (TalismanKind::ClocheTriples, 1) => "Trio: +60 Base & +3 Mult bonus",
            (TalismanKind::ClocheTriples, 2) => "Trio: +110 Base & +5 Mult bonus",
            (TalismanKind::ClocheTriples, _) => "Trio: +180 Base & +8 Mult bonus",

            (TalismanKind::EclairJade, 1) => "+35 Base & +2 Mult si paire < 3.0s",
            (TalismanKind::EclairJade, 2) => "+65 Base & +4 Mult si paire < 3.0s",
            (TalismanKind::EclairJade, _) => "+105 Base & +6 Mult si paire < 3.0s",

            (TalismanKind::MasqueBouffon, 1) => "+3 Mult par Joker dans le Sac",
            (TalismanKind::MasqueBouffon, 2) => "+5 Mult par Joker dans le Sac",
            (TalismanKind::MasqueBouffon, _) => "+8 Mult par Joker dans le Sac",

            (TalismanKind::LingotImperial, 1) => "+2 Base par Piece possedee",
            (TalismanKind::LingotImperial, 2) => "+4 Base par Piece possedee",
            (TalismanKind::LingotImperial, _) => "+6 Base par Piece possedee",

            (TalismanKind::PhenixCombo, 1) => "x2.0 Mult si Combo >= x5",
            (TalismanKind::PhenixCombo, 2) => "x2.5 Mult si Combo >= x5",
            (TalismanKind::PhenixCombo, _) => "x3.5 Mult si Combo >= x5",

            (TalismanKind::TroneDragon, 1) => "x2.5 Mult sur Dragon, Saison ou Trio",
            (TalismanKind::TroneDragon, 2) => "x3.5 Mult sur Dragon, Saison ou Trio",
            (TalismanKind::TroneDragon, _) => "x5.0 Mult sur Dragon, Saison ou Trio",

            (TalismanKind::CouronneChaos, 1) => "Joker: +1 Combo extra & x2.0 Mult",
            (TalismanKind::CouronneChaos, 2) => "Joker: +2 Combo extra & x2.5 Mult",
            (TalismanKind::CouronneChaos, _) => "Joker: +3 Combo extra & x3.0 Mult",

            (TalismanKind::EtoileCeleste, 1) => "x2 Mult sur TOUT (si >= 3 Talismans)",
            (TalismanKind::EtoileCeleste, 2) => "x3 Mult sur TOUT (si >= 3 Talismans)",
            (TalismanKind::EtoileCeleste, _) => "x4 Mult sur TOUT (si >= 3 Talismans)",

            (TalismanKind::PicDuNuage, 1) => "+30 Base par etage z (si z>=1)",
            (TalismanKind::PicDuNuage, 2) => "+55 Base par etage z (si z>=1)",
            (TalismanKind::PicDuNuage, _) => "+90 Base par etage z (si z>=1)",

            (TalismanKind::SagesseImpaire, 1) => "+30 Base & +1 Mult sur impairs (1,3,5,7,9)",
            (TalismanKind::SagesseImpaire, 2) => "+55 Base & +2 Mult sur impairs (1,3,5,7,9)",
            (TalismanKind::SagesseImpaire, _) => "+90 Base & +3 Mult sur impairs (1,3,5,7,9)",

            (TalismanKind::PrismeYinYang, 1) => "Changer famille: +4 Mult & x1.5 Mult",
            (TalismanKind::PrismeYinYang, 2) => "Changer famille: +7 Mult & x2.0 Mult",
            (TalismanKind::PrismeYinYang, _) => "Changer famille: +11 Mult & x2.5 Mult",

            (TalismanKind::EncreEternelle, 1) => "Combo>=3: gagne +8 Base permanent",
            (TalismanKind::EncreEternelle, 2) => "Combo>=3: gagne +14 Base permanent",
            (TalismanKind::EncreEternelle, _) => "Combo>=3: gagne +22 Base permanent",

            (TalismanKind::FourneauOr, 1) => "Tuile OR: gagne +1 Mult permanent",
            (TalismanKind::FourneauOr, 2) => "Tuile OR: gagne +2 Mult permanent",
            (TalismanKind::FourneauOr, _) => "Tuile OR: gagne +3 Mult permanent",

            (TalismanKind::GrimoireArcane, 1) => "+3 Mult par Sort lance dans la run",
            (TalismanKind::GrimoireArcane, 2) => "+5 Mult par Sort lance dans la run",
            (TalismanKind::GrimoireArcane, _) => "+8 Mult par Sort lance dans la run",

            (TalismanKind::CatalyseurRunique, 1) => "x2.0 Mult (si Sort lance) +1 Sort/Boss",
            (TalismanKind::CatalyseurRunique, 2) => "x2.5 Mult (si Sort lance) +1 Sort/Boss",
            (TalismanKind::CatalyseurRunique, _) => "x3.5 Mult (si Sort lance) +1 Sort/Boss",

            (TalismanKind::VideZen, 1) => "x1.35 Mult par emplacement Talisman vide",
            (TalismanKind::VideZen, 2) => "x1.60 Mult par emplacement Talisman vide",
            (TalismanKind::VideZen, _) => "x1.90 Mult par emplacement Talisman vide",

            (TalismanKind::CoeurDeJade, 1) => "x1.15 Mult PAR tuile Jade (max 6)",
            (TalismanKind::CoeurDeJade, 2) => "x1.25 Mult PAR tuile Jade (max 6)",
            (TalismanKind::CoeurDeJade, _) => "x1.35 Mult PAR tuile Jade (max 6)",

            (TalismanKind::CopisteImperial, _) => "Copie l'effet du Talisman juste a DROITE !",

            (TalismanKind::HarmonieElements, 1) => "+3 Mult par famille distincte jouee (manche)",
            (TalismanKind::HarmonieElements, 2) => "+5 Mult par famille distincte jouee (manche)",
            (TalismanKind::HarmonieElements, _) => "+8 Mult par famille distincte jouee (manche)",

            (TalismanKind::EclatDeCristal, 1) => "+40 Base & +1 Mult sur etages z>=2",
            (TalismanKind::EclatDeCristal, 2) => "+75 Base & +2 Mult sur etages z>=2",
            (TalismanKind::EclatDeCristal, _) => "+120 Base & +3 Mult sur etages z>=2",

            (TalismanKind::HorlogeCeleste, 1) => "Paire rapide (<3s): +1 Mult permanent",
            (TalismanKind::HorlogeCeleste, 2) => "Paire rapide (<3s): +2 Mult permanent",
            (TalismanKind::HorlogeCeleste, _) => "Paire rapide (<3s): +3 Mult permanent",

            (TalismanKind::MiroirImperial, 1) => "x1.8 Mult sur Boss ou paire Miroir/Vortex",
            (TalismanKind::MiroirImperial, 2) => "x2.4 Mult sur Boss ou paire Miroir/Vortex",
            (TalismanKind::MiroirImperial, _) => "x3.2 Mult sur Boss ou paire Miroir/Vortex",
            (TalismanKind::EclatBrise, 1) => "+0.4 xMult par tuile Verre brisee (run)",
            (TalismanKind::EclatBrise, 2) => "+0.6 xMult par tuile Verre brisee (run)",
            (TalismanKind::EclatBrise, _) => "+0.8 xMult par tuile Verre brisee (run)",
            (TalismanKind::CiseauxMoine, 1) => "+2 Mult par chiffre totalement purge du Sac",
            (TalismanKind::CiseauxMoine, 2) => "+3 Mult par chiffre totalement purge du Sac",
            (TalismanKind::CiseauxMoine, _) => "+5 Mult par chiffre totalement purge du Sac",
            (TalismanKind::ChaudronAlchimique, 1) => "+8 Base par tuile speciale dans le Sac",
            (TalismanKind::ChaudronAlchimique, 2) => "+14 Base par tuile speciale dans le Sac",
            (TalismanKind::ChaudronAlchimique, _) => "+22 Base par tuile speciale dans le Sac",
            (TalismanKind::ElanSequence, 1) => "+0.3 xMult par Sequence Imperiale reussie (run)",
            (TalismanKind::ElanSequence, 2) => "+0.5 xMult par Sequence Imperiale reussie (run)",
            (TalismanKind::ElanSequence, _) => "+0.8 xMult par Sequence Imperiale reussie (run)",
            (TalismanKind::CoffreElargi, 1) => "[Reserve] +1 slot Reserve (5) & +15 Base",
            (TalismanKind::CoffreElargi, 2) => "[Reserve] +2 slots Reserve (6) & +25 Base",
            (TalismanKind::CoffreElargi, _) => "[Reserve] +2 slots Reserve (6) & +40 Base",
            (TalismanKind::PatienceOr, 1) => "[Reserve] +2 Mult par tuile en Reserve",
            (TalismanKind::PatienceOr, 2) => "[Reserve] +4 Mult par tuile en Reserve",
            (TalismanKind::PatienceOr, _) => "[Reserve] +6 Mult par tuile en Reserve",
            (TalismanKind::EchoTampon, 1) => "[Reserve] x1.5 Mult sur paire depuis la Reserve",
            (TalismanKind::EchoTampon, 2) => "[Reserve] x2.0 Mult sur paire depuis la Reserve",
            (TalismanKind::EchoTampon, _) => "[Reserve] x2.5 Mult sur paire depuis la Reserve",
            (TalismanKind::TransmutationReserve, 1) => "[Reserve] 35% de dorer/verrer une tuile deposee",
            (TalismanKind::TransmutationReserve, 2) => "[Reserve] 55% de dorer/verrer une tuile deposee",
            (TalismanKind::TransmutationReserve, _) => "[Reserve] 80% de dorer/verrer une tuile deposee",
        }
        .to_string()
    }

    pub fn description(self) -> &'static str {
        match self {
            TalismanKind::JadePur => "+25 Base sur Bambous & Cercles",
            TalismanKind::FlammeRouge => "+30 Base & +1 Mult sur Caracteres",
            TalismanKind::BoussoleOr => "+2 Mult sur Vents & Dragons",
            TalismanKind::CouronneSolaire => "+60 Base & +2 Mult sur Saisons",
            TalismanKind::SceauCombo => "Combo demarre a x2",
            TalismanKind::OeilSage => "+20 Base sur chaque paire",
            TalismanKind::DragonEmpereur => "x2 Mult sur Dragons & Saisons",
            TalismanKind::SablierZen => "x1.5 Mult si paire en < 3.5s",
            TalismanKind::BourseJade => "+1 Piece si Dragon/Saison ou Combo >= x4",
            TalismanKind::LotusPair => "+30 Base & +1 Mult sur chiffres pairs",
            TalismanKind::BambouMillenaire => "+40 Base & +2 Mult sur Bambous",
            TalismanKind::MiroirOr => "Paire OR: Base x1.5 & +1 Piece",
            TalismanKind::ClocheTriples => "Trio: +60 Base & +3 Mult bonus",
            TalismanKind::EclairJade => "+35 Base & +2 Mult si paire < 3.0s",
            TalismanKind::MasqueBouffon => "+3 Mult par Joker dans le Sac",
            TalismanKind::LingotImperial => "+2 Base par Piece possedee",
            TalismanKind::PhenixCombo => "x2.0 Mult si Combo >= x5",
            TalismanKind::TroneDragon => "x2.5 Mult sur Dragon/Saison/Trio",
            TalismanKind::CouronneChaos => "Joker: +1 Combo extra & x2.0 Mult",
            TalismanKind::EtoileCeleste => "x2 Mult sur TOUT (si >= 3 Talismans)",
            TalismanKind::PicDuNuage => "+30 Base par etage z (si z>=1)",
            TalismanKind::SagesseImpaire => "+30 Base & +1 Mult sur impairs",
            TalismanKind::PrismeYinYang => "Changer famille: +4 Mult & x1.5",
            TalismanKind::EncreEternelle => "Combo>=3: +8 Base permanent",
            TalismanKind::FourneauOr => "Tuile OR: +1 Mult permanent",
            TalismanKind::GrimoireArcane => "+3 Mult par Sort lance (run)",
            TalismanKind::CatalyseurRunique => "x2 Mult si Sort lance +1 Sort/Boss",
            TalismanKind::VideZen => "x1.35 Mult par slot Talisman vide",
            TalismanKind::CoeurDeJade => "x1.15 Mult PAR tuile Jade (max 6)",
            TalismanKind::CopisteImperial => "Copie le Talisman juste a DROITE !",
            TalismanKind::HarmonieElements => "+3 Mult par famille jouee (manche)",
            TalismanKind::EclatDeCristal => "+40 Base & +1 Mult sur etages z>=2",
            TalismanKind::HorlogeCeleste => "Paire rapide: +1 Mult permanent",
            TalismanKind::MiroirImperial => "x1.8 Mult sur Boss ou Miroir/Vortex",
            TalismanKind::EclatBrise => "+0.4 xMult / Verre brise",
            TalismanKind::CiseauxMoine => "+2 Mult / chiffre purge",
            TalismanKind::ChaudronAlchimique => "+8 Base / tuile speciale",
            TalismanKind::ElanSequence => "+0.3 xMult / Sequence",
            TalismanKind::CoffreElargi => "[Reserve] +1 slot Reserve & +15 Base",
            TalismanKind::PatienceOr => "[Reserve] +2 Mult / tuile en Reserve",
            TalismanKind::EchoTampon => "[Reserve] x1.5 Mult sur paire Reserve",
            TalismanKind::TransmutationReserve => "[Reserve] 35% Or/Verre au depot",
        }
    }

    pub fn scaling_summary(self) -> &'static str {
        match self {
            TalismanKind::JadePur => "Niv.1: +25  |  Niv.2: +45  |  Niv.3: +75",
            TalismanKind::FlammeRouge => "Niv.1: +30/+1  |  Niv.2: +50/+2  |  Niv.3: +80/+3",
            TalismanKind::BoussoleOr => "Niv.1: +2M  |  Niv.2: +4M  |  Niv.3: +7M",
            TalismanKind::CouronneSolaire => "Niv.1: +60/+2  |  Niv.2: +100/+4  |  Niv.3: +150/+6",
            TalismanKind::SceauCombo => "Niv.1: x2  |  Niv.2: x3  |  Niv.3: x4",
            TalismanKind::OeilSage => "Niv.1: +20  |  Niv.2: +40  |  Niv.3: +70",
            TalismanKind::DragonEmpereur => "Niv.1: x2M  |  Niv.2: x3M  |  Niv.3: x4M",
            TalismanKind::SablierZen => "Niv.1: x1.5  |  Niv.2: x2.0  |  Niv.3: x2.5",
            TalismanKind::BourseJade => "Niv.1: +1P  |  Niv.2: +2P  |  Niv.3: +3P",
            TalismanKind::LotusPair => "Niv.1: +30/+1  |  Niv.2: +55/+2  |  Niv.3: +90/+3",
            TalismanKind::BambouMillenaire => "Niv.1: +40/+2  |  Niv.2: +70/+3  |  Niv.3: +110/+5",
            TalismanKind::MiroirOr => "Niv.1: x1.5/+1P  |  Niv.2: x2/+2P  |  Niv.3: x2.5/+3P",
            TalismanKind::ClocheTriples => "Niv.1: +60/+3  |  Niv.2: +110/+5  |  Niv.3: +180/+8",
            TalismanKind::EclairJade => "Niv.1: +35/+2  |  Niv.2: +65/+4  |  Niv.3: +105/+6",
            TalismanKind::MasqueBouffon => "Niv.1: +3M/J  |  Niv.2: +5M/J  |  Niv.3: +8M/J",
            TalismanKind::LingotImperial => "Niv.1: +2B/P  |  Niv.2: +4B/P  |  Niv.3: +6B/P",
            TalismanKind::PhenixCombo => "Niv.1: x2.0  |  Niv.2: x2.5  |  Niv.3: x3.5",
            TalismanKind::TroneDragon => "Niv.1: x2.5  |  Niv.2: x3.5  |  Niv.3: x5.0",
            TalismanKind::CouronneChaos => "Niv.1: +1/x2  |  Niv.2: +2/x2.5  |  Niv.3: +3/x3",
            TalismanKind::EtoileCeleste => "Niv.1: x2M  |  Niv.2: x3M  |  Niv.3: x4M",
            TalismanKind::PicDuNuage => "Niv.1: +30/z  |  Niv.2: +55/z  |  Niv.3: +90/z",
            TalismanKind::SagesseImpaire => "Niv.1: +30/+1  |  Niv.2: +55/+2  |  Niv.3: +90/+3",
            TalismanKind::PrismeYinYang => "Niv.1: +4/x1.5  |  Niv.2: +7/x2  |  Niv.3: +11/x2.5",
            TalismanKind::EncreEternelle => "Niv.1: +8B+  |  Niv.2: +14B+  |  Niv.3: +22B+",
            TalismanKind::FourneauOr => "Niv.1: +1M+  |  Niv.2: +2M+  |  Niv.3: +3M+",
            TalismanKind::GrimoireArcane => "Niv.1: +3M/S  |  Niv.2: +5M/S  |  Niv.3: +8M/S",
            TalismanKind::CatalyseurRunique => "Niv.1: x2.0  |  Niv.2: x2.5  |  Niv.3: x3.5",
            TalismanKind::VideZen => "Niv.1: x1.35^v  |  Niv.2: x1.6^v  |  Niv.3: x1.9^v",
            TalismanKind::CoeurDeJade => "Niv.1: x1.15^j  |  Niv.2: x1.25^j  |  Niv.3: x1.35^j",
            TalismanKind::CopisteImperial => "Utilise le max(Niv.) entre Copiste et droite",
            TalismanKind::HarmonieElements => "Niv.1: +3M/fam  |  Niv.2: +5M/fam  |  Niv.3: +8M/fam",
            TalismanKind::EclatDeCristal => "Niv.1: +40/+1  |  Niv.2: +75/+2  |  Niv.3: +120/+3",
            TalismanKind::HorlogeCeleste => "Niv.1: +1M+  |  Niv.2: +2M+  |  Niv.3: +3M+",
            TalismanKind::MiroirImperial => "Niv.1: x1.8  |  Niv.2: x2.4  |  Niv.3: x3.2",
            TalismanKind::EclatBrise => "Niv.1: +0.4x  |  Niv.2: +0.6x  |  Niv.3: +0.8x / Verre brise",
            TalismanKind::CiseauxMoine => "Niv.1: +2M  |  Niv.2: +3M  |  Niv.3: +5M / chiffre purge",
            TalismanKind::ChaudronAlchimique => "Niv.1: +8B  |  Niv.2: +14B  |  Niv.3: +22B / tuile speciale",
            TalismanKind::ElanSequence => "Niv.1: +0.3x  |  Niv.2: +0.5x  |  Niv.3: +0.8x / Sequence",
            TalismanKind::CoffreElargi => "Niv.1: 5 slots +15B  |  Niv.2: 6 slots +25B  |  Niv.3: 6 slots +40B",
            TalismanKind::PatienceOr => "Niv.1: +2M  |  Niv.2: +4M  |  Niv.3: +6M / tuile en Reserve",
            TalismanKind::EchoTampon => "Niv.1: x1.5  |  Niv.2: x2.0  |  Niv.3: x2.5 sur paire Reserve",
            TalismanKind::TransmutationReserve => "Niv.1: 35%  |  Niv.2: 55%  |  Niv.3: 80% Or ou Verre au depot",
        }
    }

    pub fn detailed_tip(self) -> &'static str {
        match self {
            TalismanKind::JadePur => "Ideal avec un Sac oriente Bambous ou Cercles et les tuiles d'Or.",
            TalismanKind::FlammeRouge => "Transforme les Caracteres rouges en machine a points rapide.",
            TalismanKind::BoussoleOr => "Synergise enormement avec le Sceau d'Harmonie (Vents + Dragons).",
            TalismanKind::CouronneSolaire => "Les Saisons valent deja 50 pts chacune : un enorme pic de score !",
            TalismanKind::SceauCombo => "Meme en changeant de famille, votre multiplicateur demarre tres haut.",
            TalismanKind::OeilSage => "Bonus fiable sur toutes les paires, excellent en debut de run.",
            TalismanKind::DragonEmpereur => "Multiplicateur x2 a x4 crucial pour franchir l'Acte 4 et l'Infini.",
            TalismanKind::SablierZen => "Jouez vite entre deux paires pour multiplier tout votre score.",
            TalismanKind::BourseJade => "Recompense les combos x4+ et les tuiles nobles pour financer la Boutique.",
            TalismanKind::LotusPair => "S'applique aux tuiles 2, 4, 6 et 8 (Bambous, Cercles, Caracteres).",
            TalismanKind::BambouMillenaire => "Parfait avec le starter Foret de Jade pour empiler les Bambous !",
            TalismanKind::MiroirOr => "Ameliorez vos tuiles en OR pour transformer chaque paire en jackpot.",
            TalismanKind::ClocheTriples => "Explosif avec le Sceau du Trio et le starter Trio d'Or.",
            TalismanKind::EclairJade => "Active le chrono de vitesse et recompense un rythme dynamique.",
            TalismanKind::MasqueBouffon => "Plus vous ajoutez de Jokers dans le Sac, plus chaque paire explose !",
            TalismanKind::LingotImperial => "Conservez vos Pieces au lieu de tout depenser pour booster chaque coup.",
            TalismanKind::PhenixCombo => "Couplage devastateur avec Sceau du Combo et Harmonie.",
            TalismanKind::TroneDragon => "Le pilier des records de score dans les Actes 4 et Infini.",
            TalismanKind::CouronneChaos => "Fait de chaque Joker une bombe de multiplicateur et de combo.",
            TalismanKind::EtoileCeleste => "Recompense ultime : multiplie TOUS vos coups des 3 Talismans actifs.",
            TalismanKind::PicDuNuage => "Synergie parfaite avec le Sceau du Sommet sur les etages hauts !",
            TalismanKind::SagesseImpaire => "Complementaire au Lotus des Pairs pour couvrir les tuiles 1, 3, 5, 7, 9.",
            TalismanKind::PrismeYinYang => "Permet de jouer librement sans rester enferme dans une seule couleur !",
            TalismanKind::EncreEternelle => "Grossit pour TOUTE la run des que vous enchainez des combos !",
            TalismanKind::FourneauOr => "Plus vous forgez de tuiles OR (Sorts/Sceau Forge), plus le Mult explose !",
            TalismanKind::GrimoireArcane => "Chaque Sort lance renforce definitivement tous vos coups futurs.",
            TalismanKind::CatalyseurRunique => "Genere un Sort gratuit apres chaque Boss vaincu !",
            TalismanKind::VideZen => "Playstyle minimaliste : vendre vos petits Talismans multiplie la puissance !",
            TalismanKind::CoeurDeJade => "Equilibre a x1.15-x1.35 par tuile Jade (max 6) : reste monstrueux !",
            TalismanKind::CopisteImperial => "Reorganisez vos Talismans pour copier votre plus gros multiplicateur !",
            TalismanKind::HarmonieElements => "Synergie parfaite avec Prisme Yin-Yang : recompense la variete !",
            TalismanKind::EclatDeCristal => "Se combine a merveille avec Pic du Nuage et Sceau du Sommet !",
            TalismanKind::HorlogeCeleste => "Couplage redoutable avec Eclair de Jade et Sablier du Vent.",
            TalismanKind::MiroirImperial => "La terreur des Boss et le roi des combos Miroir / Vortex !",
            TalismanKind::EclatBrise => "Chaque tuile Verre brisee renforce definitivement ce Talisman pour toute la run.",
            TalismanKind::CiseauxMoine => "Purgez des chiffres dans l'Atelier du Sac pour faire exploser votre Mult.",
            TalismanKind::ChaudronAlchimique => "Cumulez Or, Jade, Verre, Bombe et Prisme dans votre Sac pour un Base massif.",
            TalismanKind::ElanSequence => "Completez des Sequences Imperiales en haut du plateau pour scaler en xMult !",
            TalismanKind::CoffreElargi => "Exclusif au Set La Reserve : agrandit votre tampon jusqu'a 6 tuiles.",
            TalismanKind::PatienceOr => "Exclusif au Set La Reserve : gardez des tuiles en tampon pour gonfler le Mult !",
            TalismanKind::EchoTampon => "Exclusif au Set La Reserve : faites vos paires via la Reserve pour multiplier !",
            TalismanKind::TransmutationReserve => "Exclusif au Set La Reserve : transforme les tuiles deposees en Or ou Verre !",
        }
    }

    pub fn accent(self) -> Color {
        match self {
            TalismanKind::JadePur => Color::from_rgba(36, 168, 92, 255),
            TalismanKind::FlammeRouge => Color::from_rgba(212, 52, 52, 255),
            TalismanKind::BoussoleOr => Color::from_rgba(214, 158, 32, 255),
            TalismanKind::CouronneSolaire => Color::from_rgba(235, 178, 28, 255),
            TalismanKind::SceauCombo => Color::from_rgba(64, 148, 224, 255),
            TalismanKind::OeilSage => Color::from_rgba(164, 88, 210, 255),
            TalismanKind::DragonEmpereur => Color::from_rgba(218, 48, 128, 255),
            TalismanKind::SablierZen => Color::from_rgba(44, 192, 186, 255),
            TalismanKind::BourseJade => Color::from_rgba(112, 196, 86, 255),
            TalismanKind::LotusPair => Color::from_rgba(228, 122, 164, 255),
            TalismanKind::BambouMillenaire => Color::from_rgba(28, 142, 72, 255),
            TalismanKind::MiroirOr => Color::from_rgba(238, 192, 52, 255),
            TalismanKind::ClocheTriples => Color::from_rgba(224, 92, 68, 255),
            TalismanKind::EclairJade => Color::from_rgba(36, 214, 176, 255),
            TalismanKind::MasqueBouffon => Color::from_rgba(176, 72, 226, 255),
            TalismanKind::LingotImperial => Color::from_rgba(248, 168, 38, 255),
            TalismanKind::PhenixCombo => Color::from_rgba(248, 92, 42, 255),
            TalismanKind::TroneDragon => Color::from_rgba(238, 56, 98, 255),
            TalismanKind::CouronneChaos => Color::from_rgba(196, 62, 238, 255),
            TalismanKind::EtoileCeleste => Color::from_rgba(255, 212, 68, 255),
            TalismanKind::PicDuNuage => Color::from_rgba(88, 188, 168, 255),
            TalismanKind::SagesseImpaire => Color::from_rgba(228, 168, 52, 255),
            TalismanKind::PrismeYinYang => Color::from_rgba(156, 118, 242, 255),
            TalismanKind::EncreEternelle => Color::from_rgba(78, 108, 184, 255),
            TalismanKind::FourneauOr => Color::from_rgba(242, 118, 42, 255),
            TalismanKind::GrimoireArcane => Color::from_rgba(116, 112, 248, 255),
            TalismanKind::CatalyseurRunique => Color::from_rgba(78, 218, 236, 255),
            TalismanKind::VideZen => Color::from_rgba(182, 194, 214, 255),
            TalismanKind::CoeurDeJade => Color::from_rgba(48, 224, 134, 255),
            TalismanKind::CopisteImperial => Color::from_rgba(255, 224, 92, 255),
            TalismanKind::HarmonieElements => Color::from_rgba(232, 118, 92, 255),
            TalismanKind::EclatDeCristal => Color::from_rgba(98, 228, 255, 255),
            TalismanKind::HorlogeCeleste => Color::from_rgba(128, 196, 255, 255),
            TalismanKind::MiroirImperial => Color::from_rgba(224, 148, 255, 255),
            TalismanKind::EclatBrise => Color::from_rgba(122, 232, 255, 255),
            TalismanKind::CiseauxMoine => Color::from_rgba(232, 168, 92, 255),
            TalismanKind::ChaudronAlchimique => Color::from_rgba(186, 124, 248, 255),
            TalismanKind::ElanSequence => Color::from_rgba(255, 214, 78, 255),
            TalismanKind::CoffreElargi => Color::from_rgba(116, 214, 178, 255),
            TalismanKind::PatienceOr => Color::from_rgba(248, 206, 78, 255),
            TalismanKind::EchoTampon => Color::from_rgba(182, 134, 255, 255),
            TalismanKind::TransmutationReserve => Color::from_rgba(118, 232, 255, 255),
        }
    }
}

/// Rule-bending seals inspired by Cursed Words Stamps (max 2 active).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RuleSealKind {
    // Original 4 (IDs 0..=3 preserved)
    Sommet,
    Harmonie,
    Miroir,
    Trio,
    // 4 Expanded Seals (IDs 4..=7)
    Cascade,
    Souverain,
    Alchimie,
    EchoJoker,
    // 4 New Arcane & Rule Seals (IDs 8..=11)
    SceauArcane,
    SceauVortex,
    SceauEternite,
    SceauForge,
    // 2 New Symbiosis Seals (IDs 12..=13)
    SceauResonance,
    SceauAurore,
}

impl RuleSealKind {
    pub fn all() -> [RuleSealKind; 14] {
        [
            RuleSealKind::Sommet,
            RuleSealKind::Harmonie,
            RuleSealKind::Miroir,
            RuleSealKind::Trio,
            RuleSealKind::Cascade,
            RuleSealKind::Souverain,
            RuleSealKind::Alchimie,
            RuleSealKind::EchoJoker,
            RuleSealKind::SceauArcane,
            RuleSealKind::SceauVortex,
            RuleSealKind::SceauEternite,
            RuleSealKind::SceauForge,
            RuleSealKind::SceauResonance,
            RuleSealKind::SceauAurore,
        ]
    }

    pub fn rarity(self) -> CardRarity {
        match self {
            RuleSealKind::Sommet | RuleSealKind::Harmonie => CardRarity::Rare,
            RuleSealKind::Miroir | RuleSealKind::Trio => CardRarity::Epique,
            RuleSealKind::Cascade | RuleSealKind::Souverain => CardRarity::Rare,
            RuleSealKind::Alchimie | RuleSealKind::EchoJoker => CardRarity::Epique,
            RuleSealKind::SceauArcane | RuleSealKind::SceauVortex => CardRarity::Epique,
            RuleSealKind::SceauEternite
            | RuleSealKind::SceauForge
            | RuleSealKind::SceauResonance
            | RuleSealKind::SceauAurore => CardRarity::Legendaire,
        }
    }

    pub fn unlock_condition(self) -> Option<UnlockCondition> {
        match self {
            RuleSealKind::Souverain => Some(UnlockCondition::ClassicMaster),
            RuleSealKind::Alchimie => Some(UnlockCondition::ReachAct3),
            RuleSealKind::EchoJoker => Some(UnlockCondition::Triplets3),
            RuleSealKind::SceauEternite => Some(UnlockCondition::Combo10),
            RuleSealKind::SceauForge => Some(UnlockCondition::GoldPairs6),
            RuleSealKind::SceauResonance => Some(UnlockCondition::Move6000),
            RuleSealKind::SceauAurore => Some(UnlockCondition::WinAscension),
            _ => None,
        }
    }

    pub fn is_unlocked(self, meta: &MetaProgress) -> bool {
        self.unlock_condition()
            .is_none_or(|c| c.is_unlocked(meta))
    }

    pub fn index(self) -> usize {
        match self {
            RuleSealKind::Sommet => 0,
            RuleSealKind::Harmonie => 1,
            RuleSealKind::Miroir => 2,
            RuleSealKind::Trio => 3,
            RuleSealKind::Cascade => 4,
            RuleSealKind::Souverain => 5,
            RuleSealKind::Alchimie => 6,
            RuleSealKind::EchoJoker => 7,
            RuleSealKind::SceauArcane => 8,
            RuleSealKind::SceauVortex => 9,
            RuleSealKind::SceauEternite => 10,
            RuleSealKind::SceauForge => 11,
            RuleSealKind::SceauResonance => 12,
            RuleSealKind::SceauAurore => 13,
        }
    }

    pub fn sell_value(self) -> i32 {
        (self.rarity().base_price() / 2).max(3)
    }

    pub fn effect_badge(self) -> &'static str {
        match self {
            RuleSealKind::Sommet => "+2Mz2",
            RuleSealKind::Harmonie => "V+D",
            RuleSealKind::Miroir => "MIR",
            RuleSealKind::Trio => "x3T",
            RuleSealKind::Cascade => "+M/cp",
            RuleSealKind::Souverain => "1/9M",
            RuleSealKind::Alchimie => "ORx1.5",
            RuleSealKind::EchoJoker => "JKx1.5",
            RuleSealKind::SceauArcane => "3SRT",
            RuleSealKind::SceauVortex => "+/-1",
            RuleSealKind::SceauEternite => "CMB/2",
            RuleSealKind::SceauForge => "FRG3",
            RuleSealKind::SceauResonance => "ECHO!",
            RuleSealKind::SceauAurore => "AURx2",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            RuleSealKind::Sommet => "Sceau du Sommet",
            RuleSealKind::Harmonie => "Sceau d'Harmonie",
            RuleSealKind::Miroir => "Sceau du Miroir",
            RuleSealKind::Trio => "Sceau du Trio",
            RuleSealKind::Cascade => "Sceau de Cascade",
            RuleSealKind::Souverain => "Sceau Souverain",
            RuleSealKind::Alchimie => "Sceau d'Alchimie",
            RuleSealKind::EchoJoker => "Echo du Joker",
            RuleSealKind::SceauArcane => "Sceau des Arcanes",
            RuleSealKind::SceauVortex => "Sceau du Vortex",
            RuleSealKind::SceauEternite => "Sceau d'Eternite",
            RuleSealKind::SceauForge => "Sceau de la Forge",
            RuleSealKind::SceauResonance => "Sceau de Resonance",
            RuleSealKind::SceauAurore => "Sceau de l'Aurore",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            RuleSealKind::Sommet => "+2 Mult si tuile en hauteur (z>=2)",
            RuleSealKind::Harmonie => "Vents & Dragons meme famille combo",
            RuleSealKind::Miroir => "Memes chiffres compatibles entre familles",
            RuleSealKind::Trio => "Auto-triple libre pour x3 Mult !",
            RuleSealKind::Cascade => "+1 Mult par paire sans melanger (max +10)",
            RuleSealKind::Souverain => "+45 Base & +2 Mult sur paires 1 ou 9",
            RuleSealKind::Alchimie => "Paires Or/Jade: +2P et x1.5 Mult",
            RuleSealKind::EchoJoker => "Paire avec Joker: +40 Base & x1.5 Mult",
            RuleSealKind::SceauArcane => "+1 emplacement Sort (max 3) & -2 P/Sort",
            RuleSealKind::SceauVortex => "Chiffres voisins (+/-1) meme famille OK !",
            RuleSealKind::SceauEternite => "Changer famille reduit Combo de moitie",
            RuleSealKind::SceauForge => "Toutes les 3 paires: 1 tuile OR & x1.5 Mult",
            RuleSealKind::SceauResonance => "Redeclenche votre dernier Talisman (droite) !",
            RuleSealKind::SceauAurore => "3 premieres paires/manche: +60B & x2 Mult",
        }
    }

    pub fn detailed_tip(self) -> &'static str {
        match self {
            RuleSealKind::Sommet => "Priorisez les couches superieures de la pyramide des le debut de la manche.",
            RuleSealKind::Harmonie => "Enchainez librement Vents et Dragons sans jamais casser votre multiplicateur.",
            RuleSealKind::Miroir => "Un 7 Bambou peut s'associer a un 7 Cercle ou 7 Caractere !",
            RuleSealKind::Trio => "Si une 3e tuile identique est libre, elle disparait aussi et multiplie le Mult par 3.",
            RuleSealKind::Cascade => "Jouez proprement sans utiliser Melanger pour grimper jusqu'a +10 Mult gratuit.",
            RuleSealKind::Souverain => "Valorise les extremites nobles (1 Grue/Lotus et 9) de chaque famille.",
            RuleSealKind::Alchimie => "Transforme tout Sac enrichi en Or ou en Jade en moteur economique et multiplicatif.",
            RuleSealKind::EchoJoker => "Incroyable en synergie avec Masque du Bouffon et Couronne du Chaos.",
            RuleSealKind::SceauArcane => "Indispensable pour les builds Grimoire Arcane & Catalyseur Runique.",
            RuleSealKind::SceauVortex => "Un 3 Bambou s'associe a un 2 ou 4 Bambou : combos infinis !",
            RuleSealKind::SceauEternite => "Conserve vos enormes series meme quand le plateau force un virage.",
            RuleSealKind::SceauForge => "Dore le plateau gratuitement tout en nourrissant Fourneau d'Or.",
            RuleSealKind::SceauResonance => "Placez votre meilleur xMult tout a DROITE pour le declencher 2 fois !",
            RuleSealKind::SceauAurore => "Permet de pulveriser une manche en quelques secondes des l'ouverture !",
        }
    }

    pub fn accent(self) -> Color {
        match self {
            RuleSealKind::Sommet => Color::from_rgba(196, 128, 36, 255),
            RuleSealKind::Harmonie => Color::from_rgba(64, 152, 198, 255),
            RuleSealKind::Miroir => Color::from_rgba(136, 98, 212, 255),
            RuleSealKind::Trio => Color::from_rgba(218, 72, 92, 255),
            RuleSealKind::Cascade => Color::from_rgba(44, 178, 168, 255),
            RuleSealKind::Souverain => Color::from_rgba(232, 186, 56, 255),
            RuleSealKind::Alchimie => Color::from_rgba(78, 208, 108, 255),
            RuleSealKind::EchoJoker => Color::from_rgba(198, 86, 224, 255),
            RuleSealKind::SceauArcane => Color::from_rgba(128, 134, 252, 255),
            RuleSealKind::SceauVortex => Color::from_rgba(52, 218, 232, 255),
            RuleSealKind::SceauEternite => Color::from_rgba(248, 188, 72, 255),
            RuleSealKind::SceauForge => Color::from_rgba(248, 108, 52, 255),
            RuleSealKind::SceauResonance => Color::from_rgba(255, 214, 92, 255),
            RuleSealKind::SceauAurore => Color::from_rgba(255, 162, 68, 255),
        }
    }
}

/// Act Boss encounter rules (Round 3 of every Act).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BossKind {
    BrouillardJade,
    VentContraire(Suit),
    TaxeImperiale,
    CoupureCombo,
    /// Disables all Joker wildcard matching on this Boss!
    OeilDeVerite,
    /// Disables all passive Talismans on this Boss!
    SceauDuSilence,
    /// Devours a random suit pair every 3 moves (2 in Phase 2)!
    DevoreurFamille,
}

impl BossKind {
    pub fn title(self) -> &'static str {
        match self {
            BossKind::BrouillardJade => "BOSS: Brouillard de Jade",
            BossKind::VentContraire(_) => "BOSS: Vent Contraire",
            BossKind::TaxeImperiale => "BOSS: Taxe Imperiale",
            BossKind::CoupureCombo => "BOSS: Coupure de Combo",
            BossKind::OeilDeVerite => "BOSS: Oeil de Verite",
            BossKind::SceauDuSilence => "BOSS: Sceau du Silence",
            BossKind::DevoreurFamille => "BOSS: Le Devoreur",
        }
    }

    pub fn persona_name(self) -> &'static str {
        match self {
            BossKind::BrouillardJade => "Kurogiri",
            BossKind::VentContraire(_) => "Fujin",
            BossKind::TaxeImperiale => "Shogun d'Or",
            BossKind::CoupureCombo => "Kitsune",
            BossKind::OeilDeVerite => "Juge de Verite",
            BossKind::SceauDuSilence => "Moine du Silence",
            BossKind::DevoreurFamille => "Kuro le Devoreur",
        }
    }

    pub fn persona_role(self) -> &'static str {
        match self {
            BossKind::BrouillardJade => "Maitre du Brouillard",
            BossKind::VentContraire(_) => "Esprit des Vents",
            BossKind::TaxeImperiale => "Collecteur Imperial",
            BossKind::CoupureCombo => "Renard Coupe-Combo",
            BossKind::OeilDeVerite => "Oeil Inflexible",
            BossKind::SceauDuSilence => "Gardien Muet",
            BossKind::DevoreurFamille => "Rongeur de Familles",
        }
    }

    pub fn aura_color(self) -> Color {
        match self {
            BossKind::BrouillardJade => Color::from_rgba(64, 198, 138, 255),
            BossKind::VentContraire(_) => Color::from_rgba(92, 188, 232, 255),
            BossKind::TaxeImperiale => Color::from_rgba(236, 178, 52, 255),
            BossKind::CoupureCombo => Color::from_rgba(218, 92, 212, 255),
            BossKind::OeilDeVerite => Color::from_rgba(248, 214, 96, 255),
            BossKind::SceauDuSilence => Color::from_rgba(164, 118, 214, 255),
            BossKind::DevoreurFamille => Color::from_rgba(236, 68, 86, 255),
        }
    }

    pub fn taunt_intro(self) -> &'static str {
        match self {
            BossKind::BrouillardJade => "\"Mes brumes cachent tes fondations...\"",
            BossKind::VentContraire(_) => "\"La tempete eteint une de tes familles.\"",
            BossKind::TaxeImperiale => "\"Chaque melange enrichira mon coffre.\"",
            BossKind::CoupureCombo => "\"Un seul faux pas et je coupe ta serie !\"",
            BossKind::OeilDeVerite => "\"Tes Jokers ne peuvent pas me tromper.\"",
            BossKind::SceauDuSilence => "\"Silence absolu : tes Talismans dorment.\"",
            BossKind::DevoreurFamille => "\"Je vais devorer tes familles une par une !\"",
        }
    }

    pub fn taunt_trigger(self) -> &'static str {
        match self {
            BossKind::BrouillardJade => "\"Perds-toi dans la brume de jade...\"",
            BossKind::VentContraire(_) => "\"Souffle contraire ! Zero point de base.\"",
            BossKind::TaxeImperiale => "\"3 Pieces pour l'Empereur, merci !\"",
            BossKind::CoupureCombo => "\"Haha ! -40 pts sur ton changement !\"",
            BossKind::OeilDeVerite => "\"Illusion brisee ! Joker neutralise.\"",
            BossKind::SceauDuSilence => "\"Tes charmes restent muets ici.\"",
            BossKind::DevoreurFamille => "\"Miam ! Une paire de moins sur ton plateau !\"",
        }
    }

    pub fn taunt_hurt(self) -> &'static str {
        match self {
            BossKind::BrouillardJade => "\"Ma brume se dechire...\"",
            BossKind::VentContraire(_) => "\"Un vent si fort contre moi ?!\"",
            BossKind::TaxeImperiale => "\"Mon tresor vacille...\"",
            BossKind::CoupureCombo => "\"Aie ! Tu enchaines trop vite !\"",
            BossKind::OeilDeVerite => "\"Impossible ! Une telle purete...\"",
            BossKind::SceauDuSilence => "\"Ton pouvoir depasse le silence !\"",
            BossKind::DevoreurFamille => "\"Impossible... tu scores plus vite que ma faim !\"",
        }
    }

    pub fn description(self) -> String {
        match self {
            BossKind::BrouillardJade => "Tuiles du bas (z=0) cachees si bloquees".to_string(),
            BossKind::VentContraire(s) => format!("{} rapportent 0 Base (combo OK)", s.label()),
            BossKind::TaxeImperiale => "Melanger coute 3 Pieces".to_string(),
            BossKind::CoupureCombo => "Changer de famille retire 40 pts".to_string(),
            BossKind::OeilDeVerite => "Jokers neutralises (aucun effet Joker)".to_string(),
            BossKind::SceauDuSilence => "Desactive la moitie gauche de vos Talismans !".to_string(),
            BossKind::DevoreurFamille => {
                "Detruit une paire d'une famille aleatoire tous les 3 coups (2 en Phase 2) !"
                    .to_string()
            }
        }
    }
}

/// Persistent meta progression tracking unlocks, wins, records, Journey level, Daily streak, and collection.
#[derive(Clone, Debug)]
pub struct MetaProgress {
    pub classic_wins: usize,
    pub classic_preset_wins: [usize; 12],
    pub classic_preset_best_secs: [u32; 12],
    pub classic_journey_level: usize,
    pub classic_journey_best_secs: u32,
    pub classic_purist_stars: usize,
    pub daily_last_day: u64,
    pub daily_streak: usize,
    pub daily_best_secs: u32,
    pub ascension_wins: usize,
    pub best_act: usize,
    pub best_combo: i32,
    pub best_single_move: i64,
    pub total_joker_pairs: usize,
    pub total_triplets: usize,
    pub best_coins: i32,
    pub total_speed_pairs: usize,
    pub total_spells_cast: usize,
    pub total_gold_pairs: usize,
    pub best_jade_held: usize,
    pub total_bosses_defeated: usize,
    pub boss_defeat_counts: [usize; 7],
    pub boss_best_scores: [i64; 7],
    pub seen_talismans: Vec<TalismanKind>,
    pub seen_seals: Vec<RuleSealKind>,
    pub seen_spells: Vec<SpellKind>,
    pub seen_boss_ids: Vec<u8>,
    pub ascension_tutorial_done: bool,
}

impl Default for MetaProgress {
    fn default() -> Self {
        Self {
            classic_wins: 0,
            classic_preset_wins: [0; 12],
            classic_preset_best_secs: [0; 12],
            classic_journey_level: 1,
            classic_journey_best_secs: 0,
            classic_purist_stars: 0,
            daily_last_day: 0,
            daily_streak: 0,
            daily_best_secs: 0,
            ascension_wins: 0,
            best_act: 1,
            best_combo: 0,
            best_single_move: 0,
            total_joker_pairs: 0,
            total_triplets: 0,
            best_coins: 0,
            total_speed_pairs: 0,
            total_spells_cast: 0,
            total_gold_pairs: 0,
            best_jade_held: 0,
            total_bosses_defeated: 0,
            boss_defeat_counts: [0; 7],
            boss_best_scores: [0; 7],
            seen_talismans: Vec::new(),
            seen_seals: Vec::new(),
            seen_spells: Vec::new(),
            seen_boss_ids: Vec::new(),
            ascension_tutorial_done: false,
        }
    }
}

impl MetaProgress {
    pub fn boss_id(boss: BossKind) -> u8 {
        match boss {
            BossKind::BrouillardJade => 0,
            BossKind::VentContraire(_) => 1,
            BossKind::TaxeImperiale => 2,
            BossKind::CoupureCombo => 3,
            BossKind::OeilDeVerite => 4,
            BossKind::SceauDuSilence => 5,
            BossKind::DevoreurFamille => 6,
        }
    }

    pub fn mark_talisman(&mut self, t: TalismanKind) {
        if !self.seen_talismans.contains(&t) {
            self.seen_talismans.push(t);
        }
    }

    pub fn mark_seal(&mut self, s: RuleSealKind) {
        if !self.seen_seals.contains(&s) {
            self.seen_seals.push(s);
        }
    }

    pub fn mark_spell(&mut self, sp: SpellKind) {
        if !self.seen_spells.contains(&sp) {
            self.seen_spells.push(sp);
        }
    }

    pub fn mark_boss(&mut self, boss: BossKind) {
        let id = Self::boss_id(boss);
        if !self.seen_boss_ids.contains(&id) {
            self.seen_boss_ids.push(id);
        }
    }

    pub fn record_boss_defeat(&mut self, boss: BossKind, score: i64) {
        let id = Self::boss_id(boss) as usize;
        self.total_bosses_defeated += 1;
        if id < 6 {
            self.boss_defeat_counts[id] += 1;
            self.boss_best_scores[id] = self.boss_best_scores[id].max(score);
        }
        self.mark_boss(boss);
    }

    pub fn boss_defeats(&self, id: u8) -> usize {
        self.boss_defeat_counts.get(id as usize).copied().unwrap_or(0)
    }

    pub fn boss_best_score(&self, id: u8) -> i64 {
        self.boss_best_scores.get(id as usize).copied().unwrap_or(0)
    }

    pub fn unique_bosses_defeated(&self) -> usize {
        self.boss_defeat_counts.iter().filter(|&&n| n > 0).count()
    }

    pub fn has_boss(&self, id: u8) -> bool {
        self.seen_boss_ids.contains(&id)
    }

    pub fn total_codex_seen(&self) -> usize {
        let unlocked_fx = ScoreEffectTier::all()
            .into_iter()
            .filter(|e| e.is_unlocked(self))
            .count();
        self.seen_talismans.len()
            + self.seen_seals.len()
            + self.seen_spells.len()
            + unlocked_fx
            + self.seen_boss_ids.len()
            + SpecialTileCodex::all().len()
    }

    pub fn total_codex_count() -> usize {
        TalismanKind::all().len()
            + RuleSealKind::all().len()
            + SpellKind::all().len()
            + ScoreEffectTier::all().len()
            + 7
            + SpecialTileCodex::all().len()
    }

    pub fn unlocked_condition_count(&self) -> usize {
        UnlockCondition::all()
            .into_iter()
            .filter(|c| c.is_unlocked(self))
            .count()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CollectionItem {
    Talisman(TalismanKind),
    Seal(RuleSealKind),
    Spell(SpellKind),
    Effect(ScoreEffectTier),
    SpecialTile(SpecialTileCodex),
    Boss(u8),
}

/// Permanent run-wide structural upgrades ("Bons Imperiaux" / Vouchers), 1 offered per Act.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RunVoucher {
    EtalageRoyal,
    AutelElargi,
    CeintureMaitre,
    BourseMarchand,
}

impl RunVoucher {
    pub fn all() -> [RunVoucher; 4] {
        [
            RunVoucher::EtalageRoyal,
            RunVoucher::AutelElargi,
            RunVoucher::CeintureMaitre,
            RunVoucher::BourseMarchand,
        ]
    }

    pub fn key(self) -> &'static str {
        match self {
            RunVoucher::EtalageRoyal => "EtalageRoyal",
            RunVoucher::AutelElargi => "AutelElargi",
            RunVoucher::CeintureMaitre => "CeintureMaitre",
            RunVoucher::BourseMarchand => "BourseMarchand",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        match key.trim() {
            "EtalageRoyal" => Some(RunVoucher::EtalageRoyal),
            "AutelElargi" => Some(RunVoucher::AutelElargi),
            "CeintureMaitre" => Some(RunVoucher::CeintureMaitre),
            "BourseMarchand" => Some(RunVoucher::BourseMarchand),
            _ => None,
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            RunVoucher::EtalageRoyal => "Etalage Royal",
            RunVoucher::AutelElargi => "Autel Elargi",
            RunVoucher::CeintureMaitre => "Ceinture Maitre",
            RunVoucher::BourseMarchand => "Bourse Marchand",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            RunVoucher::EtalageRoyal => "Permanent : +1 carte proposee en Boutique (6 offres).",
            RunVoucher::AutelElargi => "Permanent : +1 slot de Sceau de Regle (max 3 Sceaux).",
            RunVoucher::CeintureMaitre => "Permanent : +1 slot de Talisman (max 5 Talismans).",
            RunVoucher::BourseMarchand => "Permanent : Relances -1 P (min 1) et revente +1 P.",
        }
    }

    pub fn price(self) -> i32 {
        match self {
            RunVoucher::EtalageRoyal => 8,
            RunVoucher::AutelElargi => 9,
            RunVoucher::CeintureMaitre => 10,
            RunVoucher::BourseMarchand => 7,
        }
    }

    pub fn accent(self) -> Color {
        Color::from_rgba(255, 206, 72, 255)
    }
}

#[derive(Clone, Copy, Debug)]
pub enum ShopOffer {
    SuitBoost {
        suit: Suit,
        add_base: i32,
        add_mult: i32,
    },
    DigitBoost {
        digit: u8,
        add_base: i32,
        add_mult: i32,
    },
    /// `(kind, target_level)` where `target_level` is `1` (new) or `2`/`3` (upgrade owned card).
    Talisman(TalismanKind, u8),
    RuleSeal(RuleSealKind),
    Spell(SpellKind),
    Voucher(RunVoucher),
    UpgradeBagGold,
    UpgradeBagJade,
    UpgradeBagGlass,
    UpgradeBagBomb,
    UpgradeBagPrism,
    AddJokerPair,
    PruneBag {
        remove: Suit,
        focus: Suit,
    },
    SwitchDigit {
        remove: u8,
        focus: u8,
    },
    PurgeDigit {
        digit: u8,
    },
}

impl ShopOffer {
    pub fn category_badge(self) -> (&'static str, Color) {
        match self {
            ShopOffer::SuitBoost { .. } | ShopOffer::DigitBoost { .. } => {
                ("BONUS", Color::from_rgba(72, 174, 224, 240))
            }
            ShopOffer::Talisman(_, lv) if lv >= 2 => {
                ("UPGRADE", Color::from_rgba(255, 196, 56, 245))
            }
            ShopOffer::Talisman(_, _) => ("TALISMAN", Color::from_rgba(78, 208, 132, 240)),
            ShopOffer::RuleSeal(_) => ("SCEAU", Color::from_rgba(196, 114, 248, 240)),
            ShopOffer::Spell(_) => ("SORT", Color::from_rgba(248, 134, 72, 240)),
            ShopOffer::Voucher(_) => ("BON IMPERIAL", Color::from_rgba(255, 214, 72, 250)),
            ShopOffer::UpgradeBagGold
            | ShopOffer::UpgradeBagJade
            | ShopOffer::UpgradeBagGlass
            | ShopOffer::UpgradeBagBomb
            | ShopOffer::UpgradeBagPrism
            | ShopOffer::AddJokerPair
            | ShopOffer::PruneBag { .. }
            | ShopOffer::SwitchDigit { .. }
            | ShopOffer::PurgeDigit { .. } => ("SAC & TUILES", Color::from_rgba(88, 198, 174, 240)),
        }
    }
}

/// Returns a clean, instantly recognizable tile representing a `Suit` for schema icons.
pub fn representative_tile_for_suit(suit: Suit) -> TileKind {
    match suit {
        Suit::Bamboo => TileKind::Bamboo(5),
        Suit::Circle => TileKind::Circle(1),
        Suit::Character => TileKind::Character(8),
        Suit::Wind => TileKind::Wind(WindDir::East),
        Suit::Dragon => TileKind::Dragon(DragonKind::Red),
        Suit::Season => TileKind::Season(1),
    }
}

/// Draws a miniature 2.5D porcelain tile representing a `Suit` (or special `TileMaterial`).
pub fn draw_mini_suit_tile(assets: &TileAssets, suit: Suit, material: TileMaterial, rect: Rect) {
    let settings = VisualSettings::default();
    let bevel = (rect.w * 0.08).clamp(2.0, 4.0);
    draw_tile_25d(
        assets,
        &settings,
        representative_tile_for_suit(suit),
        material,
        false,
        rect,
        bevel,
        true,
        false,
        false,
        false,
    );
}

/// Draws a miniature 2.5D digit tile (1..=9) representing that number across all 3 numbered suits.
pub fn draw_mini_digit_tile(
    assets: &TileAssets,
    digit: u8,
    rect: Rect,
    accent: Color,
    dimmed: bool,
) {
    let sprite_w = rect.w / 0.850;
    let sprite_h = rect.h / 0.886;
    let bevel = (rect.w * 0.08).clamp(2.0, 4.0);

    // Subtle drop shadow
    draw_texture_ex(
        &assets.tile_blank,
        rect.x + bevel * 0.55,
        rect.y + bevel * 0.70,
        Color::new(0.02, 0.06, 0.04, 0.34),
        DrawTextureParams {
            dest_size: Some(vec2(sprite_w, sprite_h)),
            ..Default::default()
        },
    );

    let tint = if dimmed {
        Color::from_rgba(116, 122, 118, 220)
    } else {
        WHITE
    };
    draw_texture_ex(
        &assets.tile_blank,
        rect.x,
        rect.y,
        tint,
        DrawTextureParams {
            dest_size: Some(vec2(sprite_w, sprite_h)),
            ..Default::default()
        },
    );

    // Top tri-suit dot strip (Bamboo green, Circle blue, Character red)
    let dot_r = (rect.w * 0.075).clamp(2.0, 4.0);
    let dot_y = rect.y + rect.h * 0.16;
    let dot_gap = rect.w * 0.22;
    let cx = rect.x + rect.w * 0.5;
    let dot_alpha = if dimmed { 0.35 } else { 0.95 };
    draw_circle(cx - dot_gap, dot_y, dot_r, Color::new(0.10, 0.54, 0.26, dot_alpha));
    draw_circle(cx, dot_y, dot_r, Color::new(0.11, 0.40, 0.80, dot_alpha));
    draw_circle(cx + dot_gap, dot_y, dot_r, Color::new(0.78, 0.14, 0.16, dot_alpha));

    // Centered bold digit
    let txt = digit.to_string();
    let fs = (rect.h * 0.62).clamp(16.0, 42.0);
    let dims = measure_text(&txt, None, fs as u16, 1.0);
    let tx = cx - dims.width * 0.5;
    let ty = rect.y + rect.h * 0.62 + dims.height * 0.34;
    let fg = if dimmed {
        Color::from_rgba(74, 80, 78, 180)
    } else {
        Color::from_rgba(24, 32, 36, 255)
    };
    draw_text(&txt, tx + 1.0, ty + 1.0, fs, Color::from_rgba(255, 255, 255, if dimmed { 30 } else { 150 }));
    draw_text(&txt, tx, ty, fs, fg);

    if accent.a > 0.01 {
        draw_rectangle_lines(rect.x - 1.0, rect.y - 1.0, rect.w + 2.0, rect.h + 2.0, 2.0, accent);
    }
}

fn draw_schema_arrow(cx: f32, cy: f32, len: f32, col: Color) {
    let half = len * 0.5;
    let head = (len * 0.36).clamp(6.0, 11.0);
    let shaft_end = cx + half - head * 0.65;
    let thick = (len * 0.14).clamp(2.5, 4.5);
    draw_line(cx - half, cy, shaft_end, cy, thick, col);
    let tip = vec2(cx + half, cy);
    let top = vec2(cx + half - head, cy - head * 0.68);
    let bot = vec2(cx + half - head, cy + head * 0.68);
    draw_triangle(tip, top, bot, col);
}

fn draw_red_cross_overlay(rect: Rect) {
    let pad = (rect.w * 0.14).clamp(4.0, 8.0);
    let x1 = rect.x + pad;
    let y1 = rect.y + pad;
    let x2 = rect.x + rect.w - pad;
    let y2 = rect.y + rect.h - pad;
    let bg = Color::from_rgba(26, 8, 8, 210);
    let fg = Color::from_rgba(246, 72, 68, 245);
    draw_line(x1, y1, x2, y2, 6.0, bg);
    draw_line(x2, y1, x1, y2, 6.0, bg);
    draw_line(x1, y1, x2, y2, 3.2, fg);
    draw_line(x2, y1, x1, y2, 3.2, fg);
}

fn draw_schema_pill(cx: f32, cy: f32, text: &str, bg: Color, fg: Color, fs: f32) {
    let dims = measure_text(text, None, fs as u16, 1.0);
    let pw = dims.width + 10.0;
    let ph = fs + 6.0;
    draw_rectangle(cx - pw * 0.5, cy - ph * 0.5, pw, ph, bg);
    draw_rectangle_lines(cx - pw * 0.5, cy - ph * 0.5, pw, ph, 1.5, Color::new(fg.r, fg.g, fg.b, 0.55));
    draw_text(
        text,
        cx - dims.width * 0.5,
        cy + fs * 0.34,
        fs,
        fg,
    );
}

/// Ordered 3-step combo quest requirement ("Sequence Imperiale").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SequenceReq {
    Suit(Suit),
    AnyEven,
    AnyOdd,
    HigherDigit,
    LowerDigit,
    AnySpecial,
}

impl SequenceReq {
    pub fn label(self) -> &'static str {
        match self {
            SequenceReq::Suit(s) => s.label(),
            SequenceReq::AnyEven => "PAIR",
            SequenceReq::AnyOdd => "IMP.",
            SequenceReq::HigherDigit => "> #",
            SequenceReq::LowerDigit => "< #",
            SequenceReq::AnySpecial => "SPEC",
        }
    }
}

/// Active ordered 3-step combo quest rewarding bonus Mult & Coins when executed in order.
#[derive(Clone, Copy, Debug)]
pub struct OrderedSequence {
    pub steps: [SequenceReq; 3],
    pub progress: usize,
    pub last_digit: Option<u8>,
    pub reward_mult_tenths: i64,
    pub reward_coins: i32,
}

impl OrderedSequence {
    pub fn matches_step(&self, step_idx: usize, suit: Suit, digit: Option<u8>, has_special: bool) -> bool {
        let Some(&req) = self.steps.get(step_idx) else {
            return false;
        };
        match req {
            SequenceReq::Suit(s) => suit == s,
            SequenceReq::AnyEven => digit.is_some_and(|d| d % 2 == 0),
            SequenceReq::AnyOdd => digit.is_some_and(|d| d % 2 == 1),
            SequenceReq::HigherDigit => match (self.last_digit, digit) {
                (Some(prev), Some(cur)) => cur > prev,
                (_, Some(_)) => step_idx == 0,
                _ => false,
            },
            SequenceReq::LowerDigit => match (self.last_digit, digit) {
                (Some(prev), Some(cur)) => cur < prev,
                (_, Some(_)) => step_idx == 0,
                _ => false,
            },
            SequenceReq::AnySpecial => has_special,
        }
    }

    /// Advances the ordered sequence with a move. Returns `true` when step 3 completes!
    pub fn advance(&mut self, suit: Suit, digit: Option<u8>, has_special: bool) -> bool {
        if self.matches_step(self.progress, suit, digit, has_special) {
            self.progress += 1;
            if let Some(d) = digit {
                self.last_digit = Some(d);
            }
            if self.progress >= 3 {
                self.progress = 0;
                self.last_digit = None;
                return true;
            }
            return false;
        }
        // Smart recovery: if this move matches step 0, immediately start a fresh attempt at progress=1
        self.last_digit = None;
        if self.matches_step(0, suit, digit, has_special) {
            self.progress = 1;
            self.last_digit = digit;
        } else {
            self.progress = 0;
        }
        false
    }
}

/// Draws a compact visual schema strip for the active 3-step `OrderedSequence`.
pub fn draw_sequence_strip(assets: &TileAssets, seq: &OrderedSequence, rect: Rect, compact: bool) {
    draw_rectangle(rect.x, rect.y, rect.w, rect.h, Color::from_rgba(14, 30, 24, 232));
    draw_rectangle_lines(
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        1.5,
        Color::from_rgba(222, 182, 74, 195),
    );

    let pad_x = if compact { 6.0 } else { 10.0 };
    let lbl = if compact { "SEQ" } else { "SEQ." };
    let lbl_fs = if compact { 12.0 } else { 15.0 };
    let ld = measure_text(lbl, None, lbl_fs as u16, 1.0);
    draw_text(
        lbl,
        rect.x + pad_x,
        rect.y + rect.h * 0.5 + lbl_fs * 0.34,
        lbl_fs,
        Color::from_rgba(255, 218, 98, 245),
    );

    let mult_txt = format!(
        "x{:.1} +{}P",
        seq.reward_mult_tenths as f32 * 0.1,
        seq.reward_coins
    );
    let rfs = if compact { 12.0 } else { 15.0 };
    let rd = measure_text(&mult_txt, None, rfs as u16, 1.0);
    let rx = rect.x + rect.w - rd.width - pad_x;
    draw_text(
        &mult_txt,
        rx,
        rect.y + rect.h * 0.5 + rfs * 0.34,
        rfs,
        Color::from_rgba(142, 242, 178, 248),
    );

    let avail_x = rect.x + pad_x + ld.width + if compact { 8.0 } else { 12.0 };
    let avail_w = (rx - avail_x - if compact { 8.0 } else { 12.0 }).max(90.0);
    let arrow_len = if compact { 11.0 } else { 16.0 };
    let node_w = ((avail_w - arrow_len * 2.0 - 12.0) / 3.0).clamp(26.0, 56.0);
    let node_h = (rect.h - 6.0).clamp(22.0, 34.0);
    let total_nodes_w = node_w * 3.0 + arrow_len * 2.0 + 12.0;
    let start_x = avail_x + (avail_w - total_nodes_w) * 0.5;
    let cy = rect.y + rect.h * 0.5;
    let pulse = (get_time() as f32 * 5.0).sin() * 0.5 + 0.5;

    for (i, &req) in seq.steps.iter().enumerate() {
        let nx = start_x + i as f32 * (node_w + arrow_len + 6.0);
        let nr = Rect::new(nx, cy - node_h * 0.5, node_w, node_h);
        let done = i < seq.progress;
        let current = i == seq.progress;

        let n_bg = if done {
            Color::from_rgba(28, 92, 58, 240)
        } else if current {
            Color::from_rgba(54, 48, 24, 245)
        } else {
            Color::from_rgba(24, 38, 34, 220)
        };
        let n_border = if done {
            Color::from_rgba(92, 238, 152, 255)
        } else if current {
            Color::from_rgba(255, (196.0 + pulse * 48.0) as u8, 62, 255)
        } else {
            Color::from_rgba(120, 146, 134, 155)
        };
        draw_rectangle(nr.x, nr.y, nr.w, nr.h, n_bg);
        draw_rectangle_lines(nr.x, nr.y, nr.w, nr.h, if current { 2.2 } else { 1.2 }, n_border);

        match req {
            SequenceReq::Suit(s) => {
                let th = (nr.h - 4.0).clamp(16.0, 28.0);
                let tw = th / 1.28;
                draw_mini_suit_tile(
                    assets,
                    s,
                    TileMaterial::Normal,
                    Rect::new(nr.x + (nr.w - tw) * 0.5, nr.y + (nr.h - th) * 0.5, tw, th),
                );
            }
            _ => {
                let t = req.label();
                let mut fs = if compact { 11.0f32 } else { 13.0f32 };
                while fs > 9.0 && measure_text(t, None, fs as u16, 1.0).width > nr.w - 4.0 {
                    fs -= 1.0;
                }
                let td = measure_text(t, None, fs as u16, 1.0);
                let fg = match req {
                    SequenceReq::AnyEven => Color::from_rgba(116, 218, 255, 255),
                    SequenceReq::AnyOdd => Color::from_rgba(255, 168, 128, 255),
                    SequenceReq::HigherDigit | SequenceReq::LowerDigit => {
                        Color::from_rgba(255, 226, 112, 255)
                    }
                    SequenceReq::AnySpecial => Color::from_rgba(222, 168, 255, 255),
                    SequenceReq::Suit(_) => WHITE,
                };
                draw_text(
                    t,
                    nr.x + (nr.w - td.width) * 0.5,
                    nr.y + nr.h * 0.5 + fs * 0.34,
                    fs,
                    fg,
                );
            }
        }

        if done {
            // Tiny emerald checkmark corner badge
            let bx = nr.x + nr.w - 8.0;
            let by = nr.y + 7.0;
            draw_circle(bx, by, 6.0, Color::from_rgba(32, 168, 92, 255));
            draw_line(bx - 3.0, by, bx - 0.8, by + 2.5, 1.8, WHITE);
            draw_line(bx - 0.8, by + 2.5, bx + 3.2, by - 2.5, 1.8, WHITE);
        }

        if i < 2 {
            let ax = nr.x + nr.w + 3.0 + arrow_len * 0.5;
            draw_schema_arrow(
                ax,
                cy,
                arrow_len,
                if done {
                    Color::from_rgba(98, 238, 152, 240)
                } else {
                    Color::from_rgba(232, 198, 86, 200)
                },
            );
        }
    }
}

/// Context controlling affordability and strategic trade-in replacement display on a Shop card.
#[derive(Clone, Copy, Debug)]
pub struct ShopCardContext {
    pub coins: i32,
    pub talisman_slots_full: bool,
    pub seal_slots_full: bool,
    pub spell_slots_full: bool,
    pub max_talisman_sell: i32,
    pub max_seal_sell: i32,
    pub is_pending_replace: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct ShopItem {
    pub offer: ShopOffer,
    pub price: i32,
    pub sold: bool,
}

impl ShopItem {
    pub fn draw_card(&self, assets: &TileAssets, rect: Rect, ctx: ShopCardContext) -> bool {
        let (mx, my) = mouse_position();
        let hovered = rect.contains(Vec2::new(mx, my));
        let is_talisman_new = matches!(self.offer, ShopOffer::Talisman(_, 1));
        let is_seal = matches!(self.offer, ShopOffer::RuleSeal(_));
        let is_replace_candidate = (is_talisman_new && ctx.talisman_slots_full)
            || (is_seal && ctx.seal_slots_full);
        let trade_in = if is_talisman_new && ctx.talisman_slots_full {
            ctx.max_talisman_sell
        } else if is_seal && ctx.seal_slots_full {
            ctx.max_seal_sell
        } else {
            0
        };
        let slot_full_blocked = matches!(self.offer, ShopOffer::Spell(_)) && ctx.spell_slots_full;
        let can_afford = ctx.coins >= self.price;
        let can_afford_with_replace = ctx.coins + trade_in >= self.price;
        let disabled = self.sold
            || slot_full_blocked
            || if is_replace_candidate {
                !can_afford_with_replace
            } else {
                !can_afford
            };
        let clicked = hovered && !disabled && is_mouse_button_pressed(MouseButton::Left);

        let is_schema_card = matches!(
            self.offer,
            ShopOffer::SuitBoost { .. }
                | ShopOffer::DigitBoost { .. }
                | ShopOffer::UpgradeBagGold
                | ShopOffer::UpgradeBagJade
                | ShopOffer::UpgradeBagGlass
                | ShopOffer::UpgradeBagBomb
                | ShopOffer::UpgradeBagPrism
                | ShopOffer::AddJokerPair
                | ShopOffer::PruneBag { .. }
                | ShopOffer::SwitchDigit { .. }
                | ShopOffer::PurgeDigit { .. }
        );

        let (title, subtitle, body, _accent) = match self.offer {
            ShopOffer::SuitBoost { suit, .. } => (
                suit.label().to_string(),
                "Bonus".to_string(),
                String::new(),
                suit.color(),
            ),
            ShopOffer::DigitBoost { digit, .. } => (
                format!("Chiffre {digit}"),
                "Bonus #".to_string(),
                String::new(),
                Color::from_rgba(228, 178, 56, 255),
            ),
            ShopOffer::Talisman(t, target_lvl) => {
                let sub = if target_lvl >= 2 {
                    format!("UPGRADE Niv.{}->{}", target_lvl - 1, target_lvl)
                } else {
                    format!("{} - {}", t.rarity().label(), t.category().label())
                };
                let bar_col = if target_lvl >= 2 {
                    Color::from_rgba(255, 206, 62, 255)
                } else {
                    t.rarity().color()
                };
                (
                    if target_lvl >= 2 {
                        format!("{} (Niv.{})", t.title(), target_lvl)
                    } else {
                        t.title().to_string()
                    },
                    sub,
                    t.description_for_level(target_lvl),
                    bar_col,
                )
            }
            ShopOffer::RuleSeal(s) => (
                s.title().to_string(),
                format!("Sceau {}", s.rarity().label()),
                s.description().to_string(),
                s.accent(),
            ),
            ShopOffer::Spell(sp) => (
                sp.title().to_string(),
                format!("Sort {} (Actif)", sp.rarity().label()),
                sp.description().to_string(),
                sp.accent(),
            ),
            ShopOffer::Voucher(v) => (
                v.title().to_string(),
                "Bon Imperial".to_string(),
                v.description().to_string(),
                v.accent(),
            ),
            ShopOffer::UpgradeBagGold => (
                "Or".to_string(),
                "Sac".to_string(),
                "2p | x2 +2P".to_string(),
                Color::from_rgba(218, 162, 24, 255),
            ),
            ShopOffer::UpgradeBagJade => (
                "Jade".to_string(),
                "Sac".to_string(),
                "1p | +1 Mult".to_string(),
                Color::from_rgba(28, 162, 92, 255),
            ),
            ShopOffer::UpgradeBagGlass => (
                "Verre".to_string(),
                "Sac".to_string(),
                "2p | x2M (25% bris)".to_string(),
                Color::from_rgba(92, 212, 255, 255),
            ),
            ShopOffer::UpgradeBagBomb => (
                "Bombe".to_string(),
                "Sac".to_string(),
                "1p | Zone +25B/vois".to_string(),
                Color::from_rgba(248, 102, 42, 255),
            ),
            ShopOffer::UpgradeBagPrism => (
                "Prisme".to_string(),
                "Sac".to_string(),
                "1p | Zone +1M/vois".to_string(),
                Color::from_rgba(186, 108, 255, 255),
            ),
            ShopOffer::AddJokerPair => (
                "Joker".to_string(),
                "Sac".to_string(),
                "1p | Universel".to_string(),
                Color::from_rgba(148, 66, 206, 255),
            ),
            ShopOffer::PruneBag { focus, .. } => (
                "Switch".to_string(),
                "Famille".to_string(),
                "2 paires".to_string(),
                focus.color(),
            ),
            ShopOffer::SwitchDigit { .. } => (
                "Switch #".to_string(),
                "Chiffre".to_string(),
                "3 paires".to_string(),
                Color::from_rgba(68, 186, 224, 255),
            ),
            ShopOffer::PurgeDigit { digit } => (
                "Purge #".to_string(),
                "Chiffre".to_string(),
                format!("Suppr. les {digit}"),
                Color::from_rgba(214, 72, 68, 255),
            ),
        };

        draw_rectangle(
            rect.x + 5.0,
            rect.y + 6.0,
            rect.w,
            rect.h,
            Color::from_rgba(4, 10, 8, 150),
        );

        let bg = if self.sold {
            Color::from_rgba(28, 34, 32, 205)
        } else if disabled {
            Color::from_rgba(44, 48, 46, 235)
        } else if hovered {
            Color::from_rgba(42, 66, 56, 252)
        } else {
            Color::from_rgba(30, 48, 40, 245)
        };
        draw_rectangle(rect.x, rect.y, rect.w, rect.h, bg);
        let tight = rect.w < 135.0 || rect.h < 175.0;
        let compact = rect.w < 195.0 || rect.h < 225.0;
        let (cat_lbl, cat_col) = self.offer.category_badge();
        let cat_h = if tight { 14.0 } else { 18.0 };
        draw_rectangle(rect.x, rect.y, rect.w, cat_h, cat_col);
        let cat_fs = if tight { 10.5 } else { 13.0 };
        let cd = measure_text(cat_lbl, None, cat_fs as u16, 1.0);
        draw_text(
            cat_lbl,
            rect.x + (rect.w - cd.width) * 0.5,
            rect.y + cat_h * 0.78,
            cat_fs,
            Color::from_rgba(14, 18, 16, 255),
        );

        let pulse = (get_time() as f32 * 5.0).sin() * 0.5 + 0.5;
        let border = if self.sold {
            Color::from_rgba(88, 96, 92, 150)
        } else if ctx.is_pending_replace {
            Color::from_rgba(255, (196.0 + pulse * 52.0) as u8, 52, 255)
        } else if disabled {
            Color::from_rgba(128, 96, 92, 185)
        } else if hovered {
            Color::from_rgba(255, 214, 78, 255)
        } else if is_replace_candidate {
            Color::from_rgba(240, 178, 72, 225)
        } else {
            Color::from_rgba(180, 170, 138, 200)
        };
        draw_rectangle_lines(
            rect.x,
            rect.y,
            rect.w,
            rect.h,
            if ctx.is_pending_replace {
                4.5
            } else if hovered && !disabled {
                3.5
            } else {
                2.0
            },
            border,
        );

        // Price badge top-right
        let price_txt = if self.sold {
            "VENDU".to_string()
        } else {
            format!("{} P", self.price)
        };
        let p_bg = if self.sold {
            Color::from_rgba(72, 82, 78, 230)
        } else if can_afford || (is_replace_candidate && can_afford_with_replace) {
            Color::from_rgba(212, 158, 24, 245)
        } else {
            Color::from_rgba(156, 52, 48, 240)
        };
        let (pw_b, ph_b, p_fs, p_top) = if tight {
            (44.0, 18.0, 13.0, 17.0)
        } else if compact {
            (54.0, 22.0, 16.0, 21.0)
        } else {
            (74.0, 32.0, 22.0, 23.0)
        };
        let p_right = if tight { 5.0 } else { 8.0 };
        draw_rectangle(rect.x + rect.w - pw_b - p_right, rect.y + p_top, pw_b, ph_b, p_bg);
        let pd = measure_text(&price_txt, None, p_fs as u16, 1.0);
        draw_text(
            &price_txt,
            rect.x + rect.w - pw_b * 0.5 - p_right - pd.width * 0.5,
            rect.y + p_top + ph_b * 0.74,
            p_fs,
            Color::from_rgba(18, 16, 12, 255),
        );

        let pad_x = if tight { 6.0 } else if compact { 8.0 } else { 14.0 };
        let max_sub_w = (rect.w - pw_b - pad_x - p_right - 4.0).max(20.0);
        let mut sub_display = if compact {
            match self.offer {
                ShopOffer::Talisman(t, lv) => {
                    if lv >= 2 {
                        format!("UP {lv}")
                    } else {
                        t.rarity().label().to_string()
                    }
                }
                ShopOffer::RuleSeal(s) => s.rarity().label().to_string(),
                ShopOffer::Spell(_) => "Sort".to_string(),
                _ => subtitle.clone(),
            }
        } else {
            subtitle.clone()
        };
        let mut sub_fs = if tight {
            11.0f32
        } else if compact {
            12.0f32
        } else {
            19.0f32
        };
        while sub_fs > 9.0
            && measure_text(&sub_display, None, sub_fs as u16, 1.0).width > max_sub_w
        {
            sub_fs -= 1.0;
        }
        while !sub_display.is_empty()
            && measure_text(&sub_display, None, sub_fs as u16, 1.0).width > max_sub_w
        {
            sub_display.pop();
        }
        draw_text(
            &sub_display,
            rect.x + pad_x,
            rect.y + p_top + ph_b * 0.74,
            sub_fs,
            Color::from_rgba(205, 212, 198, 230),
        );

        // Wrapped title strictly inside card width, auto-sized to avoid overflow
        let inner_w = (rect.w - pad_x * 2.0).max(48.0);
        let mut title_fs = if tight {
            14.0f32
        } else if compact {
            16.0f32
        } else {
            22.0f32
        };
        while title_fs > 11.0 {
            let lines = wrap_text(&title, inner_w, title_fs);
            let max_word_w = title
                .split_whitespace()
                .map(|w| measure_text(w, None, title_fs as u16, 1.0).width)
                .fold(0.0f32, f32::max);
            if lines.len() <= 2 && max_word_w <= inner_w {
                break;
            }
            title_fs -= 1.0;
        }
        let title_y = if tight {
            rect.y + 39.0
        } else if compact {
            rect.y + 50.0
        } else {
            rect.y + 68.0
        };
        let title_line_h = title_fs + if compact { 2.0 } else { 3.0 };
        let title_col = if self.sold {
            Color::from_rgba(150, 156, 150, 200)
        } else {
            Color::from_rgba(255, 248, 226, 255)
        };
        let title_end = if is_schema_card {
            draw_centered_wrapped_text(
                &title,
                rect.x + rect.w * 0.5,
                title_y,
                inner_w,
                title_fs,
                title_line_h,
                title_col,
            )
        } else {
            draw_wrapped_text(
                &title,
                rect.x + pad_x,
                title_y,
                inner_w,
                title_fs,
                title_line_h,
                title_col,
            )
        };
        let title_visual_bottom = title_end - title_line_h + title_fs * 0.25;
        let cta_reserve = if tight {
            20.0
        } else if compact {
            24.0
        } else {
            36.0
        };

        if is_schema_card {
            let cx = rect.x + rect.w * 0.5;
            let foot_reserve = if tight {
                20.0
            } else if compact {
                22.0
            } else {
                34.0
            };
            let min_schema_y = rect.y
                + rect.h
                    * if tight {
                        0.36
                    } else if compact {
                        0.34
                    } else {
                        0.32
                    };
            let schema_y = (title_visual_bottom + if tight { 4.0 } else { 6.0 }).max(min_schema_y);
            let max_schema_h = (rect.y + rect.h - cta_reserve - foot_reserve - schema_y).max(30.0);
            let schema_h = (rect.h
                * if tight {
                    0.34
                } else if compact {
                    0.36
                } else {
                    0.38
                })
            .min(max_schema_h)
            .max(28.0);
            let box_x = rect.x + pad_x * 0.75;
            let box_w = rect.w - pad_x * 1.5;
            draw_rectangle(box_x, schema_y, box_w, schema_h, Color::from_rgba(14, 24, 20, 215));
            draw_rectangle_lines(
                box_x,
                schema_y,
                box_w,
                schema_h,
                1.0,
                Color::from_rgba(120, 152, 136, 95),
            );

            let arrow_len = (rect.w * 0.16).clamp(10.0, 30.0);
            let gap = (rect.w * 0.035).clamp(3.0, 9.0);
            let max_tw_w = ((box_w - 6.0 - arrow_len - 2.0 * gap) * 0.5).max(16.0);
            let max_tw_h = ((schema_h - 8.0) / 1.28).max(16.0);
            let tw = (rect.w * 0.27).clamp(18.0, 50.0).min(max_tw_w).min(max_tw_h);
            let th = tw * 1.28;
            let left_x = cx - arrow_len * 0.5 - gap - tw;
            let right_x = cx + arrow_len * 0.5 + gap;
            let tile_y = schema_y + (schema_h - th) * 0.5;
            let pill_fs = if tight {
                10.5
            } else if compact {
                12.0
            } else {
                15.0
            };
            let arrow_col = Color::from_rgba(255, 214, 88, 255);
            let neg_bg = Color::from_rgba(146, 36, 34, 245);
            let pos_bg = Color::from_rgba(28, 128, 72, 245);
            let neg_fg = Color::from_rgba(255, 234, 230, 255);
            let pos_fg = Color::from_rgba(224, 255, 232, 255);

            match self.offer {
                ShopOffer::PruneBag { remove, focus } => {
                    let lr = Rect::new(left_x, tile_y, tw, th);
                    let rr = Rect::new(right_x, tile_y, tw, th);
                    draw_mini_suit_tile(assets, remove, TileMaterial::Normal, lr);
                    draw_red_cross_overlay(lr);
                    draw_schema_pill(lr.x + lr.w * 0.5, lr.y + lr.h - 2.0, "-2", neg_bg, neg_fg, pill_fs);
                    draw_schema_arrow(cx, tile_y + th * 0.5, arrow_len, arrow_col);
                    draw_mini_suit_tile(assets, focus, TileMaterial::Normal, rr);
                    draw_rectangle_lines(rr.x - 1.5, rr.y - 1.5, rr.w + 3.0, rr.h + 3.0, 2.0, Color::from_rgba(255, 214, 78, 230));
                    draw_schema_pill(rr.x + rr.w * 0.5, rr.y + rr.h - 2.0, "+2", pos_bg, pos_fg, pill_fs);
                }
                ShopOffer::SwitchDigit { remove, focus } => {
                    let lr = Rect::new(left_x, tile_y, tw, th);
                    let rr = Rect::new(right_x, tile_y, tw, th);
                    draw_mini_digit_tile(assets, remove, lr, Color::from_rgba(232, 72, 68, 210), false);
                    draw_red_cross_overlay(lr);
                    draw_schema_pill(lr.x + lr.w * 0.5, lr.y + lr.h - 2.0, "-3", neg_bg, neg_fg, pill_fs);
                    draw_schema_arrow(cx, tile_y + th * 0.5, arrow_len, arrow_col);
                    draw_mini_digit_tile(assets, focus, rr, Color::from_rgba(255, 214, 78, 235), false);
                    draw_schema_pill(rr.x + rr.w * 0.5, rr.y + rr.h - 2.0, "+3", pos_bg, pos_fg, pill_fs);
                }
                ShopOffer::PurgeDigit { digit } => {
                    let lr = Rect::new(left_x, tile_y, tw, th);
                    let rr = Rect::new(right_x, tile_y, tw, th);
                    draw_mini_digit_tile(assets, digit, lr, Color::from_rgba(232, 72, 68, 220), false);
                    draw_red_cross_overlay(lr);
                    draw_schema_arrow(cx, tile_y + th * 0.5, arrow_len, Color::from_rgba(246, 98, 92, 255));
                    draw_rectangle(rr.x, rr.y, rr.w, rr.h, Color::from_rgba(24, 14, 14, 230));
                    draw_rectangle_lines(rr.x, rr.y, rr.w, rr.h, 2.0, Color::from_rgba(214, 72, 68, 220));
                    draw_schema_pill(
                        rr.x + rr.w * 0.5,
                        rr.y + rr.h * 0.5,
                        "0x",
                        neg_bg,
                        neg_fg,
                        if tight { 11.5 } else if compact { 14.0 } else { 18.0 },
                    );
                }
                ShopOffer::UpgradeBagGold => {
                    let lr = Rect::new(left_x, tile_y, tw, th);
                    let rr = Rect::new(right_x, tile_y, tw, th);
                    draw_mini_suit_tile(assets, Suit::Bamboo, TileMaterial::Normal, lr);
                    draw_schema_arrow(cx, tile_y + th * 0.5, arrow_len, arrow_col);
                    draw_mini_suit_tile(assets, Suit::Bamboo, TileMaterial::Gold, rr);
                }
                ShopOffer::UpgradeBagJade => {
                    let lr = Rect::new(left_x, tile_y, tw, th);
                    let rr = Rect::new(right_x, tile_y, tw, th);
                    draw_mini_suit_tile(assets, Suit::Bamboo, TileMaterial::Normal, lr);
                    draw_schema_arrow(cx, tile_y + th * 0.5, arrow_len, arrow_col);
                    draw_mini_suit_tile(assets, Suit::Bamboo, TileMaterial::Jade, rr);
                }
                ShopOffer::UpgradeBagGlass => {
                    let lr = Rect::new(left_x, tile_y, tw, th);
                    let rr = Rect::new(right_x, tile_y, tw, th);
                    draw_mini_suit_tile(assets, Suit::Circle, TileMaterial::Normal, lr);
                    draw_schema_arrow(cx, tile_y + th * 0.5, arrow_len, Color::from_rgba(132, 232, 255, 255));
                    draw_mini_suit_tile(assets, Suit::Circle, TileMaterial::Glass, rr);
                }
                ShopOffer::UpgradeBagBomb => {
                    let lr = Rect::new(left_x, tile_y, tw, th);
                    let rr = Rect::new(right_x, tile_y, tw, th);
                    let ring_r = rr.w * (0.72 + (get_time() as f32 * 4.0).sin().abs() * 0.14);
                    draw_circle(rr.x + rr.w * 0.5, rr.y + rr.h * 0.5, ring_r, Color::from_rgba(255, 102, 42, 48));
                    draw_circle_lines(rr.x + rr.w * 0.5, rr.y + rr.h * 0.5, ring_r, 1.8, Color::from_rgba(255, 128, 52, 195));
                    draw_mini_suit_tile(assets, Suit::Character, TileMaterial::Normal, lr);
                    draw_schema_arrow(cx, tile_y + th * 0.5, arrow_len, Color::from_rgba(255, 128, 52, 255));
                    draw_mini_suit_tile(assets, Suit::Character, TileMaterial::Bomb, rr);
                }
                ShopOffer::UpgradeBagPrism => {
                    let lr = Rect::new(left_x, tile_y, tw, th);
                    let rr = Rect::new(right_x, tile_y, tw, th);
                    let ring_r = rr.w * (0.72 + (get_time() as f32 * 3.2).sin().abs() * 0.12);
                    draw_circle(rr.x + rr.w * 0.5, rr.y + rr.h * 0.5, ring_r, Color::from_rgba(192, 118, 255, 48));
                    draw_circle_lines(rr.x + rr.w * 0.5, rr.y + rr.h * 0.5, ring_r, 1.8, Color::from_rgba(148, 232, 255, 195));
                    draw_mini_suit_tile(assets, Suit::Bamboo, TileMaterial::Normal, lr);
                    draw_schema_arrow(cx, tile_y + th * 0.5, arrow_len, Color::from_rgba(196, 132, 255, 255));
                    draw_mini_suit_tile(assets, Suit::Bamboo, TileMaterial::Prism, rr);
                }
                ShopOffer::AddJokerPair => {
                    let lr = Rect::new(left_x, tile_y, tw, th);
                    let rr = Rect::new(right_x, tile_y, tw, th);
                    draw_mini_suit_tile(assets, Suit::Bamboo, TileMaterial::Normal, lr);
                    draw_schema_arrow(cx, tile_y + th * 0.5, arrow_len, arrow_col);
                    draw_mini_suit_tile(assets, Suit::Dragon, TileMaterial::Joker, rr);
                }
                ShopOffer::SuitBoost { suit, .. } => {
                    let bw = (tw * 1.18).min((schema_h - 8.0) / 1.28);
                    let bh = bw * 1.28;
                    let tr = Rect::new(cx - bw * 0.5, schema_y + (schema_h - bh) * 0.5, bw, bh);
                    draw_mini_suit_tile(assets, suit, TileMaterial::Normal, tr);
                    draw_rectangle_lines(tr.x - 2.0, tr.y - 2.0, tr.w + 4.0, tr.h + 4.0, 2.5, suit.color());
                }
                ShopOffer::DigitBoost { digit, .. } => {
                    let bw = (tw * 1.18).min((schema_h - 8.0) / 1.28);
                    let bh = bw * 1.28;
                    let tr = Rect::new(cx - bw * 0.5, schema_y + (schema_h - bh) * 0.5, bw, bh);
                    draw_mini_digit_tile(assets, digit, tr, Color::from_rgba(255, 214, 82, 235), false);
                }
                _ => {}
            }

            // Bottom stat pills (for boosts) or concise single-line caption (for bag edits)
            let foot_y = schema_y + schema_h + ((rect.y + rect.h - cta_reserve) - (schema_y + schema_h)) * 0.5;
            match self.offer {
                ShopOffer::SuitBoost { add_base, add_mult, .. }
                | ShopOffer::DigitBoost { add_base, add_mult, .. } => {
                    let sfs = if tight {
                        11.0
                    } else if compact {
                        13.0
                    } else {
                        17.0
                    };
                    if add_base > 0 && add_mult > 0 {
                        let sep = rect.w * if tight { 0.25 } else { 0.24 };
                        let base_lbl = if tight {
                            format!("+{add_base}B")
                        } else {
                            format!("+{add_base} B")
                        };
                        let mult_lbl = if tight {
                            format!("+{add_mult}M")
                        } else {
                            format!("+{add_mult} M")
                        };
                        draw_schema_pill(
                            cx - sep,
                            foot_y,
                            &base_lbl,
                            Color::from_rgba(24, 92, 128, 245),
                            Color::from_rgba(182, 236, 255, 255),
                            sfs,
                        );
                        draw_schema_pill(
                            cx + sep,
                            foot_y,
                            &mult_lbl,
                            Color::from_rgba(148, 56, 42, 245),
                            Color::from_rgba(255, 214, 198, 255),
                            sfs,
                        );
                    } else if add_base > 0 {
                        draw_schema_pill(
                            cx,
                            foot_y,
                            &format!("+{add_base} Base"),
                            Color::from_rgba(24, 92, 128, 245),
                            Color::from_rgba(182, 236, 255, 255),
                            sfs,
                        );
                    } else if add_mult > 0 {
                        draw_schema_pill(
                            cx,
                            foot_y,
                            &format!("+{add_mult} Mult"),
                            Color::from_rgba(148, 56, 42, 245),
                            Color::from_rgba(255, 214, 198, 255),
                            sfs,
                        );
                    }
                }
                _ => {
                    let cap_fs = if tight {
                        11.5
                    } else if compact {
                        14.0
                    } else {
                        18.0
                    };
                    draw_centered_wrapped_text(
                        &body,
                        cx,
                        foot_y + cap_fs * 0.35,
                        rect.w - pad_x * 2.0,
                        cap_fs,
                        cap_fs + 2.0,
                        Color::from_rgba(255, 224, 118, 255),
                    );
                }
            }
        } else {
            let art_h = if tight {
                (rect.h * 0.21).clamp(24.0, 34.0)
            } else if compact {
                (rect.h * 0.22).clamp(30.0, 42.0)
            } else {
                60.0
            };
            let art_w = (art_h * 0.76).round();
            let art_y = if tight || compact {
                (title_visual_bottom + 3.0)
                    .min(rect.y + rect.h - cta_reserve - art_h - 28.0)
                    .max(title_visual_bottom + 2.0)
            } else {
                (title_visual_bottom + 4.0).max(rect.y + 98.0)
            };
            let art_x = rect.x + (rect.w - art_w) * 0.5;
            match self.offer {
                ShopOffer::Talisman(t, target_lvl) => {
                    let badge = if compact {
                        String::new()
                    } else {
                        t.effect_badge(target_lvl)
                    };
                    draw_power_tile_25d(
                        assets,
                        Rect::new(art_x, art_y, art_w, art_h),
                        t.rarity().color(),
                        false,
                        t.index(),
                        target_lvl,
                        &badge,
                        if hovered && !disabled { 0.35 } else { 0.0 },
                        hovered && !disabled,
                        self.sold,
                    );
                }
                ShopOffer::RuleSeal(s) => {
                    draw_power_tile_25d(
                        assets,
                        Rect::new(art_x, art_y, art_w, art_h),
                        s.rarity().color(),
                        true,
                        s.index(),
                        1,
                        if compact { "" } else { s.effect_badge() },
                        if hovered && !disabled { 0.35 } else { 0.0 },
                        hovered && !disabled,
                        self.sold,
                    );
                }
                ShopOffer::Spell(sp) => {
                    draw_spell_tile_25d(
                        assets,
                        Rect::new(art_x, art_y, art_w, art_h),
                        sp.rarity().color(),
                        sp.index(),
                        if compact { "" } else { sp.effect_badge() },
                        if hovered && !disabled { 0.35 } else { 0.0 },
                        hovered && !disabled,
                        self.sold,
                    );
                }
                _ => {}
            }

            let box_y = art_y + art_h + if tight { 3.0 } else { 6.0 };
            let box_h = (rect.y + rect.h - cta_reserve - box_y).max(24.0);
            draw_rectangle(
                rect.x + pad_x * 0.75,
                box_y,
                rect.w - pad_x * 1.5,
                box_h,
                Color::from_rgba(16, 26, 22, 205),
            );
            let inner_bw = rect.w - pad_x * 2.0;
            let mut body_fs = if tight {
                11.5f32
            } else if compact {
                13.5f32
            } else {
                19.0f32
            };
            while body_fs > 9.0 {
                let lines = wrap_text(&body, inner_bw, body_fs);
                let line_h = body_fs + if tight { 1.5 } else { 2.5 };
                if (lines.len() as f32) * line_h <= box_h - 6.0 {
                    break;
                }
                body_fs -= 0.5;
            }
            let line_h = body_fs + if tight { 1.5 } else { 2.5 };
            let lines = wrap_text(&body, inner_bw, body_fs);
            let total_text_h = (lines.len() as f32) * line_h;
            let start_ty = box_y + ((box_h - total_text_h) * 0.5).max(3.0) + body_fs * 0.85;
            draw_centered_wrapped_text(
                &body,
                rect.x + rect.w * 0.5,
                start_ty,
                inner_bw,
                body_fs,
                line_h,
                Color::from_rgba(255, 218, 102, 255),
            );
        }

        let cta = if self.sold {
            "Vendu"
        } else if ctx.is_pending_replace {
            if compact { "Choisir slot" } else { "Choisir slot ^" }
        } else if slot_full_blocked {
            if compact { "Plein" } else { "Emplacements pleins" }
        } else if is_replace_candidate {
            if !can_afford_with_replace {
                if compact { "Trop cher" } else { "Pieces insuffisantes" }
            } else if compact {
                "Rempl."
            } else {
                "Remplacer..."
            }
        } else if !can_afford {
            if compact { "Trop cher" } else { "Pieces insuffisantes" }
        } else if hovered && !compact {
            "Cliquer pour acheter"
        } else {
            "Acheter"
        };
        let cta_col = if self.sold {
            Color::from_rgba(145, 155, 148, 210)
        } else if ctx.is_pending_replace {
            Color::from_rgba(255, 224, 96, 255)
        } else if disabled {
            Color::from_rgba(218, 118, 108, 235)
        } else if is_replace_candidate {
            Color::from_rgba(255, 206, 108, 250)
        } else {
            Color::from_rgba(168, 238, 192, 245)
        };
        let mut cta_fs = if tight {
            13.0f32
        } else if compact {
            15.0f32
        } else {
            21.0f32
        };
        while cta_fs > 10.0
            && measure_text(cta, None, cta_fs as u16, 1.0).width > rect.w - 8.0
        {
            cta_fs -= 1.0;
        }
        let dims = measure_text(cta, None, cta_fs as u16, 1.0);
        draw_text(
            cta,
            rect.x + (rect.w - dims.width) * 0.5,
            rect.y + rect.h - if tight { 6.0 } else if compact { 8.0 } else { 15.0 },
            cta_fs,
            cta_col,
        );

        clicked
    }
}

pub struct BagWorkshopAction {
    pub closed: bool,
    pub purge_digit: Option<u8>,
}

/// Interactive "Atelier du Sac (52)" modal: visual overview of Suits & Digits `1..9`,
/// allowing the player to click and purge any digit from their Ascension bag.
#[allow(clippy::too_many_arguments)]
pub fn draw_bag_workshop_modal(
    assets: &TileAssets,
    coins: i32,
    purge_cost: i32,
    suit_counts: &[usize; 6],
    digit_counts: &[usize; 9],
    suit_base_bonus: &[i32; 6],
    suit_mult_bonus: &[i32; 6],
    digit_base_bonus: &[i32; 9],
    digit_mult_bonus: &[i32; 9],
    materials_ext: [usize; 6],
    selected_digit: &mut Option<u8>,
) -> BagWorkshopAction {
    let sw = screen_width();
    let sh = screen_height();
    draw_rectangle(0.0, 0.0, sw, sh, Color::from_rgba(4, 10, 8, 200));

    let pw = (sw * 0.95).min(960.0);
    let ph = (sh * 0.92).min(620.0);
    let px = (sw - pw) * 0.5;
    let py = (sh - ph) * 0.5;
    let compact_w = pw < 620.0;
    let compact_h = ph < 440.0;

    draw_rectangle(px, py, pw, ph, Color::from_rgba(18, 38, 29, 252));
    draw_rectangle_lines(px, py, pw, ph, 3.0, Color::from_rgba(232, 194, 88, 255));

    // Header
    let title = "Atelier du Sac (52)";
    let tfs = if compact_w || compact_h { 22.0 } else { 30.0 };
    draw_text(
        title,
        px + if compact_w { 14.0 } else { 24.0 },
        py + if compact_h { 30.0 } else { 42.0 },
        tfs,
        Color::from_rgba(255, 222, 108, 255),
    );
    let coin_txt = format!("{coins} P");
    let cfs = if compact_w || compact_h { 18.0 } else { 22.0 };
    let cd = measure_text(&coin_txt, None, cfs as u16, 1.0);
    let cbx = px + pw - cd.width - if compact_w { 28.0 } else { 44.0 };
    draw_rectangle(cbx, py + 12.0, cd.width + 20.0, if compact_h { 28.0 } else { 34.0 }, Color::from_rgba(212, 158, 24, 245));
    draw_text(
        &coin_txt,
        cbx + 10.0,
        py + if compact_h { 32.0 } else { 36.0 },
        cfs,
        Color::from_rgba(18, 16, 12, 255),
    );

    let [g_cnt, j_cnt, k_cnt, gl_cnt, bo_cnt, pr_cnt] = materials_ext;
    let mat_str = if compact_w {
        format!("Or:{g_cnt} Jd:{j_cnt} Vr:{gl_cnt} Bo:{bo_cnt} Pr:{pr_cnt} Jk:{k_cnt}")
    } else {
        format!("Or: {g_cnt}  |  Jade: {j_cnt}  |  Verre: {gl_cnt}  |  Bombe: {bo_cnt}  |  Prisme: {pr_cnt}  |  Joker: {k_cnt}/4")
    };
    draw_text(
        &mat_str,
        px + if compact_w { 14.0 } else { 24.0 },
        py + if compact_h { 52.0 } else { 70.0 },
        if compact_w || compact_h { 13.0 } else { 17.0 },
        Color::from_rgba(212, 234, 220, 238),
    );

    let inner_x = px + if compact_w { 12.0 } else { 24.0 };
    let inner_w = pw - if compact_w { 24.0 } else { 48.0 };

    // Section 1: Suits (6 mini tiles)
    let s_lbl_y = py + if compact_h { 74.0 } else { 102.0 };
    draw_text(
        "Familles (paires)",
        inner_x,
        s_lbl_y,
        if compact_w || compact_h { 14.0 } else { 18.0 },
        Color::from_rgba(176, 218, 194, 235),
    );
    let s_cols = if compact_w { 3 } else { 6 };
    let s_rows = 6usize.div_ceil(s_cols);
    let s_gap = if compact_w { 6.0 } else { 10.0 };
    let s_cw = (inner_w - s_gap * (s_cols - 1) as f32) / s_cols as f32;
    let s_ch = if compact_h { 58.0 } else if compact_w { 76.0 } else { 112.0 };
    let s_y0 = s_lbl_y + 8.0;

    let suits = Suit::all();
    for (i, &suit) in suits.iter().enumerate() {
        let r = i / s_cols;
        let c = i % s_cols;
        let cell = Rect::new(
            inner_x + c as f32 * (s_cw + s_gap),
            s_y0 + r as f32 * (s_ch + 6.0),
            s_cw,
            s_ch,
        );
        draw_rectangle(cell.x, cell.y, cell.w, cell.h, Color::from_rgba(24, 46, 36, 235));
        draw_rectangle_lines(
            cell.x,
            cell.y,
            cell.w,
            cell.h,
            1.5,
            Color::new(suit.color().r, suit.color().g, suit.color().b, 0.8),
        );
        let th = (cell.h * 0.54).clamp(28.0, 58.0);
        let tw = th / 1.28;
        let tx = if compact_h {
            cell.x + 8.0
        } else {
            cell.x + (cell.w - tw) * 0.5
        };
        let ty = if compact_h {
            cell.y + (cell.h - th) * 0.5
        } else {
            cell.y + 8.0
        };
        draw_mini_suit_tile(assets, suit, TileMaterial::Normal, Rect::new(tx, ty, tw, th));

        let cnt_txt = format!("x{}", suit_counts[i]);
        let b = suit_base_bonus[i];
        let m = suit_mult_bonus[i];
        if compact_h {
            draw_text(&cnt_txt, tx + tw + 8.0, cell.y + cell.h * 0.56, 16.0, WHITE);
        } else {
            let fs = if compact_w { 14.0 } else { 17.0 };
            let d = measure_text(&cnt_txt, None, fs as u16, 1.0);
            draw_text(&cnt_txt, cell.x + (cell.w - d.width) * 0.5, ty + th + fs + 4.0, fs, WHITE);
            if b > 0 || m > 0 {
                let mut bm = String::new();
                if b > 0 { bm.push_str(&format!("+{b}B")); }
                if m > 0 {
                    if !bm.is_empty() { bm.push(' '); }
                    bm.push_str(&format!("+{m}M"));
                }
                draw_schema_pill(
                    cell.x + cell.w * 0.5,
                    cell.y + cell.h - 12.0,
                    &bm,
                    Color::from_rgba(24, 92, 128, 240),
                    Color::from_rgba(216, 244, 255, 255),
                    if compact_w { 11.0 } else { 12.0 },
                );
            }
        }
    }

    // Section 2: Digits 1..=9 (clickable!)
    let d_lbl_y = s_y0 + s_rows as f32 * (s_ch + 6.0) + if compact_h { 18.0 } else { 28.0 };
    draw_text(
        "Chiffres 1-9 (cliquer pour supprimer)",
        inner_x,
        d_lbl_y,
        if compact_w || compact_h { 14.0 } else { 18.0 },
        Color::from_rgba(255, 214, 108, 245),
    );
    let d_cols = if compact_w { 5 } else { 9 };
    let d_gap = if compact_w { 6.0 } else { 8.0 };
    let d_cw = (inner_w - d_gap * (d_cols - 1) as f32) / d_cols as f32;
    let d_ch = if compact_h { 74.0 } else if compact_w { 88.0 } else { 134.0 };
    let d_y0 = d_lbl_y + 10.0;
    let (mx, my) = mouse_position();

    for idx in 0..9usize {
        let d = (idx + 1) as u8;
        let cnt = digit_counts[idx];
        let r = idx / d_cols;
        let c = idx % d_cols;
        let in_row = (9 - r * d_cols).min(d_cols);
        let row_x_off = (inner_w - (in_row as f32 * d_cw + (in_row - 1) as f32 * d_gap)) * 0.5;
        let cell = Rect::new(
            inner_x + row_x_off + c as f32 * (d_cw + d_gap),
            d_y0 + r as f32 * (d_ch + 8.0),
            d_cw,
            d_ch,
        );
        let is_sel = *selected_digit == Some(d);
        let hovered = cell.contains(Vec2::new(mx, my)) && cnt > 0;
        if hovered && is_mouse_button_pressed(MouseButton::Left) {
            *selected_digit = if is_sel { None } else { Some(d) };
        }

        let cell_bg = if is_sel {
            Color::from_rgba(78, 34, 34, 248)
        } else if cnt == 0 {
            Color::from_rgba(22, 28, 26, 200)
        } else if hovered {
            Color::from_rgba(38, 66, 54, 248)
        } else {
            Color::from_rgba(24, 46, 36, 235)
        };
        let cell_border = if is_sel {
            Color::from_rgba(255, 118, 98, 255)
        } else if hovered {
            Color::from_rgba(255, 214, 78, 255)
        } else if cnt == 0 {
            Color::from_rgba(72, 78, 76, 130)
        } else {
            Color::from_rgba(148, 174, 152, 185)
        };
        draw_rectangle(cell.x, cell.y, cell.w, cell.h, cell_bg);
        draw_rectangle_lines(cell.x, cell.y, cell.w, cell.h, if is_sel { 2.5 } else { 1.5 }, cell_border);

        let th = (cell.h * 0.56).clamp(30.0, 66.0);
        let tw = (th / 1.28).min(cell.w - 14.0);
        let th = tw * 1.28;
        let tr = Rect::new(cell.x + (cell.w - tw) * 0.5, cell.y + 8.0, tw, th);
        draw_mini_digit_tile(
            assets,
            d,
            tr,
            if is_sel { Color::from_rgba(255, 110, 96, 255) } else { Color::new(0.0, 0.0, 0.0, 0.0) },
            cnt == 0,
        );
        if is_sel {
            draw_red_cross_overlay(tr);
        }

        let cnt_txt = format!("x{cnt}");
        let fs = if compact_w || compact_h { 14.0 } else { 18.0 };
        let cd2 = measure_text(&cnt_txt, None, fs as u16, 1.0);
        draw_text(
            &cnt_txt,
            cell.x + (cell.w - cd2.width) * 0.5,
            tr.y + tr.h + fs + 3.0,
            fs,
            if cnt == 0 {
                Color::from_rgba(130, 138, 134, 190)
            } else {
                Color::from_rgba(240, 248, 240, 255)
            },
        );
        let db = digit_base_bonus[idx];
        let dm = digit_mult_bonus[idx];
        if (db > 0 || dm > 0) && !compact_h {
            let mut bm = String::new();
            if db > 0 { bm.push_str(&format!("+{db}B")); }
            if dm > 0 {
                if !bm.is_empty() { bm.push(' '); }
                bm.push_str(&format!("+{dm}M"));
            }
            draw_schema_pill(
                cell.x + cell.w * 0.5,
                cell.y + cell.h - 12.0,
                &bm,
                Color::from_rgba(24, 92, 128, 240),
                Color::from_rgba(216, 244, 255, 255),
                11.0,
            );
        }
    }

    // Bottom action bar: Purge button (if a digit is selected) + Close button
    let distinct_digits = digit_counts.iter().filter(|&&c| c > 0).count();
    let bot_h = if compact_h { 46.0 } else { 54.0 };
    let bot_y = py + ph - bot_h - if compact_h { 12.0 } else { 18.0 };
    let mut purge_digit = None;

    if let Some(d) = *selected_digit {
        let cnt = digit_counts[(d - 1) as usize];
        if cnt > 0 {
            let can_purge = coins >= purge_cost && distinct_digits >= 2;
            let btn_w = (pw * 0.52).clamp(190.0, 340.0);
            let close_w = if compact_w { 104.0 } else { 160.0 };
            let gap = 14.0;
            let total_w = btn_w + gap + close_w;
            let x0 = px + (pw - total_w) * 0.5;
            let mut p_btn = Button::new(
                Rect::new(x0, bot_y, btn_w, bot_h),
                if distinct_digits < 2 {
                    "Dernier chiffre !".to_string()
                } else {
                    format!("Suppr. les {d} ({purge_cost} P)")
                },
                Color::from_rgba(168, 48, 46, 255),
            );
            p_btn.enabled = can_purge;
            if p_btn.draw_and_check() {
                purge_digit = Some(d);
            }
            let c_btn = Button::new(
                Rect::new(x0 + btn_w + gap, bot_y, close_w, bot_h),
                "Fermer",
                Color::from_rgba(88, 92, 86, 255),
            );
            let closed = c_btn.draw_and_check();
            return BagWorkshopAction { closed, purge_digit };
        } else {
            *selected_digit = None;
        }
    }

    let c_w = if compact_w { 160.0 } else { 220.0 };
    let c_btn = Button::new(
        Rect::new(px + (pw - c_w) * 0.5, bot_y, c_w, bot_h),
        "Fermer",
        Color::from_rgba(88, 92, 86, 255),
    );
    let closed = c_btn.draw_and_check();
    BagWorkshopAction { closed, purge_digit }
}

/// Draws the top HUD bar background.
pub fn draw_top_bar_bg(w: f32, h: f32) {
    draw_rectangle(0.0, 0.0, w, h, Color::from_rgba(14, 30, 23, 242));
    draw_line(0.0, h, w, h, 2.5, Color::from_rgba(204, 168, 72, 200));
}

pub struct SettingsAction {
    pub close: bool,
    pub changed_classic_size: bool,
    pub test_gong: bool,
    pub export_save: bool,
    pub import_save: bool,
    pub open_online: bool,
    pub clicked_any: bool,
}

/// Draws the Settings / Accessibility modal with live tile preview and save Export/Import controls.
pub fn draw_settings_modal(
    assets: &TileAssets,
    settings: &mut VisualSettings,
    sound_enabled: &mut bool,
    save_feedback: Option<&str>,
    app_version: &str,
    device_label: &str,
    show_online_btn: bool,
) -> SettingsAction {
    let sw = screen_width();
    let sh = screen_height();
    let mut act = SettingsAction {
        close: false,
        changed_classic_size: false,
        test_gong: false,
        export_save: false,
        import_save: false,
        open_online: false,
        clicked_any: false,
    };

    draw_rectangle(0.0, 0.0, sw, sh, Color::from_rgba(4, 10, 8, 185));

    let pw = (sw * 0.94).min(920.0);
    let ph = (sh * 0.92).min(600.0);
    let px = (sw - pw) * 0.5;
    let py = (sh - ph) * 0.5;
    let compact_w = pw < 640.0;
    let compact_h = ph < 460.0;

    draw_rectangle(px, py, pw, ph, Color::from_rgba(18, 38, 29, 250));
    draw_rectangle_lines(px, py, pw, ph, 3.0, Color::from_rgba(232, 194, 88, 255));

    let title_fs = if compact_w || compact_h { 24.0 } else { 32.0 };
    let header_y = if compact_h { py + 34.0 } else { py + 46.0 };
    draw_text(
        "Parametres & Lisibilite",
        px + 20.0,
        header_y,
        title_fs,
        Color::from_rgba(255, 220, 106, 255),
    );
    let line_y = header_y + 14.0;
    draw_line(
        px + 18.0,
        line_y,
        px + pw - 18.0,
        line_y,
        1.5,
        Color::from_rgba(180, 160, 100, 150),
    );

    let show_preview = !compact_w;
    let left_x = px + if compact_w { 16.0 } else { 28.0 };
    let btn_x = if show_preview {
        px + pw * 0.42
    } else {
        px + pw * 0.44
    };
    let btn_w = if show_preview {
        (pw * 0.32).clamp(180.0, 270.0)
    } else {
        (px + pw - btn_x - 16.0).max(140.0)
    };
    let lbl_fs = if compact_w || compact_h { 18.0 } else { 24.0 };
    let row_h = ((ph - (line_y - py) - if compact_h { 84.0 } else { 126.0 }) / 6.0)
        .clamp(32.0, 54.0);
    let bh = (row_h - 8.0).clamp(28.0, 42.0);
    let y1 = line_y + if compact_h { 8.0 } else { 16.0 };

    draw_text(if compact_w { "Chiffres :" } else { "Taille des chiffres :" }, left_x, y1 + bh * 0.68, lbl_fs, WHITE);
    let b_digit = Button::new(
        Rect::new(btn_x, y1, btn_w, bh),
        settings.digit_size.label(),
        Color::from_rgba(42, 108, 76, 255),
    );
    if b_digit.draw_and_check() {
        settings.digit_size = settings.digit_size.next();
        act.clicked_any = true;
    }

    let y2 = y1 + row_h;
    draw_text(if compact_w { "Classique :" } else { "Plateau Classique :" }, left_x, y2 + bh * 0.68, lbl_fs, WHITE);
    let size_lbl = if settings.large_classic_board {
        if compact_w { "Grandes (40)" } else { "Grandes tuiles (40)" }
    } else {
        "Standard (72)"
    };
    let b_size = Button::new(
        Rect::new(btn_x, y2, btn_w, bh),
        size_lbl,
        Color::from_rgba(44, 96, 114, 255),
    );
    if b_size.draw_and_check() {
        settings.large_classic_board = !settings.large_classic_board;
        act.changed_classic_size = true;
        act.clicked_any = true;
    }

    let y3 = y2 + row_h;
    draw_text(if compact_w { "Contraste :" } else { "Contraste bloquees :" }, left_x, y3 + bh * 0.68, lbl_fs, WHITE);
    let contrast_lbl = if settings.high_contrast_blocked {
        if compact_w { "Fort" } else { "Fort (tres net)" }
    } else {
        "Doux"
    };
    let b_contrast = Button::new(
        Rect::new(btn_x, y3, btn_w, bh),
        contrast_lbl,
        Color::from_rgba(116, 88, 42, 255),
    );
    if b_contrast.draw_and_check() {
        settings.high_contrast_blocked = !settings.high_contrast_blocked;
        act.clicked_any = true;
    }

    let y4 = y3 + row_h;
    draw_text(if compact_w { "Audio :" } else { "Effets sonores :" }, left_x, y4 + bh * 0.68, lbl_fs, WHITE);
    let audio_lbl = if *sound_enabled { "Active" } else { "Coupe" };
    let audio_col = if *sound_enabled {
        Color::from_rgba(38, 118, 74, 255)
    } else {
        Color::from_rgba(120, 52, 52, 255)
    };
    let b_audio = Button::new(Rect::new(btn_x, y4, btn_w * 0.48, bh), audio_lbl, audio_col);
    if b_audio.draw_and_check() {
        *sound_enabled = !*sound_enabled;
        act.clicked_any = true;
    }
    let mut b_gong = Button::new(
        Rect::new(btn_x + btn_w * 0.52, y4, btn_w * 0.48, bh),
        if compact_w { "Gong" } else { "Test Gong" },
        Color::from_rgba(148, 108, 36, 255),
    );
    b_gong.enabled = *sound_enabled;
    if b_gong.draw_and_check() {
        act.test_gong = true;
    }

    let y5 = y4 + row_h;
    draw_text(if compact_w { "Score :" } else { "Calcul du score :" }, left_x, y5 + bh * 0.68, lbl_fs, WHITE);
    let speed_lbl = if settings.fast_scoring {
        if compact_w { "Rapide" } else { "Rapide (Instantane)" }
    } else if compact_w {
        "Lent (Detail)"
    } else {
        "Lent (Detaille)"
    };
    let speed_col = if settings.fast_scoring {
        Color::from_rgba(168, 92, 42, 255)
    } else {
        Color::from_rgba(48, 92, 138, 255)
    };
    let b_speed = Button::new(Rect::new(btn_x, y5, btn_w, bh), speed_lbl, speed_col);
    if b_speed.draw_and_check() {
        settings.fast_scoring = !settings.fast_scoring;
        act.clicked_any = true;
    }

    let y6 = y5 + row_h;
    draw_text("Sauvegarde :", left_x, y6 + bh * 0.68, lbl_fs, WHITE);
    let b_export = Button::new(
        Rect::new(btn_x, y6, btn_w * 0.48, bh),
        "Exporter",
        Color::from_rgba(32, 122, 92, 255),
    );
    if b_export.draw_and_check() {
        act.export_save = true;
    }
    let b_import = Button::new(
        Rect::new(btn_x + btn_w * 0.52, y6, btn_w * 0.48, bh),
        "Importer",
        Color::from_rgba(58, 92, 152, 255),
    );
    if b_import.draw_and_check() {
        act.import_save = true;
    }

    let info_msg = save_feedback
        .map(|s| s.to_string())
        .unwrap_or_else(|| format!("Auto (v2) | {app_version} | {device_label}"));
    draw_centered_wrapped_text(
        &info_msg,
        px + pw * 0.5,
        py + ph - if compact_h { 56.0 } else { 82.0 },
        pw - 32.0,
        if compact_w || compact_h { 15.0 } else { 19.0 },
        if compact_w || compact_h { 19.0 } else { 23.0 },
        if save_feedback.is_some() {
            Color::from_rgba(255, 226, 108, 250)
        } else {
            Color::from_rgba(176, 226, 196, 232)
        },
    );

    if show_preview {
        let prev_x = btn_x + btn_w + 22.0;
        let prev_w = (px + pw - prev_x - 20.0).max(96.0);
        let prev_h = (row_h * 5.2).min(ph - (y1 - py) - 102.0).max(120.0);
        draw_rectangle(prev_x, y1, prev_w, prev_h, Color::from_rgba(12, 26, 20, 210));
        draw_rectangle_lines(
            prev_x,
            y1,
            prev_w,
            prev_h,
            1.5,
            Color::from_rgba(160, 148, 106, 160),
        );
        draw_text(
            "Apercu :",
            prev_x + 12.0,
            y1 + 24.0,
            18.0,
            Color::from_rgba(225, 232, 218, 230),
        );

        let tile_h = ((prev_h - 48.0) * 0.44).clamp(38.0, 96.0);
        let tile_w = (tile_h / 1.30).min(prev_w * 0.62);
        let tx = prev_x + (prev_w - tile_w) * 0.46;
        draw_tile_25d(
            assets,
            settings,
            TileKind::Bamboo(7),
            TileMaterial::Normal,
            false,
            Rect::new(tx, y1 + 32.0, tile_w, tile_h),
            5.0,
            true,
            false,
            false,
            false,
        );
        draw_tile_25d(
            assets,
            settings,
            TileKind::Character(5),
            TileMaterial::Normal,
            false,
            Rect::new(tx, y1 + 42.0 + tile_h, tile_w, tile_h),
            5.0,
            false,
            false,
            false,
            false,
        );
    }

    let close_h = if compact_h { 38.0 } else { 46.0 };
    let foot_y = py + ph - close_h - 12.0;
    if show_online_btn {
        let gap = 12.0;
        let online_w = (if compact_w { 164.0f32 } else { 220.0f32 }).min((pw - 52.0) * 0.56);
        let close_w = (if compact_w { 120.0f32 } else { 180.0f32 }).min((pw - 52.0) * 0.44);
        let total_w = online_w + gap + close_w;
        let fx = px + (pw - total_w) * 0.5;
        let online_btn = Button::new(
            Rect::new(fx, foot_y, online_w, close_h),
            if compact_w { "En ligne" } else { "Compte En Ligne" },
            Color::from_rgba(32, 108, 86, 255),
        );
        if online_btn.draw_and_check() {
            act.open_online = true;
            act.clicked_any = true;
        }
        let close_btn = Button::new(
            Rect::new(fx + online_w + gap, foot_y, close_w, close_h),
            "Fermer",
            Color::from_rgba(124, 58, 48, 255),
        );
        if close_btn.draw_and_check() || is_key_pressed(KeyCode::Escape) {
            act.close = true;
            act.clicked_any = true;
        }
    } else {
        let close_w = 200.0f32.min(pw - 40.0);
        let close_btn = Button::new(
            Rect::new(px + (pw - close_w) * 0.5, foot_y, close_w, close_h),
            "Fermer",
            Color::from_rgba(124, 58, 48, 255),
        );
        if close_btn.draw_and_check() || is_key_pressed(KeyCode::Escape) {
            act.close = true;
            act.clicked_any = true;
        }
    }

    act
}

fn all_tiles_of_suit(suit: Suit) -> Vec<(TileKind, String)> {
    match suit {
        Suit::Bamboo => (1..=9)
            .map(|n| (TileKind::Bamboo(n), format!("Bambou {n}")))
            .collect(),
        Suit::Circle => (1..=9)
            .map(|n| (TileKind::Circle(n), format!("Cercle {n}")))
            .collect(),
        Suit::Character => (1..=9)
            .map(|n| (TileKind::Character(n), format!("Caract. {n}")))
            .collect(),
        Suit::Wind => vec![
            (TileKind::Wind(WindDir::East), "Est (E)".to_string()),
            (TileKind::Wind(WindDir::South), "Sud (S)".to_string()),
            (TileKind::Wind(WindDir::West), "Ouest (O)".to_string()),
            (TileKind::Wind(WindDir::North), "Nord (N)".to_string()),
        ],
        Suit::Dragon => vec![
            (TileKind::Dragon(DragonKind::Red), "Rouge (R)".to_string()),
            (TileKind::Dragon(DragonKind::Green), "Vert (V)".to_string()),
            (TileKind::Dragon(DragonKind::Blue), "Bleu (B)".to_string()),
        ],
        Suit::Season => vec![
            (TileKind::Season(1), "Printemps".to_string()),
            (TileKind::Season(2), "Ete".to_string()),
            (TileKind::Season(3), "Automne".to_string()),
            (TileKind::Season(4), "Hiver".to_string()),
        ],
    }
}

/// Draws the interactive Info / Families guide modal with wrapped text and per-family tile gallery.
pub fn draw_info_modal(
    assets: &TileAssets,
    settings: &VisualSettings,
    show_ascension_stats: bool,
    suit_base_bonus: &[i32; 6],
    suit_mult_bonus: &[i32; 6],
    remaining_by_suit: &[usize; 6],
    selected_suit: &mut Option<Suit>,
) -> bool {
    let sw = screen_width();
    let sh = screen_height();

    draw_rectangle(0.0, 0.0, sw, sh, Color::from_rgba(4, 10, 8, 195));

    let pw = (sw * 0.95).min(1080.0);
    let ph = (sh * 0.92).min(650.0);
    let px = (sw - pw) * 0.5;
    let py = (sh - ph) * 0.5;
    let compact_w = pw < 620.0;
    let compact_h = ph < 440.0;

    draw_rectangle(px, py, pw, ph, Color::from_rgba(18, 38, 29, 252));
    draw_rectangle_lines(px, py, pw, ph, 3.0, Color::from_rgba(232, 194, 88, 255));

    // Detailed gallery view for one chosen suit
    if let Some(suit) = *selected_suit {
        let title = format!("Famille : {}", suit.label());
        let mut tfs = if compact_w || compact_h { 24.0f32 } else { 34.0f32 };
        while tfs > 18.0 && measure_text(&title, None, tfs as u16, 1.0).width > pw - 36.0 {
            tfs -= 1.0;
        }
        let td = measure_text(&title, None, tfs as u16, 1.0);
        draw_text(
            &title,
            px + (pw - td.width) * 0.5,
            py + if compact_h { 30.0 } else { 44.0 },
            tfs,
            Color::from_rgba(255, 222, 108, 255),
        );
        let note = match suit {
            Suit::Season => "Toutes les Saisons s'associent entre elles !",
            _ => "Associez 2 tuiles identiques et libres.",
        };
        draw_centered_wrapped_text(
            note,
            px + pw * 0.5,
            py + if compact_h { 52.0 } else { 74.0 },
            pw - 40.0,
            if compact_w || compact_h { 15.0 } else { 20.0 },
            if compact_w || compact_h { 18.0 } else { 24.0 },
            Color::from_rgba(218, 232, 220, 235),
        );

        let entries = all_tiles_of_suit(suit);
        let cols = if compact_w { entries.len().min(3) } else { entries.len().min(5) };
        let rows = entries.len().div_ceil(cols);
        let top_off = if compact_h { 64.0 } else { 92.0 };
        let bot_off = if compact_h { 58.0 } else { 80.0 };
        let cell_w = ((pw - 36.0) / cols as f32).clamp(86.0, 180.0);
        let cell_h = ((ph - top_off - bot_off) / rows as f32).clamp(78.0, 178.0);
        let grid_w = cell_w * cols as f32;
        let grid_h = cell_h * rows as f32;
        let start_x = px + (pw - grid_w) * 0.5;
        let start_y = py + top_off + ((ph - top_off - bot_off) - grid_h) * 0.5;

        for (i, (kind, name)) in entries.iter().enumerate() {
            let r = i / cols;
            let c = i % cols;
            let in_this_row = (entries.len() - r * cols).min(cols);
            let row_offset = (cols - in_this_row) as f32 * cell_w * 0.5;
            let cx = start_x + row_offset + c as f32 * cell_w;
            let cy = start_y + r as f32 * cell_h;

            draw_rectangle(
                cx + 4.0,
                cy + 4.0,
                cell_w - 8.0,
                cell_h - 8.0,
                Color::from_rgba(24, 48, 38, 235),
            );
            draw_rectangle_lines(
                cx + 4.0,
                cy + 4.0,
                cell_w - 8.0,
                cell_h - 8.0,
                1.5,
                Color::new(suit.color().r, suit.color().g, suit.color().b, 0.7),
            );

            let th = (cell_h * 0.54).clamp(36.0, 96.0);
            let tw = (th / 1.30).min(cell_w - 22.0);
            let tx = cx + (cell_w - tw) * 0.46;
            let ty = cy + 8.0;
            draw_tile_25d(
                assets,
                settings,
                *kind,
                TileMaterial::Normal,
                false,
                Rect::new(tx, ty, tw, th),
                4.0,
                true,
                false,
                false,
                false,
            );

            let nfs = if compact_w || compact_h { 14.0 } else { 20.0 };
            let nd = measure_text(name, None, nfs as u16, 1.0);
            draw_text(
                name,
                cx + (cell_w - nd.width) * 0.5,
                ty + th + nfs + 2.0,
                nfs,
                Color::from_rgba(250, 246, 232, 255),
            );
            let pts = format!("{} pts", kind.base_points());
            let pfs = if compact_w || compact_h { 13.0 } else { 18.0 };
            let pd = measure_text(&pts, None, pfs as u16, 1.0);
            draw_text(
                &pts,
                cx + (cell_w - pd.width) * 0.5,
                ty + th + nfs + pfs + 5.0,
                pfs,
                Color::from_rgba(250, 212, 98, 240),
            );
        }

        let gap = 12.0;
        let bw = ((pw - 40.0 - gap) * 0.5).min(240.0);
        let bh = if compact_h { 38.0 } else { 46.0 };
        let bx = px + (pw - (bw * 2.0 + gap)) * 0.5;
        let by = py + ph - bh - 12.0;
        let back_btn = Button::new(
            Rect::new(bx, by, bw, bh),
            if compact_w { "Retour" } else { "Retour aux familles" },
            Color::from_rgba(44, 92, 112, 255),
        );
        let close_btn = Button::new(
            Rect::new(bx + bw + gap, by, bw, bh),
            "Fermer",
            Color::from_rgba(124, 58, 48, 255),
        );
        if back_btn.draw_and_check() {
            *selected_suit = None;
        }
        return close_btn.draw_and_check() || is_key_pressed(KeyCode::Escape);
    }

    // Overview mode: 6 clickable, properly wrapped family cards
    let title = if show_ascension_stats {
        "Guide des Familles & Bonus"
    } else {
        "Guide des Familles"
    };
    let mut tfs = if compact_w || compact_h { 24.0f32 } else { 34.0f32 };
    while tfs > 18.0 && measure_text(title, None, tfs as u16, 1.0).width > pw - 36.0 {
        tfs -= 1.0;
    }
    let td = measure_text(title, None, tfs as u16, 1.0);
    draw_text(
        title,
        px + (pw - td.width) * 0.5,
        py + if compact_h { 30.0 } else { 42.0 },
        tfs,
        Color::from_rgba(255, 220, 106, 255),
    );
    let guide_note = if compact_w {
        "Cliquez une famille. OR=x2/+2P | JD=+1M | ?=Joker"
    } else {
        "Cliquez sur une famille pour voir TOUTES ses tuiles. OR (x2 Base, +2P), JD (+1 Mult), ? JOKER."
    };
    draw_centered_wrapped_text(
        guide_note,
        px + pw * 0.5,
        py + if compact_h { 52.0 } else { 70.0 },
        pw - 36.0,
        if compact_w || compact_h { 14.0 } else { 19.0 },
        if compact_w || compact_h { 17.0 } else { 22.0 },
        Color::from_rgba(214, 228, 218, 235),
    );

    let families: [(Suit, &str, &str, TileKind, TileKind); 6] = [
        (
            Suit::Bamboo,
            "1 a 9 (tiges de bambou + grue)",
            "Base: 17 a 33 pts",
            TileKind::Bamboo(1),
            TileKind::Bamboo(5),
        ),
        (
            Suit::Circle,
            "1 a 9 (pieces lotus bleues)",
            "Base: 17 a 33 pts",
            TileKind::Circle(1),
            TileKind::Circle(6),
        ),
        (
            Suit::Character,
            "1 a 9 + sceau rouge Wan",
            "Base: 17 a 33 pts",
            TileKind::Character(3),
            TileKind::Character(8),
        ),
        (
            Suit::Wind,
            "4 Vents : Est (E), Sud (S), Ouest (O), Nord (N)",
            "Base: 32 pts",
            TileKind::Wind(WindDir::East),
            TileKind::Wind(WindDir::North),
        ),
        (
            Suit::Dragon,
            "3 Dragons : Rouge (R), Vert (V), Bleu (B)",
            "Base: 40 pts",
            TileKind::Dragon(DragonKind::Red),
            TileKind::Dragon(DragonKind::Green),
        ),
        (
            Suit::Season,
            "Printemps, Ete, Automne, Hiver (toutes compatibles !)",
            "Base: 50 pts",
            TileKind::Season(1),
            TileKind::Season(3),
        ),
    ];

    let gap = if compact_w || compact_h { 8.0 } else { 16.0 };
    let cols = if compact_w { 1 } else { 2 };
    let rows = 6 / cols;
    let grid_top = py + if compact_h { 64.0 } else { 90.0 };
    let grid_bot = py + ph - if compact_h { 56.0 } else { 70.0 };
    let card_w = (pw - 36.0 - gap * (cols - 1) as f32) / cols as f32;
    let card_h = ((grid_bot - grid_top - gap * (rows - 1) as f32) / rows as f32).max(58.0);
    let (mx, my) = mouse_position();

    for (idx, &(suit, desc, base_txt, sample_a, sample_b)) in families.iter().enumerate() {
        let c = idx % cols;
        let r = idx / cols;
        let cx = px + 18.0 + (c as f32) * (card_w + gap);
        let cy = grid_top + (r as f32) * (card_h + gap);
        let rect = Rect::new(cx, cy, card_w, card_h);
        let hovered = rect.contains(Vec2::new(mx, my));

        draw_rectangle(
            cx,
            cy,
            card_w,
            card_h,
            if hovered {
                Color::from_rgba(32, 62, 48, 248)
            } else {
                Color::from_rgba(24, 48, 38, 240)
            },
        );
        draw_rectangle(cx, cy, 8.0, card_h, suit.color());
        draw_rectangle_lines(
            cx,
            cy,
            card_w,
            card_h,
            if hovered { 2.8 } else { 1.5 },
            if hovered {
                Color::from_rgba(255, 218, 92, 255)
            } else {
                Color::from_rgba(166, 158, 122, 160)
            },
        );

        let th = (card_h * 0.72).clamp(36.0, 88.0);
        let tw = th / 1.30;
        let ty = cy + (card_h - th) * 0.46;
        draw_tile_25d(
            assets,
            settings,
            sample_a,
            TileMaterial::Normal,
            false,
            Rect::new(cx + 14.0, ty, tw, th),
            3.5,
            true,
            false,
            false,
            false,
        );
        let text_x = if compact_w && card_w < 340.0 {
            cx + 24.0 + tw
        } else {
            draw_tile_25d(
                assets,
                settings,
                sample_b,
                TileMaterial::Normal,
                false,
                Rect::new(cx + 18.0 + tw * 1.06, ty, tw, th),
                3.5,
                true,
                false,
                false,
                false,
            );
            cx + 28.0 + tw * 2.16
        };
        let text_max_w = (cx + card_w - text_x - 10.0).max(90.0);
        let f_title = if compact_w || compact_h { 19.0 } else { 26.0 };
        let f_body = if compact_w || compact_h { 14.0 } else { 19.0 };

        draw_text(
            suit.label(),
            text_x,
            cy + f_title + 3.0,
            f_title,
            Color::from_rgba(255, 244, 210, 255),
        );

        let mut next_y = draw_wrapped_text(
            desc,
            text_x,
            cy + f_title + f_body + 6.0,
            text_max_w,
            f_body,
            f_body + 2.0,
            Color::from_rgba(214, 228, 216, 235),
        );
        if next_y + f_body <= cy + card_h + 4.0 {
            draw_text(
                base_txt,
                text_x,
                next_y + 1.0,
                f_body,
                Color::from_rgba(246, 208, 102, 245),
            );
            next_y += f_body + 3.0;
        }

        if show_ascension_stats && next_y + f_body <= cy + card_h + 4.0 {
            let bonus_str = format!(
                "+{}B +{}M | {} tuiles",
                suit_base_bonus[idx], suit_mult_bonus[idx], remaining_by_suit[idx]
            );
            draw_wrapped_text(
                &bonus_str,
                text_x,
                next_y,
                text_max_w,
                f_body - 1.0,
                f_body + 1.0,
                Color::from_rgba(128, 232, 190, 250),
            );
        }

        if hovered && is_mouse_button_pressed(MouseButton::Left) {
            *selected_suit = Some(suit);
        }
    }

    let close_btn = Button::new(
        Rect::new(px + (pw - 220.0) * 0.5, py + ph - 62.0, 220.0, 46.0),
        "Fermer",
        Color::from_rgba(124, 58, 48, 255),
    );
    close_btn.draw_and_check() || is_key_pressed(KeyCode::Escape)
}

/// Draws a compact progress bar inside locked Codex / Unlock cards.
fn draw_codex_progress_bar(x: f32, y: f32, w: f32, h: f32, ratio: f32, accent: Color) {
    draw_rectangle(x, y, w, h, Color::from_rgba(14, 20, 18, 235));
    let fill_w = (w - 2.0) * ratio.clamp(0.0, 1.0);
    if fill_w > 0.5 {
        draw_rectangle(x + 1.0, y + 1.0, fill_w, h - 2.0, accent);
    }
    draw_rectangle_lines(x, y, w, h, 1.0, Color::from_rgba(132, 146, 138, 175));
}

/// Draws the wide 7-tab paginated Collection / Codex modal with mystery `???` locked items,
/// live progress bars, unlockable Score-Tier VFX/SFX effects, Boss personas, and details.
pub fn draw_collection_modal(
    assets: &TileAssets,
    meta: &MetaProgress,
    tab: &mut CollectionTab,
    talisman_filter: &mut Option<TalismanCategory>,
    page: &mut usize,
    selected_detail: &mut Option<CollectionItem>,
) -> CollectionAction {
    let sw = screen_width();
    let sh = screen_height();
    let mut preview_effect: Option<ScoreEffectTier> = None;

    draw_rectangle(0.0, 0.0, sw, sh, Color::from_rgba(4, 10, 8, 206));

    let pw = (sw * 0.96).min(1240.0);
    let ph = (sh * 0.94).min(740.0);
    let px = (sw - pw) * 0.5;
    let py = (sh - ph) * 0.5;
    let narrow_tabs = pw < 820.0;
    let compact_h = ph < 460.0;

    draw_rectangle(px, py, pw, ph, Color::from_rgba(16, 34, 26, 253));
    draw_rectangle_lines(px, py, pw, ph, 3.0, Color::from_rgba(232, 194, 88, 255));

    let total_seen = meta.total_codex_seen();
    let total_max = MetaProgress::total_codex_count();
    let total_unlocks = UnlockCondition::all().len();
    let fx_unlocked_cnt = ScoreEffectTier::all()
        .into_iter()
        .filter(|e| e.is_unlocked(meta))
        .count();
    let title = if narrow_tabs {
        format!("Codex {total_seen}/{total_max} | Unlocks {}/{total_unlocks}", meta.unlocked_condition_count())
    } else {
        format!(
            "Collection & Codex ({total_seen} / {total_max})   |   Defis Unlock : {} / {total_unlocks}",
            meta.unlocked_condition_count()
        )
    };
    let mut title_fs = if narrow_tabs || compact_h { 21.0f32 } else { 30.0f32 };
    while title_fs > 15.0 && measure_text(&title, None, title_fs as u16, 1.0).width > pw - 28.0 {
        title_fs -= 1.0;
    }
    let td = measure_text(&title, None, title_fs as u16, 1.0);
    draw_text(
        &title,
        px + (pw - td.width) * 0.5,
        py + if compact_h { 28.0 } else { 36.0 },
        title_fs,
        Color::from_rgba(255, 222, 108, 255),
    );

    let (mx, my) = mouse_position();
    let detail_open = selected_detail.is_some();

    // 7-Tab Bar (4+3 on narrow phones, 1x7 on wide screens)
    let tabs = [
        (CollectionTab::Talismans, format!("Talismans {}/{}", meta.seen_talismans.len(), TalismanKind::all().len())),
        (CollectionTab::Seals, format!("Sceaux {}/{}", meta.seen_seals.len(), RuleSealKind::all().len())),
        (CollectionTab::Spells, format!("Sorts {}/{}", meta.seen_spells.len(), SpellKind::all().len())),
        (CollectionTab::Effects, format!("Effets {fx_unlocked_cnt}/6")),
        (CollectionTab::SpecialTiles, "Tuiles (6)".to_string()),
        (CollectionTab::Bosses, format!("Boss {}/6", meta.seen_boss_ids.len())),
        (CollectionTab::Unlocks, format!("Unlocks {}/{total_unlocks}", meta.unlocked_condition_count())),
    ];
    let pad_side = if narrow_tabs { 12.0 } else { 22.0 };
    let tab_cols = if narrow_tabs { 4usize } else { 7usize };
    let tab_rows = tabs.len().div_ceil(tab_cols);
    let tab_gap = 6.0;
    let tab_w = (pw - pad_side * 2.0 - tab_gap * (tab_cols - 1) as f32) / tab_cols as f32;
    let tab_y = py + if compact_h { 36.0 } else { 48.0 };
    let tab_h = if narrow_tabs || compact_h { 32.0 } else { 42.0 };
    for (i, (t_id, t_lbl)) in tabs.iter().enumerate() {
        let tr = i / tab_cols;
        let tc = i % tab_cols;
        let row_len = if tr == tab_rows - 1 {
            tabs.len() - tr * tab_cols
        } else {
            tab_cols
        };
        let row_total_w = row_len as f32 * tab_w + (row_len.saturating_sub(1)) as f32 * tab_gap;
        let row_x0 = px + (pw - row_total_w) * 0.5;
        let rect = Rect::new(
            row_x0 + tc as f32 * (tab_w + tab_gap),
            tab_y + tr as f32 * (tab_h + tab_gap),
            tab_w,
            tab_h,
        );
        let active = *tab == *t_id;
        let hov = !detail_open && rect.contains(Vec2::new(mx, my));
        draw_rectangle(
            rect.x,
            rect.y,
            rect.w,
            rect.h,
            if active {
                Color::from_rgba(52, 108, 82, 255)
            } else if hov {
                Color::from_rgba(38, 66, 54, 245)
            } else {
                Color::from_rgba(24, 42, 34, 235)
            },
        );
        draw_rectangle_lines(
            rect.x,
            rect.y,
            rect.w,
            rect.h,
            if active { 2.5 } else { 1.5 },
            if active {
                Color::from_rgba(255, 218, 96, 255)
            } else {
                Color::from_rgba(128, 148, 134, 175)
            },
        );
        let mut tfs = if narrow_tabs || compact_h { 14.0f32 } else { 16.0f32 };
        while tfs > 11.0 && measure_text(t_lbl, None, tfs as u16, 1.0).width > rect.w - 6.0 {
            tfs -= 1.0;
        }
        let ld = measure_text(t_lbl, None, tfs as u16, 1.0);
        draw_text(
            t_lbl,
            rect.x + (rect.w - ld.width) * 0.5,
            rect.y + tab_h * 0.65,
            tfs,
            if active { WHITE } else { Color::from_rgba(208, 224, 214, 230) },
        );
        if hov && is_mouse_button_pressed(MouseButton::Left) && *tab != *t_id {
            *tab = *t_id;
            *page = 0;
        }
    }

    let content_top = tab_y + tab_rows as f32 * tab_h + (tab_rows.saturating_sub(1)) as f32 * tab_gap + 10.0;
    let content_bottom = py + ph - if compact_h { 54.0 } else { 68.0 };
    let content_h = (content_bottom - content_top).max(120.0);
    let inner_x = px + pad_side;
    let inner_w = pw - pad_side * 2.0;

    let bosses: [(u8, &str, &str, &str); 6] = [
        (0, "Kurogiri - Brouillard", "Maitre du Brouillard", "Tuiles du bas (z=0) face cachee tant qu'elles sont bloquees."),
        (1, "Fujin - Vent Contraire", "Esprit des Vents", "Une famille aleatoire rapporte 0 Base (le combo continue !)."),
        (2, "Shogun - Taxe Imperiale", "Collecteur Imperial", "Melanger le plateau coute 3 Pieces au lieu d'etre gratuit."),
        (3, "Kitsune - Coupure Combo", "Renard Coupe-Combo", "Changer de famille en cours de serie retire 40 points."),
        (4, "Juge - Oeil de Verite", "Oeil Inflexible", "Tous les Jokers (?) sont neutralises sur ce Boss !"),
        (5, "Moine - Sceau Silence", "Gardien Muet", "Desactive la moitie gauche de vos Talismans (reordonnez !)."),
    ];

    let mut show_pager: Option<usize> = None; // total_pages

    match *tab {
        CollectionTab::Talismans => {
            // 8 Category sub-filter pills (2x4 on narrow phones, 1x8 on wide screens)
            let p_cols = if narrow_tabs { 4usize } else { 8usize };
            let p_rows = 8 / p_cols;
            let pill_gap = 5.0;
            let pill_w = (inner_w - pill_gap * (p_cols - 1) as f32) / p_cols as f32;
            let pill_h = if narrow_tabs || compact_h { 26.0 } else { 34.0 };
            let all_opts: [Option<TalismanCategory>; 8] = [
                None,
                Some(TalismanCategory::Famille),
                Some(TalismanCategory::Combo),
                Some(TalismanCategory::Joker),
                Some(TalismanCategory::Economie),
                Some(TalismanCategory::Vitesse),
                Some(TalismanCategory::Arcane),
                Some(TalismanCategory::Legendaire),
            ];
            for (i, opt) in all_opts.iter().enumerate() {
                let pr = i / p_cols;
                let pc = i % p_cols;
                let rect = Rect::new(
                    inner_x + pc as f32 * (pill_w + pill_gap),
                    content_top + pr as f32 * (pill_h + pill_gap),
                    pill_w,
                    pill_h,
                );
                let active = *talisman_filter == *opt;
                let hov = !detail_open && rect.contains(Vec2::new(mx, my));
                let col = opt.map_or(Color::from_rgba(148, 178, 162, 255), |c| c.color());
                draw_rectangle(
                    rect.x,
                    rect.y,
                    rect.w,
                    rect.h,
                    if active {
                        Color::from_rgba(44, 72, 60, 255)
                    } else if hov {
                        Color::from_rgba(34, 54, 46, 240)
                    } else {
                        Color::from_rgba(22, 36, 30, 230)
                    },
                );
                draw_rectangle_lines(
                    rect.x,
                    rect.y,
                    rect.w,
                    rect.h,
                    if active { 2.0 } else { 1.0 },
                    if active { col } else { Color::from_rgba(92, 114, 102, 160) },
                );
                let lbl = opt.map_or("Tous", |c| c.label());
                let mut pfs = if narrow_tabs || compact_h { 14.0f32 } else { 16.0f32 };
                while pfs > 11.0 && measure_text(lbl, None, pfs as u16, 1.0).width > rect.w - 6.0 {
                    pfs -= 1.0;
                }
                let ld = measure_text(lbl, None, pfs as u16, 1.0);
                draw_text(
                    lbl,
                    rect.x + (rect.w - ld.width) * 0.5,
                    rect.y + pill_h * 0.70,
                    pfs,
                    if active { WHITE } else { Color::from_rgba(196, 214, 204, 225) },
                );
                if hov && is_mouse_button_pressed(MouseButton::Left) {
                    *talisman_filter = *opt;
                    *page = 0;
                }
            }

            let list: Vec<TalismanKind> = TalismanKind::all()
                .into_iter()
                .filter(|t| talisman_filter.is_none_or(|c| t.category() == c))
                .collect();
            let grid_y = content_top + p_rows as f32 * pill_h + (p_rows.saturating_sub(1)) as f32 * pill_gap + 10.0;
            let cols = if pw < 540.0 { 2 } else if pw < 860.0 { 3 } else { 5 };
            let rows = if content_bottom - grid_y < 280.0 { 2 } else { 3 };
            let per_page = cols * rows;
            let total_pages = list.len().div_ceil(per_page).max(1);
            if *page >= total_pages {
                *page = 0;
            }
            if total_pages > 1 {
                show_pager = Some(total_pages);
            }
            let slice_start = *page * per_page;
            let slice_end = (slice_start + per_page).min(list.len());
            let page_items = &list[slice_start..slice_end];

            let gap = if narrow_tabs || compact_h { 7.0 } else { 10.0 };
            let cw = (inner_w - gap * (cols - 1) as f32) / cols as f32;
            let ch = ((content_bottom - grid_y - gap * (rows - 1) as f32) / rows as f32).clamp(64.0, 132.0);

            for (i, &t) in page_items.iter().enumerate() {
                let r = i / cols;
                let c = i % cols;
                let rect = Rect::new(inner_x + c as f32 * (cw + gap), grid_y + r as f32 * (ch + gap), cw, ch);
                let unlocked = t.is_unlocked(meta);
                let seen = meta.seen_talismans.contains(&t);
                let hov = !detail_open && rect.contains(Vec2::new(mx, my));
                let bg = if !unlocked {
                    Color::from_rgba(24, 22, 26, 240)
                } else if seen {
                    Color::from_rgba(24, 48, 38, 248)
                } else {
                    Color::from_rgba(26, 34, 32, 232)
                };
                draw_rectangle(rect.x, rect.y, rect.w, rect.h, bg);
                let stripe = if !unlocked {
                    Color::from_rgba(128, 62, 56, 255)
                } else {
                    t.rarity().color()
                };
                draw_rectangle(rect.x, rect.y, rect.w, 6.0, stripe);
                draw_rectangle_lines(
                    rect.x,
                    rect.y,
                    rect.w,
                    rect.h,
                    if hov { 2.8 } else { 1.4 },
                    if hov {
                        Color::from_rgba(255, 220, 96, 255)
                    } else if unlocked && seen {
                        t.accent()
                    } else {
                        Color::from_rgba(110, 118, 114, 165)
                    },
                );

                // Rarity pill top-right
                let r_tag = t.rarity().short_tag();
                draw_rectangle(rect.x + rect.w - 28.0, rect.y + 9.0, 22.0, 19.0, t.rarity().color());
                draw_text(r_tag, rect.x + rect.w - 22.0, rect.y + 24.0, 16.0, Color::from_rgba(16, 18, 16, 255));

                // Category mini-tag top-left (generic label when locked)
                draw_text(
                    if unlocked { t.category().label() } else { "Secret" },
                    rect.x + 8.0,
                    rect.y + 24.0,
                    15.0,
                    if unlocked { t.category().color() } else { Color::from_rgba(182, 132, 126, 230) },
                );

                if !unlocked {
                    // Strict mystery silhouette: NO name, NO emblem, visible condition + progress bar!
                    draw_centered_wrapped_text(
                        "???",
                        rect.x + rect.w * 0.5,
                        rect.y + ch * 0.42,
                        rect.w - 14.0,
                        if ch < 90.0 { 22.0 } else { 28.0 },
                        28.0,
                        Color::from_rgba(168, 152, 156, 235),
                    );
                    if let Some(cond) = t.unlock_condition() {
                        draw_centered_wrapped_text(
                            cond.requirement_text(),
                            rect.x + rect.w * 0.5,
                            rect.y + ch * 0.65,
                            rect.w - 12.0,
                            if narrow_tabs || ch < 100.0 { 11.0 } else { 13.0 },
                            14.0,
                            Color::from_rgba(236, 192, 134, 240),
                        );
                        draw_codex_progress_bar(
                            rect.x + 10.0,
                            rect.y + ch - 13.0,
                            rect.w - 20.0,
                            7.0,
                            cond.progress_ratio(meta),
                            Color::from_rgba(232, 152, 72, 255),
                        );
                    }
                } else if seen {
                    let pt_h = (ch - 38.0).clamp(48.0, 72.0);
                    let pt_w = pt_h * 0.76;
                    draw_power_tile_25d(
                        assets,
                        Rect::new(rect.x + 8.0, rect.y + 30.0, pt_w, pt_h),
                        t.rarity().color(),
                        false,
                        t.index(),
                        1,
                        "",
                        if hov { 0.2 } else { 0.0 },
                        hov,
                        false,
                    );
                    draw_centered_wrapped_text(
                        t.title(),
                        rect.x + pt_w + 10.0 + (rect.w - pt_w - 16.0) * 0.5,
                        rect.y + ch * 0.54,
                        rect.w - pt_w - 18.0,
                        if narrow_tabs { 15.0 } else { 17.0 },
                        19.0,
                        WHITE,
                    );
                } else {
                    draw_centered_wrapped_text(
                        "??? (Boutique)",
                        rect.x + rect.w * 0.5,
                        rect.y + ch * 0.56,
                        rect.w - 14.0,
                        17.0,
                        20.0,
                        Color::from_rgba(168, 182, 176, 225),
                    );
                }
                if hov && is_mouse_button_pressed(MouseButton::Left) {
                    *selected_detail = Some(CollectionItem::Talisman(t));
                }
            }
        }
        CollectionTab::Seals => {
            let all_s = RuleSealKind::all();
            let cols = if pw < 540.0 { 2 } else if pw < 820.0 { 3 } else { 4 };
            let rows = if content_h < 280.0 { 2 } else { 3 };
            let per_page = cols * rows;
            let total_pages = all_s.len().div_ceil(per_page).max(1);
            if *page >= total_pages {
                *page = 0;
            }
            if total_pages > 1 {
                show_pager = Some(total_pages);
            }
            let start = *page * per_page;
            let end = (start + per_page).min(all_s.len());
            let gap = if narrow_tabs || compact_h { 8.0 } else { 10.0 };
            let cw = (inner_w - gap * (cols - 1) as f32) / cols as f32;
            let ch = ((content_h - 10.0 - gap * (rows - 1) as f32) / rows as f32).clamp(86.0, 148.0);
            for (i, &s) in all_s[start..end].iter().enumerate() {
                let r = i / cols;
                let c = i % cols;
                let rect = Rect::new(inner_x + c as f32 * (cw + gap), content_top + 6.0 + r as f32 * (ch + gap), cw, ch);
                let unlocked = s.is_unlocked(meta);
                let seen = meta.seen_seals.contains(&s);
                let hov = !detail_open && rect.contains(Vec2::new(mx, my));
                draw_rectangle(
                    rect.x,
                    rect.y,
                    rect.w,
                    rect.h,
                    if !unlocked {
                        Color::from_rgba(28, 22, 26, 240)
                    } else if seen {
                        Color::from_rgba(36, 26, 48, 248)
                    } else {
                        Color::from_rgba(26, 30, 32, 232)
                    },
                );
                draw_rectangle(rect.x, rect.y, rect.w, 6.0, if unlocked { s.accent() } else { Color::from_rgba(128, 62, 56, 255) });
                draw_rectangle_lines(
                    rect.x,
                    rect.y,
                    rect.w,
                    rect.h,
                    if hov { 2.8 } else { 1.4 },
                    if hov { Color::from_rgba(255, 218, 92, 255) } else { s.rarity().color() },
                );
                draw_text(s.rarity().label(), rect.x + 10.0, rect.y + 24.0, 15.0, s.rarity().color());
                if !unlocked {
                    draw_centered_wrapped_text("???", rect.x + rect.w * 0.5, rect.y + ch * 0.42, rect.w - 16.0, 26.0, 28.0, Color::from_rgba(168, 152, 156, 235));
                    if let Some(cond) = s.unlock_condition() {
                        draw_centered_wrapped_text(
                            cond.requirement_text(),
                            rect.x + rect.w * 0.5,
                            rect.y + ch * 0.66,
                            rect.w - 16.0,
                            if narrow_tabs { 12.0 } else { 14.0 },
                            16.0,
                            Color::from_rgba(236, 192, 134, 240),
                        );
                        draw_codex_progress_bar(
                            rect.x + 12.0,
                            rect.y + ch - 14.0,
                            rect.w - 24.0,
                            8.0,
                            cond.progress_ratio(meta),
                            Color::from_rgba(232, 152, 72, 255),
                        );
                    }
                } else if seen {
                    draw_power_tile_25d(
                        assets,
                        Rect::new(rect.x + 10.0, rect.y + 30.0, 44.0, 56.0),
                        s.rarity().color(),
                        true,
                        s.index(),
                        1,
                        s.effect_badge(),
                        if hov { 0.2 } else { 0.0 },
                        hov,
                        false,
                    );
                    let tx = rect.x + 62.0;
                    let tw = (rect.w - 70.0).max(60.0);
                    draw_wrapped_text(s.title(), tx, rect.y + 42.0, tw, if narrow_tabs { 15.0 } else { 18.0 }, 18.0, WHITE);
                    if ch >= 104.0 {
                        draw_wrapped_text(s.description(), rect.x + 10.0, rect.y + 98.0, rect.w - 18.0, 14.0, 16.0, Color::from_rgba(216, 228, 220, 235));
                    }
                } else {
                    draw_centered_wrapped_text("???", rect.x + rect.w * 0.5, rect.y + 52.0, rect.w - 16.0, 22.0, 24.0, Color::from_rgba(224, 174, 138, 235));
                    draw_centered_wrapped_text("Boutique Ascension", rect.x + rect.w * 0.5, rect.y + 84.0, rect.w - 18.0, 16.0, 19.0, Color::from_rgba(216, 228, 220, 235));
                }
                if hov && is_mouse_button_pressed(MouseButton::Left) {
                    *selected_detail = Some(CollectionItem::Seal(s));
                }
            }
        }
        CollectionTab::Spells => {
            let all_sp = SpellKind::all();
            let cols = if pw < 540.0 { 2 } else if pw < 820.0 { 3 } else { 5 };
            let rows = 2usize;
            let per_page = cols * rows;
            let total_pages = all_sp.len().div_ceil(per_page).max(1);
            if *page >= total_pages {
                *page = 0;
            }
            if total_pages > 1 {
                show_pager = Some(total_pages);
            }
            let start = *page * per_page;
            let end = (start + per_page).min(all_sp.len());
            let gap = if narrow_tabs || compact_h { 8.0 } else { 12.0 };
            let cw = (inner_w - gap * (cols - 1) as f32) / cols as f32;
            let ch = ((content_h - 12.0 - gap) / rows as f32).clamp(96.0, 210.0);
            for (i, &sp) in all_sp[start..end].iter().enumerate() {
                let r = i / cols;
                let c = i % cols;
                let rect = Rect::new(inner_x + c as f32 * (cw + gap), content_top + 6.0 + r as f32 * (ch + gap), cw, ch);
                let unlocked = sp.is_unlocked(meta);
                let seen = meta.seen_spells.contains(&sp);
                let hov = !detail_open && rect.contains(Vec2::new(mx, my));
                draw_rectangle(
                    rect.x,
                    rect.y,
                    rect.w,
                    rect.h,
                    if !unlocked {
                        Color::from_rgba(24, 22, 32, 240)
                    } else if seen {
                        Color::from_rgba(26, 30, 56, 248)
                    } else {
                        Color::from_rgba(24, 28, 36, 234)
                    },
                );
                draw_rectangle(rect.x, rect.y, rect.w, 7.0, if unlocked { sp.accent() } else { Color::from_rgba(128, 62, 56, 255) });
                draw_rectangle_lines(
                    rect.x,
                    rect.y,
                    rect.w,
                    rect.h,
                    if hov { 2.8 } else { 1.5 },
                    if hov { Color::from_rgba(255, 220, 96, 255) } else { sp.rarity().color() },
                );
                draw_text(sp.rarity().label(), rect.x + 10.0, rect.y + 24.0, 15.0, sp.rarity().color());
                if unlocked {
                    draw_text(&format!("{} P", sp.price()), rect.x + rect.w - 38.0, rect.y + 24.0, 15.0, Color::from_rgba(255, 222, 108, 245));
                }
                if !unlocked {
                    draw_centered_wrapped_text("???", rect.x + rect.w * 0.5, rect.y + ch * 0.42, rect.w - 18.0, 28.0, 30.0, Color::from_rgba(168, 152, 156, 235));
                    if let Some(cond) = sp.unlock_condition() {
                        draw_centered_wrapped_text(
                            cond.requirement_text(),
                            rect.x + rect.w * 0.5,
                            rect.y + ch * 0.68,
                            rect.w - 16.0,
                            if narrow_tabs { 12.0 } else { 14.0 },
                            17.0,
                            Color::from_rgba(236, 192, 134, 240),
                        );
                        draw_codex_progress_bar(
                            rect.x + 12.0,
                            rect.y + ch - 14.0,
                            rect.w - 24.0,
                            8.0,
                            cond.progress_ratio(meta),
                            Color::from_rgba(148, 136, 252, 255),
                        );
                    }
                } else if seen {
                    let st_h = (ch * 0.36).clamp(38.0, 62.0);
                    let st_w = st_h * 0.77;
                    draw_spell_tile_25d(
                        assets,
                        Rect::new(rect.x + rect.w * 0.5 - st_w * 0.5, rect.y + 26.0, st_w, st_h),
                        sp.rarity().color(),
                        sp.index(),
                        if compact_h { "" } else { sp.effect_badge() },
                        if hov { 0.2 } else { 0.0 },
                        hov,
                        false,
                    );
                    let t_y = rect.y + 28.0 + st_h + 18.0;
                    draw_centered_wrapped_text(sp.title(), rect.x + rect.w * 0.5, t_y, rect.w - 10.0, if compact_h { 15.0 } else { 19.0 }, 19.0, WHITE);
                    if ch >= 145.0 {
                        draw_centered_wrapped_text(sp.description(), rect.x + rect.w * 0.5, t_y + 24.0, rect.w - 14.0, 14.0, 17.0, Color::from_rgba(216, 224, 242, 235));
                    }
                } else {
                    draw_centered_wrapped_text("???", rect.x + rect.w * 0.5, rect.y + ch * 0.45, rect.w - 18.0, 26.0, 28.0, GRAY);
                    draw_centered_wrapped_text("Apparait dans la Boutique Ascension", rect.x + rect.w * 0.5, rect.y + ch * 0.68, rect.w - 18.0, 16.0, 20.0, Color::from_rgba(176, 186, 208, 220));
                }
                if hov && is_mouse_button_pressed(MouseButton::Left) {
                    *selected_detail = Some(CollectionItem::Spell(sp));
                }
            }
        }
        CollectionTab::Effects => {
            let all_fx = ScoreEffectTier::all();
            let cols = if pw < 620.0 { 2usize } else { 3usize };
            let rows = all_fx.len().div_ceil(cols);
            let gap = if narrow_tabs || compact_h { 8.0 } else { 14.0 };
            let cw = (inner_w - gap * (cols - 1) as f32) / cols as f32;
            let ch = ((content_h - 12.0 - gap * (rows - 1) as f32) / rows as f32).clamp(90.0, 200.0);
            for (i, &ef) in all_fx.iter().enumerate() {
                let r = i / cols;
                let c = i % cols;
                let rect = Rect::new(inner_x + c as f32 * (cw + gap), content_top + 8.0 + r as f32 * (ch + gap), cw, ch);
                let unlocked = ef.is_unlocked(meta);
                let hov = !detail_open && rect.contains(Vec2::new(mx, my));
                draw_rectangle(
                    rect.x,
                    rect.y,
                    rect.w,
                    rect.h,
                    if unlocked {
                        Color::from_rgba(24, 38, 42, 248)
                    } else {
                        Color::from_rgba(24, 22, 26, 240)
                    },
                );
                draw_rectangle(rect.x, rect.y, rect.w, 8.0, if unlocked { ef.accent() } else { Color::from_rgba(128, 62, 56, 255) });
                draw_rectangle_lines(
                    rect.x,
                    rect.y,
                    rect.w,
                    rect.h,
                    if hov { 3.0 } else { 1.6 },
                    if hov { Color::from_rgba(255, 220, 96, 255) } else if unlocked { ef.accent() } else { Color::from_rgba(110, 118, 114, 165) },
                );
                draw_text(ef.rarity().label(), rect.x + 10.0, rect.y + 25.0, if narrow_tabs { 13.0 } else { 15.0 }, ef.rarity().color());
                let th_lbl = if narrow_tabs {
                    format!("{} pts", ef.threshold())
                } else {
                    format!(">= {} pts", ef.threshold())
                };
                let th_fs = if narrow_tabs { 13.0 } else { 15.0 };
                let th_d = measure_text(&th_lbl, None, th_fs as u16, 1.0);
                draw_text(&th_lbl, rect.x + rect.w - th_d.width - 10.0, rect.y + 25.0, th_fs, Color::from_rgba(255, 224, 118, 245));
                if unlocked {
                    draw_circle(rect.x + rect.w * 0.5, rect.y + ch * 0.36, 18.0, Color::new(ef.accent().r, ef.accent().g, ef.accent().b, 0.25));
                    draw_circle_lines(rect.x + rect.w * 0.5, rect.y + ch * 0.36, 18.0, 2.5, ef.accent());
                    draw_circle(rect.x + rect.w * 0.5, rect.y + ch * 0.36, 7.0, ef.accent());
                    draw_centered_wrapped_text(ef.title(), rect.x + rect.w * 0.5, rect.y + ch * 0.60, rect.w - 18.0, if narrow_tabs { 17.0 } else { 21.0 }, 22.0, Color::from_rgba(255, 244, 210, 255));
                    draw_centered_wrapped_text(ef.sfx_description(), rect.x + rect.w * 0.5, rect.y + ch * 0.78, rect.w - 20.0, if narrow_tabs { 12.0 } else { 14.0 }, 16.0, Color::from_rgba(196, 232, 224, 230));
                } else {
                    draw_centered_wrapped_text("???", rect.x + rect.w * 0.5, rect.y + ch * 0.44, rect.w - 18.0, 28.0, 30.0, Color::from_rgba(168, 152, 156, 235));
                    if let Some(cond) = ef.unlock_condition() {
                        draw_centered_wrapped_text(
                            cond.requirement_text(),
                            rect.x + rect.w * 0.5,
                            rect.y + ch * 0.68,
                            rect.w - 18.0,
                            if narrow_tabs { 12.0 } else { 15.0 },
                            17.0,
                            Color::from_rgba(236, 192, 134, 240),
                        );
                        draw_codex_progress_bar(
                            rect.x + 14.0,
                            rect.y + ch - 16.0,
                            rect.w - 28.0,
                            8.0,
                            cond.progress_ratio(meta),
                            ef.accent(),
                        );
                    }
                }
                if hov && is_mouse_button_pressed(MouseButton::Left) {
                    *selected_detail = Some(CollectionItem::Effect(ef));
                }
            }
        }
        CollectionTab::SpecialTiles => {
            let cols = if pw < 620.0 { 2usize } else { 3usize };
            let rows = SpecialTileCodex::all().len().div_ceil(cols);
            let gap = if narrow_tabs || compact_h { 6.0 } else { 10.0 };
            let cw = (inner_w - gap * (cols - 1) as f32) / cols as f32;
            let ch = ((content_h - 10.0 - gap * (rows - 1) as f32) / rows as f32).clamp(84.0, 152.0);
            for (i, &st) in SpecialTileCodex::all().iter().enumerate() {
                let r = i / cols;
                let c = i % cols;
                let rect = Rect::new(inner_x + c as f32 * (cw + gap), content_top + 6.0 + r as f32 * (ch + gap), cw, ch);
                let hov = !detail_open && rect.contains(Vec2::new(mx, my));
                draw_rectangle(rect.x, rect.y, rect.w, rect.h, Color::from_rgba(24, 44, 36, 246));
                draw_rectangle(rect.x, rect.y, rect.w, 6.0, st.accent());
                draw_rectangle_lines(rect.x, rect.y, rect.w, rect.h, if hov { 3.0 } else { 1.6 }, if hov { Color::from_rgba(255, 220, 96, 255) } else { st.rarity().color() });
                let rfs = if narrow_tabs || compact_h { 12.0 } else { 14.0 };
                draw_text(st.rarity().label(), rect.x + 8.0, rect.y + 21.0, rfs, st.rarity().color());
                let td = measure_text(st.short_tag(), None, rfs as u16, 1.0);
                draw_text(st.short_tag(), rect.x + rect.w - td.width - 8.0, rect.y + 21.0, rfs, st.accent());
                let th = (ch * 0.42).clamp(28.0, 48.0);
                let tw = th / 1.28;
                let tile_rect = Rect::new(rect.x + 10.0, rect.y + 30.0, tw, th);
                match st {
                    SpecialTileCodex::TuileOr => draw_mini_suit_tile(assets, Suit::Bamboo, TileMaterial::Gold, tile_rect),
                    SpecialTileCodex::TuileJade => draw_mini_suit_tile(assets, Suit::Bamboo, TileMaterial::Jade, tile_rect),
                    SpecialTileCodex::TuileVerre => draw_mini_suit_tile(assets, Suit::Circle, TileMaterial::Glass, tile_rect),
                    SpecialTileCodex::TuileBombe => draw_mini_suit_tile(assets, Suit::Character, TileMaterial::Bomb, tile_rect),
                    SpecialTileCodex::TuilePrisme => draw_mini_suit_tile(assets, Suit::Bamboo, TileMaterial::Prism, tile_rect),
                    SpecialTileCodex::BlocBeton => draw_mini_suit_tile(assets, Suit::Wind, TileMaterial::Stone, tile_rect),
                    SpecialTileCodex::JokerUniversel | SpecialTileCodex::JokerOr | SpecialTileCodex::JokerJade => {
                        draw_texture_ex(
                            &assets.icon_joker,
                            tile_rect.x,
                            tile_rect.y,
                            if st == SpecialTileCodex::JokerOr { Color::from_rgba(255, 226, 128, 255) } else { WHITE },
                            DrawTextureParams {
                                dest_size: Some(vec2(tw, tw)),
                                ..Default::default()
                            },
                        );
                    }
                }
                let text_x = tile_rect.x + tw + 10.0;
                let text_w = (rect.x + rect.w - text_x - 8.0).max(50.0);
                draw_text(
                    st.title(),
                    text_x,
                    rect.y + 42.0,
                    if narrow_tabs || compact_h { 15.0 } else { 18.0 },
                    Color::from_rgba(255, 238, 192, 255),
                );
                draw_wrapped_text(
                    st.description(),
                    text_x,
                    rect.y + 62.0,
                    text_w,
                    if narrow_tabs || compact_h { 12.0 } else { 14.0 },
                    if narrow_tabs || compact_h { 15.0 } else { 17.0 },
                    Color::from_rgba(214, 232, 220, 238),
                );
                if hov && is_mouse_button_pressed(MouseButton::Left) {
                    *selected_detail = Some(CollectionItem::SpecialTile(st));
                }
            }
        }
        CollectionTab::Bosses => {
            let cols = if pw < 620.0 { 2usize } else { 3usize };
            let rows = bosses.len().div_ceil(cols);
            let gap = if narrow_tabs || compact_h { 8.0 } else { 14.0 };
            let cw = (inner_w - gap * (cols - 1) as f32) / cols as f32;
            let ch = ((content_h - 12.0 - gap * (rows - 1) as f32) / rows as f32).clamp(86.0, 210.0);
            for (i, &(id, name, role, desc)) in bosses.iter().enumerate() {
                let r = i / cols;
                let c = i % cols;
                let rect = Rect::new(inner_x + c as f32 * (cw + gap), content_top + 8.0 + r as f32 * (ch + gap), cw, ch);
                let seen = meta.has_boss(id);
                let defeats = meta.boss_defeats(id);
                let best = meta.boss_best_score(id);
                let compact_card = cw < 240.0 || ch < 135.0;
                let hov = !detail_open && rect.contains(Vec2::new(mx, my));
                draw_rectangle(
                    rect.x,
                    rect.y,
                    rect.w,
                    rect.h,
                    if seen { Color::from_rgba(48, 24, 24, 248) } else { Color::from_rgba(24, 28, 26, 230) },
                );
                draw_rectangle(
                    rect.x,
                    rect.y,
                    rect.w,
                    8.0,
                    if defeats > 0 {
                        Color::from_rgba(232, 184, 52, 255)
                    } else if seen {
                        Color::from_rgba(208, 62, 52, 255)
                    } else {
                        Color::from_rgba(76, 80, 78, 255)
                    },
                );
                draw_rectangle_lines(
                    rect.x,
                    rect.y,
                    rect.w,
                    rect.h,
                    if hov { 3.0 } else if defeats > 0 { 2.2 } else { 1.6 },
                    if hov {
                        Color::from_rgba(255, 218, 92, 255)
                    } else if defeats > 0 {
                        Color::from_rgba(244, 206, 86, 235)
                    } else {
                        Color::from_rgba(164, 118, 108, 190)
                    },
                );
                if seen {
                    let em_sz = if compact_card { 44.0 } else { 64.0 };
                    assets.draw_boss_emblem(id, Rect::new(rect.x + 12.0, rect.y + 16.0, em_sz, em_sz), WHITE);
                    let tx = rect.x + 12.0 + em_sz + 10.0;
                    let max_tw = (rect.w - (tx - rect.x) - if defeats > 0 { 30.0 } else { 10.0 }).max(40.0);
                    let mut nfs = if compact_card { 15.0f32 } else { 20.0f32 };
                    while nfs > 11.0 && measure_text(name, None, nfs as u16, 1.0).width > max_tw {
                        nfs -= 1.0;
                    }
                    draw_text(name, tx, rect.y + if compact_card { 32.0 } else { 40.0 }, nfs, Color::from_rgba(255, 232, 186, 255));
                    let mut rfs = if compact_card { 13.0f32 } else { 16.0f32 };
                    while rfs > 10.0 && measure_text(role, None, rfs as u16, 1.0).width > max_tw {
                        rfs -= 1.0;
                    }
                    draw_text(role, tx, rect.y + if compact_card { 52.0 } else { 64.0 }, rfs, Color::from_rgba(232, 168, 152, 238));
                    if defeats > 0 {
                        draw_star_5(
                            rect.x + rect.w - 18.0,
                            rect.y + 24.0,
                            if compact_card { 8.5 } else { 10.5 },
                            if compact_card { 3.8 } else { 4.8 },
                            Color::from_rgba(255, 218, 68, 255),
                        );
                    }
                    if ch >= 132.0 {
                        draw_wrapped_text(
                            desc,
                            rect.x + 12.0,
                            rect.y + 18.0 + em_sz + 16.0,
                            rect.w - 24.0,
                            if compact_card { 13.0 } else { 16.0 },
                            if compact_card { 16.0 } else { 20.0 },
                            Color::from_rgba(236, 224, 220, 238),
                        );
                    }
                    let pill_h = if compact_card { 22.0 } else { 28.0 };
                    let pill_y = rect.y + rect.h - pill_h - 6.0;
                    draw_rectangle(
                        rect.x + 8.0,
                        pill_y,
                        rect.w - 16.0,
                        pill_h,
                        if defeats > 0 { Color::from_rgba(38, 30, 14, 236) } else { Color::from_rgba(28, 18, 18, 210) },
                    );
                    let stat_txt = if defeats > 0 {
                        if compact_card {
                            format!("x{defeats} | Rec: {}", format_compact_score(best))
                        } else {
                            format!("Vaincu x{defeats} | Record: {best} pts")
                        }
                    } else if compact_card {
                        "Pas encore vaincu".to_string()
                    } else {
                        "Rencontre - Pas encore vaincu".to_string()
                    };
                    let mut sfs = if compact_card { 12.0f32 } else { 15.0f32 };
                    while sfs > 10.0 && measure_text(&stat_txt, None, sfs as u16, 1.0).width > rect.w - 24.0 {
                        sfs -= 1.0;
                    }
                    let sd = measure_text(&stat_txt, None, sfs as u16, 1.0);
                    draw_text(
                        &stat_txt,
                        rect.x + (rect.w - sd.width) * 0.5,
                        pill_y + pill_h * 0.72,
                        sfs,
                        if defeats > 0 { Color::from_rgba(255, 226, 118, 255) } else { Color::from_rgba(196, 178, 172, 220) },
                    );
                } else {
                    draw_centered_wrapped_text("???", rect.x + rect.w * 0.5, rect.y + ch * 0.44, rect.w - 24.0, 30.0, 32.0, GRAY);
                    draw_centered_wrapped_text("Manche 3 d'un Acte en Ascension", rect.x + rect.w * 0.5, rect.y + ch * 0.66, rect.w - 24.0, if compact_card { 14.0 } else { 17.0 }, 21.0, Color::from_rgba(168, 176, 172, 220));
                }
                if hov && is_mouse_button_pressed(MouseButton::Left) {
                    *selected_detail = Some(CollectionItem::Boss(id));
                }
            }
        }
        CollectionTab::Unlocks => {
            let all_u = UnlockCondition::all();
            let cols = if pw < 680.0 { 1usize } else { 2usize };
            let rows = if content_h < 290.0 { 3usize } else { 4usize };
            let per_page = cols * rows;
            let total_pages = all_u.len().div_ceil(per_page).max(1);
            if *page >= total_pages {
                *page = 0;
            }
            if total_pages > 1 {
                show_pager = Some(total_pages);
            }
            let start = *page * per_page;
            let end = (start + per_page).min(all_u.len());

            let gap = if narrow_tabs || compact_h { 7.0 } else { 12.0 };
            let cw = (inner_w - gap * (cols - 1) as f32) / cols as f32;
            let ch = ((content_h - 10.0 - gap * (rows - 1) as f32) / rows as f32).clamp(62.0, 108.0);
            for (i, &cond) in all_u[start..end].iter().enumerate() {
                let r = i / cols;
                let c = i % cols;
                let rect = Rect::new(inner_x + c as f32 * (cw + gap), content_top + 6.0 + r as f32 * (ch + gap), cw, ch);
                let done = cond.is_unlocked(meta);
                draw_rectangle(
                    rect.x,
                    rect.y,
                    rect.w,
                    rect.h,
                    if done { Color::from_rgba(26, 62, 42, 245) } else { Color::from_rgba(28, 34, 34, 236) },
                );
                draw_rectangle(
                    rect.x,
                    rect.y,
                    8.0,
                    rect.h,
                    if done { Color::from_rgba(88, 228, 138, 255) } else { Color::from_rgba(218, 142, 72, 255) },
                );
                draw_rectangle_lines(
                    rect.x,
                    rect.y,
                    rect.w,
                    rect.h,
                    1.5,
                    if done { Color::from_rgba(116, 232, 152, 220) } else { Color::from_rgba(136, 138, 128, 180) },
                );
                draw_text(cond.title(), rect.x + 18.0, rect.y + 26.0, if narrow_tabs { 17.0 } else { 21.0 }, if done { Color::from_rgba(182, 255, 202, 255) } else { Color::from_rgba(255, 226, 142, 255) });
                let p_txt = cond.progress_text(meta);
                let pd = measure_text(&p_txt, None, 17, 1.0);
                draw_text(&p_txt, rect.x + rect.w - pd.width - 14.0, rect.y + 26.0, 17.0, if done { Color::from_rgba(118, 248, 158, 255) } else { Color::from_rgba(248, 194, 118, 255) });
                draw_text(cond.requirement_text(), rect.x + 18.0, rect.y + 49.0, if narrow_tabs { 14.0 } else { 17.0 }, Color::from_rgba(218, 230, 222, 235));
                let reward_line = if done {
                    format!("Unlock : {}", cond.reward_text())
                } else {
                    "Recompense : ??? (Secret)".to_string()
                };
                draw_text(&reward_line, rect.x + 18.0, rect.y + 70.0, if narrow_tabs { 13.0 } else { 16.0 }, if done { Color::from_rgba(176, 228, 252, 240) } else { Color::from_rgba(168, 158, 156, 210) });
                if !done && ch >= 80.0 {
                    draw_codex_progress_bar(
                        rect.x + 18.0,
                        rect.y + ch - 13.0,
                        rect.w - 36.0,
                        7.0,
                        cond.progress_ratio(meta),
                        Color::from_rgba(232, 152, 72, 255),
                    );
                }
            }
        }
    }

    // Bottom navigation: optional pagination buttons flanking Close
    let bot_bh = if compact_h { 38.0 } else { 44.0 };
    let bot_y = py + ph - bot_bh - 10.0;
    if let Some(total_pages) = show_pager {
        let p_bw = if narrow_tabs { 86.0 } else { 150.0 };
        let mut prev_btn = Button::new(
            Rect::new(px + pad_side, bot_y, p_bw, bot_bh),
            if narrow_tabs { "<" } else { "< Precedent" },
            Color::from_rgba(44, 78, 92, 255),
        );
        prev_btn.enabled = !detail_open && *page > 0;
        if prev_btn.draw_and_check() {
            *page = page.saturating_sub(1);
        }
        if !narrow_tabs {
            let page_lbl = format!("Page {} / {total_pages}", *page + 1);
            draw_text(
                &page_lbl,
                px + pad_side + p_bw + 16.0,
                bot_y + bot_bh * 0.65,
                20.0,
                Color::from_rgba(248, 228, 146, 250),
            );
        }
        let mut next_btn = Button::new(
            Rect::new(px + pw - pad_side - p_bw, bot_y, p_bw, bot_bh),
            if narrow_tabs { ">" } else { "Suivant >" },
            Color::from_rgba(44, 78, 92, 255),
        );
        next_btn.enabled = !detail_open && *page + 1 < total_pages;
        if next_btn.draw_and_check() {
            *page += 1;
        }
    }

    let close_w = if narrow_tabs { 130.0 } else { 220.0 };
    let close_btn = Button::new(
        Rect::new(px + (pw - close_w) * 0.5, bot_y, close_w, bot_bh),
        if narrow_tabs && show_pager.is_some() { "Fermer" } else { "Fermer" },
        Color::from_rgba(124, 58, 48, 255),
    );
    let mut should_close = !detail_open && (close_btn.draw_and_check() || is_key_pressed(KeyCode::Escape));
    if detail_open {
        let _ = close_btn.draw_and_check();
    }

    // Centered detail pop-up when an item is clicked
    if let Some(item) = *selected_detail {
        draw_rectangle(0.0, 0.0, sw, sh, Color::from_rgba(2, 6, 4, 178));
        let dw = (sw - 24.0).min(700.0);
        let dh = (sh - 28.0).min(385.0);
        let dx = (sw - dw) * 0.5;
        let dy = (sh - dh) * 0.5;

        let (title, subtitle, body, extra_line, tip, accent) = match item {
            CollectionItem::Talisman(t) => {
                let sub = format!("{}  |  Talisman (Niv. 1 a 3)", t.rarity().label());
                if !t.is_unlocked(meta) {
                    let req = t.unlock_condition().map_or("", |c| c.requirement_text());
                    let prog = t.unlock_condition().map_or_else(String::new, |c| c.progress_text(meta));
                    (
                        "??? (Element Secret)".to_string(),
                        format!("Verrouille  |  {}", t.rarity().label()),
                        format!("Condition de deblocage : {req}"),
                        format!("Progression actuelle : {prog}"),
                        "Accomplissez ce defi pour reveler cet element et l'ajouter a vos parties.".to_string(),
                        Color::from_rgba(182, 86, 72, 255),
                    )
                } else if meta.seen_talismans.contains(&t) {
                    (
                        t.title().to_string(),
                        format!("{} - {}  |  Talisman (Niv. 1 a 3)", t.rarity().label(), t.category().label()),
                        t.description().to_string(),
                        t.scaling_summary().to_string(),
                        t.detailed_tip().to_string(),
                        t.rarity().color(),
                    )
                } else {
                    (
                        "???".to_string(),
                        format!("{sub}  (Debloque !)"),
                        "Apparait maintenant dans la Boutique du Mode Ascension.".to_string(),
                        "Jouez en Ascension pour le decouvrir et reveler son pouvoir.".to_string(),
                        "".to_string(),
                        t.rarity().color(),
                    )
                }
            }
            CollectionItem::Seal(s) => {
                let sub = format!("Sceau de Regle - {}", s.rarity().label());
                if !s.is_unlocked(meta) {
                    let req = s.unlock_condition().map_or("", |c| c.requirement_text());
                    let prog = s.unlock_condition().map_or_else(String::new, |c| c.progress_text(meta));
                    (
                        "??? (Sceau Secret)".to_string(),
                        format!("Verrouille  |  {}", s.rarity().label()),
                        format!("Condition de deblocage : {req}"),
                        format!("Progression actuelle : {prog}"),
                        "Accomplissez ce defi pour reveler ce Sceau de Regle !".to_string(),
                        Color::from_rgba(182, 86, 72, 255),
                    )
                } else if meta.seen_seals.contains(&s) {
                    (
                        s.title().to_string(),
                        sub,
                        s.description().to_string(),
                        "Max 2 Sceaux actifs simultanement en Ascension.".to_string(),
                        s.detailed_tip().to_string(),
                        s.accent(),
                    )
                } else {
                    (
                        "???".to_string(),
                        format!("{sub}  (Debloque !)"),
                        "Disponible a la Boutique du Mode Ascension (rare).".to_string(),
                        "Modifie profondement les regles du plateau !".to_string(),
                        "".to_string(),
                        s.accent(),
                    )
                }
            }
            CollectionItem::Spell(sp) => {
                let sub = format!("Sort {} - Consommable ({} P)", sp.rarity().label(), sp.price());
                if !sp.is_unlocked(meta) {
                    let req = sp.unlock_condition().map_or("", |c| c.requirement_text());
                    let prog = sp.unlock_condition().map_or_else(String::new, |c| c.progress_text(meta));
                    (
                        "??? (Sort Secret)".to_string(),
                        format!("Verrouille  |  {}", sp.rarity().label()),
                        format!("Condition de deblocage : {req}"),
                        format!("Progression actuelle : {prog}"),
                        "Accomplissez ce defi pour ajouter ce Sort a la Boutique !".to_string(),
                        Color::from_rgba(182, 86, 72, 255),
                    )
                } else if meta.seen_spells.contains(&sp) {
                    (
                        sp.title().to_string(),
                        sub,
                        sp.description().to_string(),
                        format!("Revente Boutique : {} P  |  Badge : {}", sp.sell_value(), sp.effect_badge()),
                        sp.detailed_tip().to_string(),
                        sp.accent(),
                    )
                } else {
                    (
                        "???".to_string(),
                        sub,
                        "Apparait dans la Boutique du Mode Ascension.".to_string(),
                        "S'active en 1 clic pendant la manche.".to_string(),
                        "".to_string(),
                        sp.accent(),
                    )
                }
            }
            CollectionItem::Effect(ef) => {
                if !ef.is_unlocked(meta) {
                    let req = ef.unlock_condition().map_or("", |c| c.requirement_text());
                    let prog = ef.unlock_condition().map_or_else(String::new, |c| c.progress_text(meta));
                    (
                        "??? (Effet Secret)".to_string(),
                        format!("Verrouille  |  Palier >= {} pts", ef.threshold()),
                        format!("Condition de deblocage : {req}"),
                        format!("Progression actuelle : {prog}"),
                        "Atteignez ce palier de score pour debloquer cet effet visuel & sonore !".to_string(),
                        Color::from_rgba(182, 86, 72, 255),
                    )
                } else {
                    (
                        ef.title().to_string(),
                        format!("Effet Visuel & Sonore  |  Palier >= {} pts", ef.threshold()),
                        ef.description().to_string(),
                        ef.sfx_description().to_string(),
                        "Se declenche automatiquement lors de vos gros coups en Ascension !".to_string(),
                        ef.accent(),
                    )
                }
            }
            CollectionItem::SpecialTile(st) => (
                st.title().to_string(),
                format!("Tuile Speciale - {}", st.rarity().label()),
                st.description().to_string(),
                format!("Badge Codex : {}", st.short_tag()),
                st.detailed_tip().to_string(),
                st.accent(),
            ),
            CollectionItem::Boss(id) => {
                let b = bosses.iter().find(|x| x.0 == id).copied().unwrap_or(bosses[0]);
                if meta.has_boss(id) {
                    let defeats = meta.boss_defeats(id);
                    let best = meta.boss_best_score(id);
                    let stat_line = if defeats > 0 {
                        format!("Vaincu {defeats} fois  |  High Score : {best} pts")
                    } else {
                        "Boss rencontre, pas encore vaincu.".to_string()
                    };
                    (
                        b.1.to_string(),
                        format!("{}  |  Boss d'Acte (Manche 3/3)", b.2),
                        b.3.to_string(),
                        stat_line,
                        "Preparez votre Sac et vos Talismans en Boutique avant de l'affronter !".to_string(),
                        if defeats > 0 {
                            Color::from_rgba(232, 184, 52, 255)
                        } else {
                            Color::from_rgba(208, 62, 52, 255)
                        },
                    )
                } else {
                    (
                        "???".to_string(),
                        "Boss non rencontre".to_string(),
                        "Atteignez la Manche 3 d'un Acte en Mode Ascension pour le decouvrir.".to_string(),
                        "Son nom est annonce des la Boutique precedente.".to_string(),
                        "".to_string(),
                        Color::from_rgba(92, 98, 94, 255),
                    )
                }
            }
        };

        draw_rectangle(dx, dy, dw, dh, Color::from_rgba(16, 34, 26, 255));
        draw_rectangle(dx, dy, dw, 10.0, accent);
        draw_rectangle_lines(dx, dy, dw, dh, 3.0, Color::from_rgba(244, 208, 96, 255));

        draw_centered_wrapped_text(&title, dx + dw * 0.5, dy + 48.0, dw - 140.0, 30.0, 34.0, Color::from_rgba(255, 228, 122, 255));
        draw_centered_wrapped_text(&subtitle, dx + dw * 0.5, dy + 84.0, dw - 140.0, 20.0, 24.0, Color::from_rgba(194, 214, 202, 230));
        let y1 = draw_centered_wrapped_text(&body, dx + dw * 0.5, dy + 136.0, dw - 60.0, 22.0, 26.0, WHITE);
        let y2 = if !extra_line.is_empty() {
            draw_centered_wrapped_text(&extra_line, dx + dw * 0.5, y1 + 14.0, dw - 60.0, 19.0, 23.0, Color::from_rgba(255, 214, 106, 248))
        } else {
            y1
        };
        if !tip.is_empty() {
            draw_centered_wrapped_text(&tip, dx + dw * 0.5, y2 + 16.0, dw - 60.0, 19.0, 23.0, Color::from_rgba(168, 226, 198, 240));
        }

        match item {
            CollectionItem::Boss(id) if meta.has_boss(id) => {
                assets.draw_boss_emblem(id, Rect::new(dx + 20.0, dy + 22.0, 56.0, 56.0), WHITE);
                if meta.boss_defeats(id) > 0 {
                    draw_star_5(dx + 76.0, dy + 26.0, 11.0, 5.0, Color::from_rgba(255, 218, 68, 255));
                }
            }
            CollectionItem::Talisman(t) if meta.seen_talismans.contains(&t) && t.is_unlocked(meta) => {
                draw_power_tile_25d(
                    assets,
                    Rect::new(dx + 20.0, dy + 20.0, 62.0, 82.0),
                    t.rarity().color(),
                    false,
                    t.index(),
                    1,
                    &t.effect_badge(1),
                    0.0,
                    false,
                    false,
                );
            }
            CollectionItem::Seal(s) if meta.seen_seals.contains(&s) && s.is_unlocked(meta) => {
                draw_power_tile_25d(
                    assets,
                    Rect::new(dx + 20.0, dy + 20.0, 62.0, 82.0),
                    s.rarity().color(),
                    true,
                    s.index(),
                    1,
                    s.effect_badge(),
                    0.0,
                    false,
                    false,
                );
            }
            CollectionItem::Spell(sp) if meta.seen_spells.contains(&sp) && sp.is_unlocked(meta) => {
                draw_spell_tile_25d(
                    assets,
                    Rect::new(dx + 20.0, dy + 20.0, 62.0, 82.0),
                    sp.rarity().color(),
                    sp.index(),
                    sp.effect_badge(),
                    0.0,
                    false,
                    false,
                );
            }
            CollectionItem::Effect(ef) if ef.is_unlocked(meta) => {
                draw_circle(dx + 50.0, dy + 56.0, 26.0, Color::new(ef.accent().r, ef.accent().g, ef.accent().b, 0.25));
                draw_circle_lines(dx + 50.0, dy + 56.0, 26.0, 3.0, ef.accent());
                draw_circle(dx + 50.0, dy + 56.0, 10.0, ef.accent());
            }
            _ => {}
        }

        if let CollectionItem::Effect(ef) = item {
            if ef.is_unlocked(meta) {
                let test_btn = Button::new(
                    Rect::new(dx + dw * 0.5 - 190.0, dy + dh - 58.0, 178.0, 42.0),
                    "Tester l'effet",
                    Color::from_rgba(48, 92, 148, 255),
                );
                let ok_btn = Button::new(
                    Rect::new(dx + dw * 0.5 + 12.0, dy + dh - 58.0, 178.0, 42.0),
                    "OK",
                    Color::from_rgba(44, 108, 76, 255),
                );
                if test_btn.draw_and_check() {
                    preview_effect = Some(ef);
                }
                if ok_btn.draw_and_check() || is_key_pressed(KeyCode::Escape) {
                    *selected_detail = None;
                    should_close = false;
                }
            } else {
                let ok_btn = Button::new(
                    Rect::new(dx + (dw - 180.0) * 0.5, dy + dh - 58.0, 180.0, 42.0),
                    "OK",
                    Color::from_rgba(44, 108, 76, 255),
                );
                if ok_btn.draw_and_check() || is_key_pressed(KeyCode::Escape) {
                    *selected_detail = None;
                    should_close = false;
                }
            }
        } else {
            let ok_btn = Button::new(
                Rect::new(dx + (dw - 180.0) * 0.5, dy + dh - 58.0, 180.0, 42.0),
                "OK",
                Color::from_rgba(44, 108, 76, 255),
            );
            if ok_btn.draw_and_check() || is_key_pressed(KeyCode::Escape) {
                *selected_detail = None;
                should_close = false;
            }
        }
    }

    CollectionAction {
        close: should_close,
        preview_effect,
    }
}

/// Ceremonial 1-by-1 end-of-game Unlock Recap modal showing each unlocked reward with a dedicated Next button.
/// Returns `true` when the user advances (clicking the button or pressing Space/Enter).
pub fn draw_unlock_recap_modal(
    assets: &TileAssets,
    items: &[UnlockRecapItem],
    index: usize,
    anim_t: f32,
    can_advance: bool,
) -> bool {
    let Some(item) = items.get(index) else {
        return true;
    };
    let sw = screen_width();
    let sh = screen_height();

    draw_rectangle(0.0, 0.0, sw, sh, Color::from_rgba(4, 10, 8, 220));

    let ease = 1.0 - (1.0 - anim_t.clamp(0.0, 1.0)).powi(3);
    let pop_scale = 0.88 + 0.12 * ease;
    let base_w = (sw - 24.0).min(780.0);
    let base_h = (sh - 28.0).min(580.0);
    let compact_r = base_h < 420.0 || base_w < 460.0;
    let dw = base_w * pop_scale;
    let dh = base_h * pop_scale;
    let dx = (sw - dw) * 0.5;
    let dy = (sh - dh) * 0.5;

    // Golden aura halo behind card
    let pulse = ((get_time() * 3.5).sin() * 0.5 + 0.5) as f32;
    draw_rectangle(
        dx - 8.0,
        dy - 8.0,
        dw + 16.0,
        dh + 16.0,
        Color::new(item.accent.r, item.accent.g, item.accent.b, 0.16 + pulse * 0.10),
    );
    draw_rectangle(dx, dy, dw, dh, Color::from_rgba(16, 34, 28, 253));
    draw_rectangle(dx, dy, dw, 12.0, item.accent);
    draw_rectangle_lines(dx, dy, dw, dh, 3.5, Color::from_rgba(255, 222, 102, 255));

    // Top counter pill
    let counter_txt = format!("DEBLOCAGE  {} / {}", index + 1, items.len());
    let cd = measure_text(&counter_txt, None, 20, 1.0);
    let pill_w = cd.width + 30.0;
    let pill_x = dx + (dw - pill_w) * 0.5;
    draw_rectangle(pill_x, dy + 22.0, pill_w, 32.0, Color::from_rgba(32, 54, 44, 248));
    draw_rectangle_lines(pill_x, dy + 22.0, pill_w, 32.0, 2.0, item.accent);
    draw_text(
        &counter_txt,
        pill_x + 15.0,
        dy + 45.0,
        20.0,
        Color::from_rgba(255, 232, 128, 255),
    );

    // Category + completed challenge title
    draw_centered_wrapped_text(
        &format!("{}  -  {}", item.category_label, item.challenge_title),
        dx + dw * 0.5,
        dy + 84.0,
        dw - 60.0,
        20.0,
        24.0,
        Color::from_rgba(182, 244, 198, 245),
    );

    // Large centered illustrated preview
    let tile_w = (if compact_r { 58.0 } else { 88.0 }) * pop_scale;
    let tile_h = (if compact_r { 76.0 } else { 116.0 }) * pop_scale;
    let tx = dx + (dw - tile_w) * 0.5;
    let ty = dy + if compact_r { 92.0 } else { 104.0 };
    draw_circle(
        dx + dw * 0.5,
        ty + tile_h * 0.5,
        74.0 * pop_scale,
        Color::new(item.accent.r, item.accent.g, item.accent.b, 0.14 + pulse * 0.08),
    );
    match item.visual {
        UnlockVisual::Talisman(t) => {
            draw_power_tile_25d(
                assets,
                Rect::new(tx, ty, tile_w, tile_h),
                t.rarity().color(),
                false,
                t.index(),
                1,
                &t.effect_badge(1),
                0.08 * pulse,
                false,
                false,
            );
        }
        UnlockVisual::Seal(s) => {
            draw_power_tile_25d(
                assets,
                Rect::new(tx, ty, tile_w, tile_h),
                s.rarity().color(),
                true,
                s.index(),
                1,
                s.effect_badge(),
                0.08 * pulse,
                false,
                false,
            );
        }
        UnlockVisual::Spell(sp) => {
            draw_spell_tile_25d(
                assets,
                Rect::new(tx, ty, tile_w, tile_h),
                sp.rarity().color(),
                sp.index(),
                sp.effect_badge(),
                0.08 * pulse,
                false,
                false,
            );
        }
        UnlockVisual::Effect(ef) => {
            let cx = dx + dw * 0.5;
            let cy = ty + tile_h * 0.5;
            let r = (46.0 + 10.0 * pulse) * pop_scale;
            draw_circle(cx, cy, r * 1.25, Color::new(ef.accent().r, ef.accent().g, ef.accent().b, 0.22));
            draw_circle_lines(cx, cy, r, 4.0, ef.accent());
            draw_circle_lines(cx, cy, r * 0.68, 2.5, Color::from_rgba(255, 244, 198, 240));
            draw_circle(cx, cy, r * 0.28, ef.accent());
            draw_text(
                &format!(">={}", ef.threshold()),
                cx - 26.0,
                cy + 6.0,
                16.0,
                Color::from_rgba(255, 252, 232, 255),
            );
        }
        UnlockVisual::Crest => {
            assets.draw_crest_emblem(
                Rect::new(dx + dw * 0.5 - 56.0 * pop_scale, ty + 2.0, 112.0 * pop_scale, 112.0 * pop_scale),
                WHITE,
            );
        }
    }

    // Reward Title & Subtitle
    let mut y = draw_centered_wrapped_text(
        &item.reward_title,
        dx + dw * 0.5,
        ty + tile_h + if compact_r { 24.0 } else { 36.0 },
        dw - 40.0,
        if compact_r { 24.0 } else { 34.0 },
        if compact_r { 28.0 } else { 38.0 },
        Color::from_rgba(255, 228, 112, 255),
    );
    y = draw_centered_wrapped_text(
        &item.reward_subtitle,
        dx + dw * 0.5,
        y + 4.0,
        dw - 40.0,
        if compact_r { 17.0 } else { 21.0 },
        if compact_r { 21.0 } else { 25.0 },
        item.accent,
    );
    y = draw_centered_wrapped_text(
        &item.body,
        dx + dw * 0.5,
        y + 8.0,
        dw - 44.0,
        if compact_r { 17.0 } else { 22.0 },
        if compact_r { 21.0 } else { 26.0 },
        WHITE,
    );
    if !item.tip.is_empty() && !compact_r {
        draw_centered_wrapped_text(
            &item.tip,
            dx + dw * 0.5,
            y + 10.0,
            dw - 56.0,
            19.0,
            23.0,
            Color::from_rgba(176, 232, 204, 240),
        );
    }

    // Progress dots (capped nicely if many)
    let dot_count = items.len().min(12);
    let dot_gap = 16.0;
    let dots_x0 = dx + dw * 0.5 - (dot_count.saturating_sub(1) as f32 * dot_gap) * 0.5;
    let dots_y = dy + dh - 94.0;
    for i in 0..dot_count {
        let filled = i <= index.min(dot_count.saturating_sub(1));
        draw_circle(
            dots_x0 + i as f32 * dot_gap,
            dots_y,
            if i == index { 6.5 } else { 4.5 },
            if i == index {
                Color::from_rgba(255, 224, 96, 255)
            } else if filled {
                Color::from_rgba(92, 214, 146, 240)
            } else {
                Color::from_rgba(84, 104, 94, 190)
            },
        );
    }

    let btn_lbl = if index + 1 < items.len() {
        "Suivant  ->"
    } else {
        "Terminer"
    };
    let mut adv_btn = Button::new(
        Rect::new(dx + (dw - 260.0) * 0.5, dy + dh - 68.0, 260.0, 52.0),
        btn_lbl,
        if index + 1 < items.len() {
            Color::from_rgba(38, 126, 82, 255)
        } else {
            Color::from_rgba(162, 114, 34, 255)
        },
    );
    adv_btn.enabled = can_advance;
    let key_advance = can_advance
        && (is_key_pressed(KeyCode::Space) || is_key_pressed(KeyCode::Enter));
    adv_btn.draw_and_check() || key_advance
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TutorialModalAction {
    None,
    Prev,
    Next,
    Close,
}

/// Interactive 6-step visual guide explaining Ascension (Base x Mult, Talismans G->D,
/// Rule Seals, Bag Purging / "saignees", Special Tiles, and Vouchers) for newcomers.
pub fn draw_ascension_tutorial_modal(step: usize) -> TutorialModalAction {
    let sw = screen_width();
    let sh = screen_height();
    draw_rectangle(0.0, 0.0, sw, sh, Color::from_rgba(5, 14, 10, 198));

    let dw = (sw - 32.0).clamp(320.0, 740.0);
    let dh = (sh - 40.0).clamp(320.0, 480.0);
    let dx = (sw - dw) * 0.5;
    let dy = (sh - dh) * 0.5;
    let compact = dw < 500.0 || dh < 380.0;

    let pages: [(&str, &str, &str, Color); 6] = [
        (
            "1/6  -  Score = Base x Mult",
            "COMPRENDRE LA FORMULE",
            "Chaque paire retiree calcule : BASE x MULT.\n\n- La BASE vient de la valeur des tuiles + vos bonus de Famille/Chiffre.\n- Le MULT grimpe en enchainant la MEME famille (Combo x1 -> x2 -> x3...).\n- Atteignez la cible avant la fin du plateau : plus il reste de tuiles, plus vous gagnez de Pieces !",
            Color::from_rgba(92, 224, 152, 255),
        ),
        (
            "2/6  -  Talismans : Ordre Gauche -> Droite",
            "LE SECRET DES GROS SCORES",
            "Vos Talismans s'activent UN PAR UN de GAUCHE a DROITE a chaque coup !\n\n- Placez vos +Base et +Mult a GAUCHE.\n- Placez vos xMult (multiplicateurs) a DROITE pour multiplier TOUT ce qui precede !\n- Glissez-deposez vos Talismans dans la barre du haut pour optimiser l'ordre.",
            Color::from_rgba(255, 206, 72, 255),
        ),
        (
            "3/6  -  Sceaux de Regle vs Sorts",
            "TRANSFORMER LE PLATEAU",
            "- SCEAUX (permanents, violet) : changent les regles du jeu (ex. Miroir associe deux memes chiffres meme de familles differentes, Trio retire 3 tuiles d'un coup).\n- SORTS (consommables, orange) : pouvoirs actifs a declencher au bon moment (transformer en Or/Joker, neutraliser un Boss, x3 sur le prochain coup).",
            Color::from_rgba(196, 118, 252, 255),
        ),
        (
            "4/6  -  Purger le Sac (\"Saignees\")",
            "TOUJOURS 52 TUILES !",
            "En Boutique ou dans l'Atelier du Sac, retirer une famille ou un chiffre NE REDUIT PAS le nombre de tuiles du plateau (toujours 52 tuiles / 26 paires).\n\nLes tuiles retirees sont REMPLACEES par vos familles/chiffres restants !\nResultat : moins de familles differentes = combos beaucoup plus longs et chiffres boostes tires plus souvent.",
            Color::from_rgba(88, 214, 232, 255),
        ),
        (
            "5/6  -  Tuiles Speciales & Sequences",
            "VERRE, BOMBE, PRISME & QUETES",
            "- VERRE : x2 Mult, mais 25% de chance de se briser apres le coup.\n- BOMBE / PRISME : survolez-les pour voir leur zone d'effet ! La Bombe donne +25 Base/voisin et dore 2 voisins ; le Prisme ajoute +Mult par voisin.\n- SEQUENCE IMPERIALE : suivez les 3 icones en haut dans l'ordre pour un gros xMult + Pieces !",
            Color::from_rgba(255, 134, 68, 255),
        ),
        (
            "6/6  -  Bons Imperiaux, Skip & Rollback",
            "PILOTER VOTRE RUN EN BOUTIQUE",
            "- BONS IMPERIAUX (dore) : 1 amelioration permanente par Acte (+1 carte Boutique, +1 slot Talisman ou Sceau, relances moins cheres).\n- REMPLACEMENT : barre pleine ? Cliquez un nouveau Talisman/Sceau puis un ancien pour echanger avec reprise !\n- FEUILLE DE ROUTE : sautez une vague normale (Skip -> recompense, 0 Shop) ou rejouez-la 1x/Acte (Rollback) pour farmer avant le Boss.",
            Color::from_rgba(255, 218, 86, 255),
        ),
    ];

    let idx = step.min(pages.len() - 1);
    let (title, sub, body, accent) = pages[idx];

    draw_rectangle(dx + 6.0, dy + 8.0, dw, dh, Color::from_rgba(2, 8, 6, 175));
    draw_rectangle(dx, dy, dw, dh, Color::from_rgba(16, 40, 30, 252));
    draw_rectangle(dx, dy, dw, 10.0, accent);
    draw_rectangle_lines(dx, dy, dw, dh, 2.5, accent);

    draw_centered_wrapped_text(
        sub,
        dx + dw * 0.5,
        dy + if compact { 32.0 } else { 40.0 },
        dw - 36.0,
        if compact { 14.0 } else { 17.0 },
        18.0,
        accent,
    );
    draw_centered_wrapped_text(
        title,
        dx + dw * 0.5,
        dy + if compact { 58.0 } else { 72.0 },
        dw - 36.0,
        if compact { 22.0 } else { 28.0 },
        30.0,
        Color::from_rgba(255, 246, 216, 255),
    );

    draw_wrapped_text(
        body,
        dx + if compact { 18.0 } else { 30.0 },
        dy + if compact { 96.0 } else { 118.0 },
        dw - if compact { 36.0 } else { 60.0 },
        if compact { 16.0 } else { 20.0 },
        if compact { 21.0 } else { 26.0 },
        Color::from_rgba(226, 240, 232, 248),
    );

    // Step indicator dots
    let dots_y = dy + dh - 78.0;
    let dot_sp = 20.0;
    let dots_x0 = dx + dw * 0.5 - (pages.len() as f32 - 1.0) * dot_sp * 0.5;
    for i in 0..pages.len() {
        draw_circle(
            dots_x0 + i as f32 * dot_sp,
            dots_y,
            if i == idx { 6.5 } else { 4.2 },
            if i == idx {
                accent
            } else {
                Color::from_rgba(92, 118, 104, 190)
            },
        );
    }

    let bh = 44.0;
    let by = dy + dh - bh - 16.0;
    let gap = 10.0;
    let bw = ((dw - 36.0 - gap * 2.0) / 3.0).clamp(90.0, 200.0);
    let bx0 = dx + (dw - (bw * 3.0 + gap * 2.0)) * 0.5;

    let mut prev_btn = Button::new(
        Rect::new(bx0, by, bw, bh),
        "<- Precedent",
        Color::from_rgba(52, 74, 66, 255),
    );
    prev_btn.enabled = idx > 0;
    if prev_btn.draw_and_check() {
        return TutorialModalAction::Prev;
    }

    let close_btn = Button::new(
        Rect::new(bx0 + bw + gap, by, bw, bh),
        "Passer / Fermer",
        Color::from_rgba(128, 56, 52, 255),
    );
    if close_btn.draw_and_check() || is_key_pressed(KeyCode::Escape) {
        return TutorialModalAction::Close;
    }

    let next_lbl = if idx + 1 < pages.len() {
        "Suivant ->"
    } else {
        "Compris !"
    };
    let next_btn = Button::new(
        Rect::new(bx0 + (bw + gap) * 2.0, by, bw, bh),
        next_lbl,
        Color::from_rgba(38, 128, 82, 255),
    );
    if next_btn.draw_and_check() || is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) {
        if idx + 1 < pages.len() {
            return TutorialModalAction::Next;
        }
        return TutorialModalAction::Close;
    }

    TutorialModalAction::None
}
