//! The animated start-up splash every AntonSuite app shows.
//!
//! The card's picture is made by `tools/splash/make_splashes.py`, one per app
//! in the same style. Everything that moves or changes is drawn here, live:
//! the card rising in, the symbol popping in and breathing, rings spreading
//! from it, a sweep of light, drifting specks, the name sliding in, and the
//! loading line, which flicks through the names of what the app really
//! loaded, the way Adobe's splash does.
//!
//! ```ignore
//! // once, when the app starts:
//! let mut splash = SplashState::start();
//! // every frame:
//! splash.show(ctx, &Splash { app: "Cut", tagline: "Video editor", .. });
//! ```

use crate::theme;
use eframe::egui::{self, Align2, Color32, FontFamily, FontId, Pos2, Rect, Stroke, StrokeKind, Vec2};
use std::time::Instant;

/// Size in pixels of the card picture the generator writes (`<app>.rgba`).
pub const CARD_PX: [usize; 2] = [960, 640];
/// Side in pixels of the symbol picture (`<app>-symbol.rgba`).
pub const SYMBOL_PX: usize = 384;
/// How long the splash stays up unless it is clicked away, in seconds.
pub const SECONDS: f32 = 2.8;

/// Share of the card's width taken by the dark panel on the left.
const PANEL: f32 = 0.4;
/// Where the symbol floats on the card, as a share of its width and height.
const FOCAL: Vec2 = Vec2::new(0.736, 0.44);

/// What one app puts on its splash.
pub struct Splash<'a> {
    /// The app's own half of the name, e.g. "Cut". Drawn in the accent colour
    /// after "Anton".
    pub app: &'a str,
    /// A plain few words saying what the app is, e.g. "Video editor".
    pub tagline: &'a str,
    /// The version number alone, e.g. "0.3.0".
    pub version: &'a str,
    pub accent: Color32,
    /// The generator's `<app>.rgba`.
    pub card_rgba: &'static [u8],
    /// The generator's `<app>-symbol.rgba`.
    pub symbol_rgba: &'static [u8],
    /// Names of the things the app loaded at start-up, in order. The loading
    /// line flicks through them. Use real names: "Reading preferences",
    /// "Loading effect: VHS tape" and so on.
    pub steps: &'a [String],
}

/// The splash's clock and pictures. Keep one in the app.
#[derive(Default)]
pub struct SplashState {
    started: Option<Instant>,
    card: Option<egui::TextureHandle>,
    symbol: Option<egui::TextureHandle>,
}

fn ease_out(t: f32) -> f32 {
    1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(3)
}

/// Eases out past the end and settles back, for a small "pop".
fn pop(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0) - 1.0;
    1.0 + 2.2 * t * t * t + 1.2 * t * t
}

/// Progress of something that runs from `from` to `to` seconds, 0 to 1.
fn span(t: f32, from: f32, to: f32) -> f32 {
    ((t - from) / (to - from)).clamp(0.0, 1.0)
}

fn with_alpha(c: Color32, a: f32) -> Color32 {
    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), (a.clamp(0.0, 1.0) * 255.0).round() as u8)
}

impl SplashState {
    /// A splash that starts now.
    pub fn start() -> Self {
        SplashState { started: Some(Instant::now()), ..Default::default() }
    }

    /// Show it again from the beginning.
    pub fn replay(&mut self) {
        self.started = Some(Instant::now());
    }

    pub fn showing(&self) -> bool {
        self.started.is_some()
    }

    /// Draw the splash over everything. Call every frame; it does nothing
    /// once the splash has finished. A click, Space or Esc ends it early.
    /// Returns whether it is still showing.
    pub fn show(&mut self, ctx: &egui::Context, s: &Splash) -> bool {
        self.show_named(ctx, s, "Anton")
    }

