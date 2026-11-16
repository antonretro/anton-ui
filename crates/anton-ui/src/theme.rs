//! Shared AntonOS / AntonSuite visual system: colors, radii, typography,
//! panel frames, and header strips.

use eframe::egui::{
    self, Color32, CornerRadius, FontFamily, FontId, Margin, Rect, Shadow, Stroke, Vec2,
};
use std::path::PathBuf;
use std::sync::Arc;

static ACCENT_RGB: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0xE60012);

pub const ACCENT_CHOICES: [(&str, [u8; 3]); 5] = [
    ("AntonCut Red", [230, 0, 18]),
    ("Anton Blue", [79, 140, 255]),
    ("SMW Gold", [245, 158, 11]),
    ("Arcade Orange", [255, 122, 26]),
    ("Studio Purple", [168, 85, 247]),
];

pub fn accent() -> Color32 {
    let v = ACCENT_RGB.load(std::sync::atomic::Ordering::Relaxed);
    Color32::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8)
}

pub fn set_accent(rgb: [u8; 3]) {
    let v = (rgb[0] as u32) << 16 | (rgb[1] as u32) << 8 | rgb[2] as u32;
    ACCENT_RGB.store(v, std::sync::atomic::Ordering::Relaxed);
}

pub const BG0: Color32 = Color32::from_rgb(11, 11, 13);
pub const BG1: Color32 = Color32::from_rgb(21, 21, 24);
pub const BG2: Color32 = Color32::from_rgb(30, 30, 34);
pub const WINDOW: Color32 = Color32::from_rgb(34, 34, 39);
pub const LINE: Color32 = Color32::from_rgb(44, 44, 50);
pub const TEXT: Color32 = Color32::from_rgb(228, 228, 233);
pub const DIM: Color32 = Color32::from_rgb(138, 138, 148);
pub const OK: Color32 = Color32::from_rgb(72, 199, 120);
pub const WARN: Color32 = Color32::from_rgb(240, 178, 50);

const FILL: Color32 = Color32::from_rgb(40, 40, 46);
const FILL_HOVER: Color32 = Color32::from_rgb(53, 53, 60);
const FILL_PRESS: Color32 = Color32::from_rgb(64, 64, 72);

pub const RADIUS_SMALL: u8 = 4;
pub const RADIUS_CARD: u8 = 6;
pub const RADIUS_WINDOW: u8 = 8;

pub const HEADER_H: f32 = 26.0;
pub const FONT_SMALL: f32 = 10.5;
pub const FONT_BODY: f32 = 12.0;
pub const FONT_TITLE: f32 = 12.5;

const STRONG: &str = "ui-strong";

pub fn title_font() -> FontId {
    FontId::new(FONT_TITLE, FontFamily::Name(STRONG.into()))
}

