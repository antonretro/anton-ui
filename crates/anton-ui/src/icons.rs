//! The one icon set for every Anton app: Phosphor (MIT, see
//! THIRD_PARTY_NOTICES.md). Widgets name an [`Icon`], never a raw glyph, so
//! one action always has one picture. Outline weight at rest, fill weight
//! when the control is on or selected.

use eframe::egui::{Align2, Color32, FontData, FontDefinitions, FontFamily, FontId, Painter, Rect};
use egui_phosphor::{fill, regular};
use std::sync::Arc;

const REGULAR: &str = "phosphor";
const FILL: &str = "phosphor-fill";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Icon {
    // Transport
    Play,
    Pause,
    ToStart,
    ToEnd,
    Record,
    Stop,
    /// Play again from the start when the end is reached.
    Loop,
    // Edit actions
    Blade,
    Trash,
    Undo,
    Redo,
    Plus,
    Minus,
    Close,
    Check,
    Search,
    Import,
    Ship,
    Link,
    Group,
    Connect,
    Append,
    Transition,
    Left,
    Right,
    // Pages and spaces
    Home,
    Calendar,
    Ideas,
    Pool,
    Script,
    Edit,
    Look,
    Motion,
    Sound,
    Captions,
    Docs,
    // Kinds of media
    Film,
    Wave,
    Picture,
}

impl Icon {
    /// Every icon, for tests and the gallery.
    pub const ALL: [Icon; 39] = [
        Icon::Play, Icon::Pause, Icon::ToStart, Icon::ToEnd, Icon::Record, Icon::Stop, Icon::Loop,
        Icon::Blade, Icon::Trash, Icon::Undo, Icon::Redo, Icon::Plus, Icon::Minus, Icon::Close, Icon::Check,
        Icon::Search, Icon::Import, Icon::Ship, Icon::Link, Icon::Group, Icon::Connect, Icon::Append,
        Icon::Transition, Icon::Left, Icon::Right, Icon::Home, Icon::Calendar, Icon::Ideas, Icon::Pool,
        Icon::Script, Icon::Edit, Icon::Look, Icon::Motion, Icon::Sound, Icon::Captions, Icon::Docs,
        Icon::Film, Icon::Wave, Icon::Picture,
    ];

