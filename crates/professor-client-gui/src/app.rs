use egui::{Margin, Pos2, Vec2, ViewportCommand};

#[derive(serde::Deserialize, serde::Serialize)]
#[serde(default)]
pub struct TemplateApp {
    #[serde(skip)]
    sized: bool,
    p1_deck: String,
    p2_deck: String,
}

impl Default for TemplateApp {
    fn default() -> Self {
        Self {
            sized: false,
            p1_deck: String::new(),
            p2_deck: String::new(),
        }
    }
}

impl TemplateApp {
    /// Called once before the first frame.
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        // This is also where you can customize the look and feel of egui using
        // `cc.egui_ctx.set_visuals` and `cc.egui_ctx.set_fonts`.
        cc.egui_ctx.all_styles_mut(|style| {
            style.spacing.item_spacing = Vec2::ZERO;
            style.spacing.window_margin = Margin::ZERO;
        });

        // Load previous app state (if any).
        // Note that you must enable the `persistence` feature for this to work.
        if let Some(storage) = cc.storage {
            eframe::get_value(storage, eframe::APP_KEY).unwrap_or_default()
        } else {
            Default::default()
        }
    }
}

impl eframe::App for TemplateApp {
    /// Called each time the UI needs repainting, which may be many times per second
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if !self.sized {
            let monitor_size = ctx.input(|i| i.viewport().monitor_size.unwrap());
            // println!("monitor_size: {:?}", monitor_size);
            let window_size = monitor_size * Vec2::new(5.0 / 9.0, 0.5);
            // println!("window_size: {:?}", window_size);
            ctx.send_viewport_cmd(ViewportCommand::InnerSize(window_size));
            ctx.send_viewport_cmd(ViewportCommand::MaxInnerSize(window_size));
            ctx.send_viewport_cmd(ViewportCommand::MinInnerSize(window_size));
            ctx.send_viewport_cmd(ViewportCommand::Resizable(false));
            // ctx.send_viewport_cmd(ViewportCommand::Visible(true));
            let pos = Pos2::new(
                (monitor_size.x - window_size.x) / 2.0, // Compute centered X position
                monitor_size.y * (1.0 / 6.0),
            );
            ctx.send_viewport_cmd(ViewportCommand::OuterPosition(pos));
            self.sized = true;
        }

        let window_size = ctx.viewport_rect().size();
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.with_layout(egui::Layout::left_to_right(egui::Align::LEFT), |ui| {
                // P1 Deck
                ui.allocate_ui_with_layout(
                    Vec2::new(window_size.x * 0.25, window_size.y),
                    egui::Layout::bottom_up(egui::Align::Center),
                    |ui| {
                        ui.add_space(window_size.y * (1.0 / 15.0));
                        ui.add_sized(
                            Vec2::new(window_size.x * (17.0 / 96.0), window_size.y * (2.0 / 5.0)),
                            egui::TextEdit::multiline(&mut self.p1_deck),
                        );
                        ui.add_sized(
                            Vec2::new(window_size.x * (17.0 / 96.0), window_size.y * (1.0 / 15.0)),
                            egui::Label::new(egui::RichText::new("Player 1 Deck").heading()),
                        );
                    },
                );

                ui.separator();

                // Central Section
                ui.allocate_ui_with_layout(
                    Vec2::new(window_size.x * 0.5, window_size.y),
                    egui::Layout::top_down(egui::Align::Center),
                    |ui| {
                        let y_size = window_size.y * (2.0 / 15.0);
                        ui.add_space(y_size);
                        ui.add_sized(
                            Vec2::new(window_size.x / 2.0, y_size),
                            egui::Label::new(egui::RichText::new("PTCG Professor")),
                        );
                    },
                );

                ui.separator();

                // P2 Deck
                ui.allocate_ui_with_layout(
                    Vec2::new(window_size.x * 0.25, window_size.y),
                    egui::Layout::bottom_up(egui::Align::Center),
                    |ui| {
                        ui.add_space(window_size.y * (1.0 / 15.0));
                        ui.add_sized(
                            Vec2::new(window_size.x * (17.0 / 96.0), window_size.y * (2.0 / 5.0)),
                            egui::TextEdit::multiline(&mut self.p2_deck),
                        );
                        ui.add_sized(
                            Vec2::new(window_size.x * (17.0 / 96.0), window_size.y * (1.0 / 15.0)),
                            egui::Label::new(egui::RichText::new("Player 2 Deck").heading()),
                        );
                    },
                );
            });
            // ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
            //     egui::warn_if_debug_build(ui);
            // });
        });
    }

    /// Called by the framework to save state before shutdown.
    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        eframe::set_value(storage, eframe::APP_KEY, self);
    }
}