pub fn install_fonts(fonts: &mut egui::FontDefinitions) {
    let dir = std::env::var_os("WINDIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("C:/Windows"))
        .join("Fonts");
    let read = |file: &str| std::fs::read(dir.join(file)).ok();
    let mut base = fonts
        .families
        .get(&FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();
    if let Some(bytes) = read("segoeui.ttf") {
        fonts
            .font_data
            .insert("ui".into(), Arc::new(egui::FontData::from_owned(bytes)));
        base.insert(0, "ui".into());
        fonts
            .families
            .insert(FontFamily::Proportional, base.clone());
    }
    let mut strong = base;
    if let Some(bytes) = read("seguisb.ttf") {
        fonts
            .font_data
            .insert(STRONG.into(), Arc::new(egui::FontData::from_owned(bytes)));
        strong.insert(0, STRONG.into());
    }
    fonts
        .families
        .insert(FontFamily::Name(STRONG.into()), strong);
}

pub fn init_ctx(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    install_fonts(&mut fonts);
    ctx.set_fonts(fonts);
    apply(ctx);
}

pub fn init_ctx_with_accent(ctx: &egui::Context, rgb: [u8; 3]) {
    set_accent(rgb);
    init_ctx(ctx);
}

pub fn apply(ctx: &egui::Context) {
    let mut v = egui::Visuals::dark();
    v.override_text_color = Some(TEXT);
    v.panel_fill = BG0;
    v.window_fill = WINDOW;
    v.extreme_bg_color = BG0;
    v.faint_bg_color = BG1;
    v.window_corner_radius = CornerRadius::same(RADIUS_WINDOW);
    v.window_stroke = Stroke::new(1.0_f32, LINE);
    v.window_shadow = Shadow {
        offset: [0, 4],
        blur: 14,
        spread: 0,
        color: Color32::from_black_alpha(120),
    };
    v.selection.bg_fill = accent();
    v.selection.stroke = Stroke::new(1.0_f32, TEXT);
    v.widgets.noninteractive.bg_fill = BG1;
    v.widgets.noninteractive.weak_bg_fill = BG1;
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, LINE);
    v.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, DIM);
    v.widgets.noninteractive.corner_radius = CornerRadius::same(RADIUS_SMALL);

    v.widgets.inactive.bg_fill = FILL;
    v.widgets.inactive.weak_bg_fill = FILL;
    v.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, LINE);
    v.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, TEXT);
    v.widgets.inactive.corner_radius = CornerRadius::same(RADIUS_SMALL);

    v.widgets.hovered.bg_fill = FILL_HOVER;
    v.widgets.hovered.weak_bg_fill = FILL_HOVER;
    v.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, Color32::from_rgb(76, 76, 86));
    v.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, TEXT);
    v.widgets.hovered.corner_radius = CornerRadius::same(RADIUS_SMALL);

    v.widgets.active.bg_fill = FILL_PRESS;
    v.widgets.active.weak_bg_fill = FILL_PRESS;
    v.widgets.active.bg_stroke = Stroke::new(1.0_f32, accent());
    v.widgets.active.fg_stroke = Stroke::new(1.0_f32, TEXT);
    v.widgets.active.corner_radius = CornerRadius::same(RADIUS_SMALL);

    let mut style = (*ctx.style()).clone();
    style.visuals = v;
    style.spacing.item_spacing = Vec2::new(6.0, 6.0);
    style.spacing.button_padding = Vec2::new(8.0, 4.0);
    style.text_styles.insert(
        egui::TextStyle::Body,
        FontId::new(FONT_BODY, FontFamily::Proportional),
    );
    style.text_styles.insert(
        egui::TextStyle::Button,
        FontId::new(FONT_BODY, FontFamily::Proportional),
    );
    style.text_styles.insert(
        egui::TextStyle::Small,
        FontId::new(FONT_SMALL, FontFamily::Proportional),
    );
    ctx.set_style(style);
}

pub fn panel_frame() -> egui::Frame {
    egui::Frame::NONE
        .fill(BG1)
        .stroke(Stroke::new(1.0_f32, LINE))
        .corner_radius(CornerRadius::same(RADIUS_CARD))
        .inner_margin(Margin::same(8))
}

pub fn header_strip(ui: &mut egui::Ui, title: &str, right_hint: Option<&str>) {
    let rect = Rect::from_min_size(ui.cursor().min, Vec2::new(ui.available_width(), HEADER_H));
    ui.allocate_rect(rect, egui::Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, CornerRadius::same(RADIUS_SMALL), BG2);
    p.text(
        rect.left_center() + Vec2::new(8.0, 0.0),
        egui::Align2::LEFT_CENTER,
        title,
        title_font(),
        TEXT,
    );
    if let Some(hint) = right_hint {
        p.text(
            rect.right_center() - Vec2::new(8.0, 0.0),
            egui::Align2::RIGHT_CENTER,
            hint,
            FontId::new(FONT_SMALL, FontFamily::Proportional),
            DIM,
        );
    }
    ui.add_space(4.0);
}