    /// The same splash for an app whose name does not start with "Anton":
    /// `first` is the white part of the name, e.g. "SMW " for SMW Studio.
    /// Spaces at its end are kept as a gap before the coloured part.
    pub fn show_named(&mut self, ctx: &egui::Context, s: &Splash, first: &str) -> bool {
        let Some(started) = self.started else { return false };
        let t = started.elapsed().as_secs_f32();
        if t >= SECONDS {
            self.started = None;
            return false;
        }
        ctx.request_repaint();

        let enter = ease_out(span(t, 0.0, 0.38));
        let fade = enter * (1.0 - span(t, SECONDS - 0.32, SECONDS));

        let card_tex = self
            .card
            .get_or_insert_with(|| ctx.load_texture("anton-splash-card", egui::ColorImage::from_rgba_unmultiplied(CARD_PX, s.card_rgba), egui::TextureOptions::LINEAR))
            .id();
        let symbol_tex = self
            .symbol
            .get_or_insert_with(|| {
                ctx.load_texture("anton-splash-symbol", egui::ColorImage::from_rgba_premultiplied([SYMBOL_PX, SYMBOL_PX], s.symbol_rgba), egui::TextureOptions::LINEAR)
            })
            .id();

        let screen = ctx.screen_rect();
        let p = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::new("anton-splash")));
        p.rect_filled(screen, 0.0, Color32::from_black_alpha((0.66 * fade * 255.0) as u8));

        // The card keeps its 3:2 shape and never outgrows the window.
        let fit = ((screen.width() - 48.0) / 780.0).min((screen.height() - 48.0) / 520.0).clamp(0.4, 1.0);
        let size = Vec2::new(780.0, 520.0) * fit * (0.965 + 0.035 * enter);
        let card = Rect::from_center_size(screen.center() + Vec2::new(0.0, 10.0 * (1.0 - enter)), size);
        // One card unit: positions below are written for a 960 x 640 card.
        let u = card.width() / 960.0;
        let at = |x: f32, y: f32| card.min + Vec2::new(x, y) * u;
        let white = |a: f32| Color32::from_white_alpha((a * fade).clamp(0.0, 1.0).mul_add(255.0, 0.0) as u8);

        // Two soft shadows so the card floats.
        p.rect_filled(card.translate(Vec2::new(0.0, 18.0 * u)).expand(12.0 * u), 30.0 * u, Color32::from_black_alpha((0.26 * fade * 255.0) as u8));
        p.rect_filled(card.translate(Vec2::new(0.0, 8.0 * u)).expand(4.0 * u), 24.0 * u, Color32::from_black_alpha((0.36 * fade * 255.0) as u8));
        p.image(card_tex, card, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), white(1.0));

        // ---- the moving art, kept inside the picture half -------------------
        let art = Rect::from_min_max(Pos2::new(card.left() + card.width() * PANEL, card.top()), card.max);
        let ap = p.with_clip_rect(art.shrink(1.0));
        let focal = card.min + Vec2::new(card.width() * FOCAL.x, card.height() * FOCAL.y);
        let art_w = art.width();

        // Rings spread out from the symbol, one after another, for ever.
        for i in 0..4 {
            let phase = (t / 2.6 + i as f32 * 0.25).fract();
            let r = art_w * (0.20 + 0.46 * phase);
            let a = (phase * std::f32::consts::PI).sin() * 0.12 * span(t, 0.2, 0.7);
            ap.circle_stroke(focal, r, Stroke::new(1.0_f32, white(a)));
        }

        // Specks of light drift up through the art and twinkle.
        for i in 0..18 {
            let seed = i as f32 * 12.9898;
            let (rx, ry) = ((seed.sin() * 43758.547).fract().abs(), ((seed * 1.7).cos() * 24634.633).fract().abs());
            let rise = (ry + t * (0.035 + 0.03 * rx)).fract();
            let pos = Pos2::new(art.left() + art_w * rx, art.bottom() - art.height() * rise);
            let twinkle = 0.5 + 0.5 * (t * (1.5 + rx * 2.0) + seed).sin();
            let a = 0.34 * twinkle * (rise * std::f32::consts::PI).sin() * span(t, 0.15, 0.8);
            ap.circle_filled(pos, (0.9 + 1.5 * ry) * u, with_alpha(Color32::WHITE, a * fade));
        }

        // One sweep of light crosses the art as the symbol lands.
        let sweep = span(t, 0.30, 1.25);
        if sweep > 0.0 && sweep < 1.0 {
            let x = art.left() - art_w * 0.35 + art_w * 1.7 * ease_out(sweep);
            let (half, lean) = (art_w * 0.16, art.height() * 0.35);
            let peak = white(0.11 * (sweep * std::f32::consts::PI).sin());
            let mut mesh = egui::Mesh::default();
            for (dx, c) in [(-half, Color32::TRANSPARENT), (0.0, peak), (half, Color32::TRANSPARENT)] {
                mesh.colored_vertex(Pos2::new(x + dx + lean, art.top()), c);
                mesh.colored_vertex(Pos2::new(x + dx - lean, art.bottom()), c);
            }
            for k in [0_u32, 2] {
                mesh.add_triangle(k, k + 1, k + 2);
                mesh.add_triangle(k + 1, k + 3, k + 2);
            }
            ap.add(egui::Shape::mesh(mesh));
        }

        // The symbol pops in, then breathes.
        let land = span(t, 0.16, 0.70);
        if land > 0.0 {
            let breathe = 1.0 + 0.014 * ((t - 0.7).max(0.0) * 2.3).sin();
            let side = SYMBOL_PX as f32 * u * (0.62 + 0.38 * pop(land)) * breathe;
            let a = ease_out(span(t, 0.16, 0.42));
            ap.image(symbol_tex, Rect::from_center_size(focal, Vec2::splat(side)), Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), white(a));
        }

        // A hairline of light round the whole card.
        p.rect_stroke(card, 20.0 * u, Stroke::new(1.0_f32, white(0.10)), StrokeKind::Inside);

        // ---- the words, on the dark panel -----------------------------------
        let lp = p.with_clip_rect(Rect::from_min_max(card.min, Pos2::new(art.left(), card.bottom())));
        let text = |c: Color32, a: f32| with_alpha(c, a * fade);
        let name_in = ease_out(span(t, 0.10, 0.50));
        let slide = -14.0 * u * (1.0 - name_in);
        let big = FontId::new(46.0 * u, FontFamily::Name(theme::BOLD.into()));
        let word = first.trim_end();
        let gap = (first.len() - word.len()) as f32 * ctx.fonts(|f| f.glyph_width(&big, ' '));
        let first = lp.text(at(44.0, 92.0) + Vec2::new(slide, 0.0), Align2::LEFT_TOP, word, big.clone(), text(Color32::WHITE, name_in));
        lp.text(Pos2::new(first.right() + gap, first.top()), Align2::LEFT_TOP, s.app, big, text(s.accent, name_in));

        let body = FontId::new(13.0 * u, FontFamily::Proportional);
        let sub_in = ease_out(span(t, 0.26, 0.66));
        lp.text(at(46.0, 160.0), Align2::LEFT_TOP, s.tagline, body.clone(), text(Color32::from_rgb(190, 190, 198), sub_in));
        lp.text(at(46.0, 182.0), Align2::LEFT_TOP, format!("Version {}", s.version), body.clone(), text(theme::DIM, sub_in));

        // The loading line: one real name after another, then "Ready".
        let loading = span(t, 0.30, SECONDS - 0.85);
        let line = if loading >= 1.0 || s.steps.is_empty() {
            "Ready"
        } else {
            &s.steps[((loading * s.steps.len() as f32) as usize).min(s.steps.len() - 1)]
        };
        let low_in = ease_out(span(t, 0.30, 0.60));
        lp.text(at(46.0, 508.0), Align2::LEFT_TOP, line, body, text(Color32::from_rgb(190, 190, 198), low_in));
        let track = Rect::from_min_size(at(46.0, 536.0), Vec2::new(296.0, 2.0) * u);
        lp.rect_filled(track, 1.0, text(Color32::from_rgb(42, 42, 50), low_in));
        if loading > 0.0 {
            let done = Rect::from_min_size(track.min, Vec2::new(track.width() * loading, track.height()));
            lp.rect_filled(done, 1.0, text(s.accent, low_in));
            if loading < 1.0 {
                lp.circle_filled(done.right_center(), 2.5 * u, text(s.accent.lerp_to_gamma(Color32::WHITE, 0.45), low_in));
            }
        }
        lp.text(at(46.0, 562.0), Align2::LEFT_TOP, "Part of AntonSuite", FontId::new(13.0 * u, FontFamily::Name(theme::STRONG.into())), text(theme::TEXT, low_in));
        lp.text(at(46.0, 584.0), Align2::LEFT_TOP, "\u{a9} 2026 Anton Retro", FontId::new(11.0 * u, FontFamily::Proportional), text(theme::DIM, low_in));

        if t > 0.25 && ctx.input(|i| i.pointer.any_pressed() || i.key_pressed(egui::Key::Escape) || i.key_pressed(egui::Key::Space)) {
            self.started = None;
        }
        self.started.is_some()
    }
}