    /// The outline glyph.
    pub fn outline(self) -> &'static str {
        match self {
            Icon::Play => regular::PLAY,
            Icon::Pause => regular::PAUSE,
            Icon::ToStart => regular::SKIP_BACK,
            Icon::ToEnd => regular::SKIP_FORWARD,
            Icon::Record => regular::RECORD,
            Icon::Stop => regular::STOP,
            Icon::Blade => regular::SCISSORS,
            Icon::Trash => regular::TRASH,
            Icon::Loop => regular::REPEAT,
            Icon::Undo => regular::ARROW_U_UP_LEFT,
            Icon::Redo => regular::ARROW_U_UP_RIGHT,
            Icon::Plus => regular::PLUS,
            Icon::Minus => regular::MINUS,
            Icon::Close => regular::X,
            Icon::Check => regular::SEAL_CHECK,
            Icon::Search => regular::MAGNIFYING_GLASS,
            Icon::Import => regular::DOWNLOAD_SIMPLE,
            Icon::Ship => regular::EXPORT,
            Icon::Link => regular::LINK,
            Icon::Group => regular::SELECTION_ALL,
            Icon::Connect => regular::STACK,
            Icon::Append => regular::ARROW_LINE_RIGHT,
            Icon::Transition => regular::INTERSECT,
            Icon::Left => regular::CARET_LEFT,
            Icon::Right => regular::CARET_RIGHT,
            Icon::Home => regular::HOUSE,
            Icon::Calendar => regular::CALENDAR_BLANK,
            Icon::Ideas => regular::LIGHTBULB,
            Icon::Pool => regular::SQUARES_FOUR,
            Icon::Script => regular::SCROLL,
            Icon::Edit => regular::FILM_STRIP,
            Icon::Look => regular::PALETTE,
            Icon::Motion => regular::ARROWS_OUT_CARDINAL,
            Icon::Sound => regular::SPEAKER_HIGH,
            Icon::Captions => regular::SUBTITLES,
            Icon::Docs => regular::BOOK_OPEN,
            Icon::Film => regular::VIDEO_CAMERA,
            Icon::Wave => regular::WAVEFORM,
            Icon::Picture => regular::IMAGE,
        }
    }

    /// The filled glyph (same picture, fill weight).
    pub fn filled(self) -> &'static str {
        match self {
            Icon::Play => fill::PLAY,
            Icon::Pause => fill::PAUSE,
            Icon::ToStart => fill::SKIP_BACK,
            Icon::ToEnd => fill::SKIP_FORWARD,
            Icon::Record => fill::RECORD,
            Icon::Stop => fill::STOP,
            Icon::Loop => fill::REPEAT,
            Icon::Blade => fill::SCISSORS,
            Icon::Trash => fill::TRASH,
            Icon::Undo => fill::ARROW_U_UP_LEFT,
            Icon::Redo => fill::ARROW_U_UP_RIGHT,
            Icon::Plus => fill::PLUS,
            Icon::Minus => fill::MINUS,
            Icon::Close => fill::X,
            Icon::Check => fill::SEAL_CHECK,
            Icon::Search => fill::MAGNIFYING_GLASS,
            Icon::Import => fill::DOWNLOAD_SIMPLE,
            Icon::Ship => fill::EXPORT,
            Icon::Link => fill::LINK,
            Icon::Group => fill::SELECTION_ALL,
            Icon::Connect => fill::STACK,
            Icon::Append => fill::ARROW_LINE_RIGHT,
            Icon::Transition => fill::INTERSECT,
            Icon::Left => fill::CARET_LEFT,
            Icon::Right => fill::CARET_RIGHT,
            Icon::Home => fill::HOUSE,
            Icon::Calendar => fill::CALENDAR_BLANK,
            Icon::Ideas => fill::LIGHTBULB,
            Icon::Pool => fill::SQUARES_FOUR,
            Icon::Script => fill::SCROLL,
            Icon::Edit => fill::FILM_STRIP,
            Icon::Look => fill::PALETTE,
            Icon::Motion => fill::ARROWS_OUT_CARDINAL,
            Icon::Sound => fill::SPEAKER_HIGH,
            Icon::Captions => fill::SUBTITLES,
            Icon::Docs => fill::BOOK_OPEN,
            Icon::Film => fill::VIDEO_CAMERA,
            Icon::Wave => fill::WAVEFORM,
            Icon::Picture => fill::IMAGE,
        }
    }

    /// The glyph for a weight: fill when on, outline at rest.
    pub fn glyph(self, on: bool) -> &'static str {
        if on { self.filled() } else { self.outline() }
    }

    /// "icon text" for a button label. Works in ordinary text because
    /// `install` adds the outline font as the last fallback.
    pub fn label(self, text: &str) -> String {
        format!("{}  {}", self.outline(), text)
    }

    /// Font family that holds this weight's glyphs.
    pub fn family(on: bool) -> FontFamily {
        FontFamily::Name(if on { FILL } else { REGULAR }.into())
    }
}

/// Register the two Phosphor weights. Called by `theme::install_fonts`.
pub fn install(fonts: &mut FontDefinitions) {
    for (name, variant) in [(REGULAR, egui_phosphor::Variant::Regular), (FILL, egui_phosphor::Variant::Fill)] {
        fonts.font_data.insert(name.into(), Arc::new(FontData::from_static(variant.font_bytes())));
        fonts.families.insert(FontFamily::Name(name.into()), vec![name.into()]);
    }
    // In the ordinary text chain, so `Icon::label` works in any widget. Second,
    // straight after the interface face (which sets the line height): egui's
    // own icon font and Ubuntu have other pictures on 34 of Phosphor's private
    // codes, so Phosphor must come before them. It holds only private codes,
    // so ordinary text is unchanged.
    if let Some(chain) = fonts.families.get_mut(&FontFamily::Proportional) {
        chain.insert(1.min(chain.len()), REGULAR.into());
    }
}

/// Draw an icon centred in `rect` (a square: its side is the glyph size).
pub fn paint(p: &Painter, icon: Icon, rect: Rect, colour: Color32, on: bool) {
    let size = rect.width().min(rect.height());
    p.text(rect.center(), Align2::CENTER_CENTER, icon.glyph(on), FontId::new(size, Icon::family(on)), colour);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_icon_has_two_glyphs_and_none_repeat() {
        let mut seen = std::collections::HashSet::new();
        for i in Icon::ALL {
            assert!(!i.outline().is_empty() && !i.filled().is_empty());
            assert!(seen.insert(i.outline()), "{i:?} reuses a picture");
        }
    }
}
