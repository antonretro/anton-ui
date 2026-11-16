use anton_ui::{chrome, eframe, theme};
use eframe::egui;
use std::path::PathBuf;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    Home,
    Workspace,
}

struct StarterApp {
    page: Page,
    project_path: Option<PathBuf>,
    dirty: bool,
    status_msg: String,
    wins: chrome::SuiteWindows,
}

impl StarterApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        theme::init_ctx(&cc.egui_ctx);
        Self {
            page: Page::Home,
            project_path: None,
            dirty: false,
            status_msg: "Ready".to_string(),
            wins: chrome::SuiteWindows::new(),
        }
    }
}

impl eframe::App for StarterApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let mut actions = chrome::FileActions::default();
        chrome::poll_file_shortcuts(ctx, &mut actions);

        chrome::top_ribbon(ctx, "ANTON TEMPLATE", &mut self.wins, &mut actions, |ui| {
            if ui.selectable_label(self.page == Page::Home, "Home").clicked() {
                self.page = Page::Home;
            }
            if ui.selectable_label(self.page == Page::Workspace, "Workspace").clicked() {
                self.page = Page::Workspace;
            }
        });

        if actions.new_project {
            self.project_path = None;
            self.dirty = false;
            self.page = Page::Workspace;
            self.status_msg = "New project".to_string();
        } else if actions.close_project {
            self.page = Page::Home;
        } else if actions.save || actions.save_as {
            let dir = chrome::default_projects_dir("Anton Projects");
            if let Some(p) = anton_ui::rfd::FileDialog::new()
                .set_directory(&dir)
                .save_file()
            {
                self.project_path = Some(p);
                self.dirty = false;
                self.status_msg = "Saved".to_string();
            }
        }

        chrome::status_bar(
            ctx,
            self.project_path.as_ref(),
            self.dirty,
            "AntonSuite Template",
            &self.status_msg,
        );

        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(theme::BG0).inner_margin(16))
            .show(ctx, |ui| match self.page {
                Page::Home => {
                    let templates = [
                        ("Blank Project", "Start from an empty workspace"),
                        ("Platformer", "Side-scrolling 2D starter"),
                    ];
                    if chrome::show_home_page(
                        ui,
                        "Anton Template",
                        "AntonOS Creative Suite — Shared App Shell",
                        &templates,
                        &mut actions,
                    )
                    .is_some()
                    {
                        self.page = Page::Workspace;
                    }
                }
                Page::Workspace => {
                    theme::panel_frame().show(ui, |ui| {
                        theme::header_strip(ui, "Workspace", Some("anton-ui"));
                        ui.label("Clone apps/anton-template to start any new AntonSuite app with identical window sizes, File/Edit/Help menus, Preferences, About, Home page, and Status Bar.");
                    });
                }
            });

        chrome::show_suite_windows(
            ctx,
            "Anton Template",
            "0.1.0",
            "Starter template for AntonOS Suite desktop apps.",
            &mut self.wins,
        );
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: chrome::default_viewport("Anton Template"),
        ..Default::default()
    };
    eframe::run_native(
        "Anton Template",
        options,
        Box::new(|cc| Ok(Box::new(StarterApp::new(cc)))),
    )
}
