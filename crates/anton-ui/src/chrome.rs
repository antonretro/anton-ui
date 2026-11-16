//! Cohesive AntonSuite File UX, Top Ribbon, Preferences, About, Home Page, and Status Bar.

use crate::theme;
use eframe::egui;
use std::path::PathBuf;

pub const DEFAULT_WINDOW: [f32; 2] = [1280.0, 780.0];
pub const MIN_WINDOW: [f32; 2] = [960.0, 600.0];
pub const PREFS_SIZE: [f32; 2] = [440.0, 300.0];
pub const ABOUT_SIZE: [f32; 2] = [380.0, 210.0];

#[derive(Default)]
pub struct FileActions {
    pub new_project: bool,
    pub open_project: bool,
    pub save: bool,
    pub save_as: bool,
    pub close_project: bool,
}

#[derive(Default)]
pub struct SuiteWindows {
    pub prefs_open: bool,
    pub about_open: bool,
    pub accent_idx: usize,
    pub autosave_minutes: u32,
}

impl SuiteWindows {
    pub fn new() -> Self {
        Self {
            prefs_open: false,
            about_open: false,
            accent_idx: 0,
            autosave_minutes: 5,
        }
    }

    pub fn with_accent_idx(accent_idx: usize) -> Self {
        let idx = accent_idx % theme::ACCENT_CHOICES.len();
        theme::set_accent(theme::ACCENT_CHOICES[idx].1);
        Self {
            prefs_open: false,
            about_open: false,
            accent_idx: idx,
            autosave_minutes: 5,
        }
    }
}

/// Standard eframe ViewportBuilder for all AntonSuite apps.
pub fn default_viewport(title: &str) -> egui::ViewportBuilder {
    egui::ViewportBuilder::default()
        .with_inner_size(DEFAULT_WINDOW)
        .with_min_inner_size(MIN_WINDOW)
        .with_title(title)
}

/// Returns `Documents\<folder_name>` and creates it if missing.
pub fn default_projects_dir(folder_name: &str) -> PathBuf {
    let base = std::env::var_os("USERPROFILE")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
        .join("Documents")
        .join(folder_name);
    let _ = std::fs::create_dir_all(&base);
    base
}

/// Global AntonSuite keyboard shortcuts: Ctrl+N, Ctrl+O, Ctrl+S, Ctrl+Shift+S.
pub fn poll_file_shortcuts(ctx: &egui::Context, actions: &mut FileActions) {
    ctx.input(|i| {
        let ctrl = i.modifiers.ctrl || i.modifiers.mac_cmd;
        if ctrl && i.key_pressed(egui::Key::N) {
            actions.new_project = true;
        } else if ctrl && i.key_pressed(egui::Key::O) {
            actions.open_project = true;
        } else if ctrl && i.modifiers.shift && i.key_pressed(egui::Key::S) {
            actions.save_as = true;
        } else if ctrl && !i.modifiers.shift && i.key_pressed(egui::Key::S) {
            actions.save = true;
        }
    });
}

/// Standard AntonSuite File / Edit / Help menus + Top Ribbon.
pub fn top_ribbon(
    ctx: &egui::Context,
    brand: &str,
    wins: &mut SuiteWindows,
    actions: &mut FileActions,
    add_contents: impl FnOnce(&mut egui::Ui),
) {
    egui::TopBottomPanel::top("anton_top_bar")
        .exact_height(40.0)
        .frame(
            egui::Frame::NONE
                .fill(theme::BG1)
                .stroke(egui::Stroke::new(1.0_f32, theme::LINE))
                .inner_margin(egui::Margin::symmetric(10, 6)),
        )
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("●").color(theme::accent()));
                ui.label(
                    egui::RichText::new(brand)
                        .font(theme::title_font())
                        .color(theme::TEXT),
                );
                ui.separator();

                ui.menu_button("File", |ui| {
                    if ui.button("New Project\tCtrl+N").clicked() {
                        actions.new_project = true;
                        ui.close_menu();
                    }
                    if ui.button("Open…\tCtrl+O").clicked() {
                        actions.open_project = true;
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.button("Save\tCtrl+S").clicked() {
                        actions.save = true;
                        ui.close_menu();
                    }
                    if ui.button("Save As…\tCtrl+Shift+S").clicked() {
                        actions.save_as = true;
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.button("Close / Home").clicked() {
                        actions.close_project = true;
                        ui.close_menu();
                    }
                });

                ui.menu_button("Edit", |ui| {
                    if ui.button("Preferences…").clicked() {
                        wins.prefs_open = true;
                        ui.close_menu();
                    }
                });

                ui.menu_button("Help", |ui| {
                    if ui.button(format!("About {brand}…")).clicked() {
                        wins.about_open = true;
                        ui.close_menu();
                    }
                });

                ui.separator();
                add_contents(ui);
            });
        });
}

/// Standard AntonSuite Preferences & About floating windows.
pub fn show_suite_windows(
    ctx: &egui::Context,
    app_name: &str,
    version: &str,
    tagline: &str,
    wins: &mut SuiteWindows,
) {
    if wins.prefs_open {
        let mut open = wins.prefs_open;
        egui::Window::new("Preferences")
            .open(&mut open)
            .resizable(false)
            .fixed_size(PREFS_SIZE)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                theme::header_strip(ui, "Appearance (AntonOS Suite)", None);
                ui.horizontal(|ui| {
                    ui.label("Accent Color:");
                    for (idx, (name, rgb)) in theme::ACCENT_CHOICES.iter().enumerate() {
                        let selected = wins.accent_idx == idx;
                        if ui.selectable_label(selected, *name).clicked() {
                            wins.accent_idx = idx;
                            theme::set_accent(*rgb);
                            theme::apply(ctx);
                        }
                    }
                });
                ui.add_space(8.0);
                theme::header_strip(ui, "Projects & Autosave", None);
                ui.add(
                    egui::Slider::new(&mut wins.autosave_minutes, 1..=30)
                        .text("Autosave Interval (min)"),
                );
            });
        wins.prefs_open = open;
    }

    if wins.about_open {
        let mut open = wins.about_open;
        egui::Window::new(format!("About {app_name}"))
            .open(&mut open)
            .resizable(false)
            .fixed_size(ABOUT_SIZE)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                ui.vertical_centered(|ui| {
                    ui.add_space(6.0);
                    ui.label(
                        egui::RichText::new(format!("● {app_name}"))
                            .size(18.0)
                            .strong()
                            .color(theme::TEXT),
                    );
                    ui.label(
                        egui::RichText::new(format!("Version {version} — AntonOS Creative Suite"))
                            .small()
                            .color(theme::DIM),
                    );
                    ui.add_space(8.0);
                    ui.label(tagline);
                    ui.add_space(10.0);
                    ui.label(
                        egui::RichText::new("Shared design language with AntonCut, Anton, & SMW Studio")
                            .small()
                            .color(theme::DIM),
                    );
                });
            });
        wins.about_open = open;
    }
}

/// Standard AntonSuite Home page card layout (like Adobe / AntonCut).
pub fn show_home_page(
    ui: &mut egui::Ui,
    app_name: &str,
    subtitle: &str,
    templates: &[(&str, &str)],
    actions: &mut FileActions,
) -> Option<usize> {
    let mut picked_template = None;
    ui.add_space(24.0);
    ui.horizontal(|ui| {
        ui.add_space(24.0);
        ui.vertical(|ui| {
            ui.label(
                egui::RichText::new(format!("Welcome to {app_name}"))
                    .size(22.0)
                    .strong()
                    .color(theme::TEXT),
            );
            ui.label(egui::RichText::new(subtitle).color(theme::DIM));
            ui.add_space(16.0);

            ui.horizontal(|ui| {
                let new_btn = egui::Button::new(
                    egui::RichText::new("+ New Project").strong().color(egui::Color32::WHITE),
                )
                .fill(theme::accent());
                if ui.add(new_btn).clicked() {
                    actions.new_project = true;
                }
                if ui.button("Open Existing…").clicked() {
                    actions.open_project = true;
                }
            });

            ui.add_space(20.0);
            theme::header_strip(ui, "Start from Template", Some("AntonSuite"));
            ui.horizontal_wrapped(|ui| {
                for (idx, (title, desc)) in templates.iter().enumerate() {
                    theme::panel_frame().show(ui, |ui| {
                        ui.set_width(210.0);
                        ui.label(egui::RichText::new(*title).strong().color(theme::TEXT));
                        ui.label(egui::RichText::new(*desc).small().color(theme::DIM));
                        ui.add_space(6.0);
                        if ui.small_button("Create").clicked() {
                            picked_template = Some(idx);
                        }
                    });
                }
            });
        });
    });
    picked_template
}

/// Standard AntonSuite 24px bottom status bar.
pub fn status_bar(
    ctx: &egui::Context,
    project_path: Option<&PathBuf>,
    dirty: bool,
    target_info: &str,
    status_msg: &str,
) {
    let dirty_mark = if dirty { " *" } else { "" };
    egui::TopBottomPanel::bottom("anton_status_bar")
        .exact_height(24.0)
        .frame(
            egui::Frame::NONE
                .fill(theme::BG1)
                .stroke(egui::Stroke::new(1.0_f32, theme::LINE))
                .inner_margin(egui::Margin::symmetric(10, 3)),
        )
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                let path_label = project_path
                    .and_then(|p| p.file_name())
                    .and_then(|n| n.to_str())
                    .unwrap_or("Unsaved Project");
                ui.label(
                    egui::RichText::new(format!("{path_label}{dirty_mark}"))
                        .small()
                        .color(theme::TEXT),
                );
                ui.separator();
                ui.label(
                    egui::RichText::new(target_info)
                        .small()
                        .color(theme::DIM),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(egui::RichText::new(status_msg).small().color(theme::DIM));
                });
            });
        });
}
