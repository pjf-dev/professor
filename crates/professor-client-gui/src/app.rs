use egui::{Pos2, Vec2, ViewportCommand};

#[derive(serde::Deserialize, serde::Serialize)]
#[serde(default)]
pub struct TemplateApp {
    #[serde(skip)]
    window_size: Option<egui::Vec2>,
}

impl Default for TemplateApp {
    fn default() -> Self {
        Self {
            window_size: None,
        }
    }
}

impl TemplateApp {
    /// Called once before the first frame.
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        // This is also where you can customize the look and feel of egui using
        // `cc.egui_ctx.set_visuals` and `cc.egui_ctx.set_fonts`.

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
        if self.window_size.is_none() {
            let monitor_size = ctx.input(|i| i.viewport().monitor_size.unwrap());
            // println!("monitor_size: {:?}", monitor_size);
            let window_size = monitor_size * Vec2::new(5.0/9.0, 0.5);
            // println!("window_size: {:?}", window_size);
            ctx.send_viewport_cmd(ViewportCommand::InnerSize(window_size));
            ctx.send_viewport_cmd(ViewportCommand::MaxInnerSize(window_size));
            ctx.send_viewport_cmd(ViewportCommand::MinInnerSize(window_size));
            ctx.send_viewport_cmd(ViewportCommand::Resizable(false));
            // ctx.send_viewport_cmd(ViewportCommand::Visible(true));
            let pos = Pos2::new(
                (monitor_size.x - window_size.x) / 2.0, // Compute centered X position
                monitor_size.y * (1.0/6.0)
            );
            ctx.send_viewport_cmd(ViewportCommand::OuterPosition(pos));
            self.window_size = Some(window_size);
        }

        // P1 Deck
        egui::SidePanel::left("left_panel").show(ctx, |ui| {
            ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT).with_cross_align(egui::Align::BOTTOM), |ui| {
                // Deck list

            })
        });

        egui::CentralPanel::default().show(ctx, |ui| {
            // The central panel the region left after adding TopPanel's and SidePanel's


            ui.with_layout(egui::Layout::top_down(egui::Align::Center), |ui| {
                ui.add_space((2.0/15.0) * self.window_size.unwrap().y);
                ui.heading("PTCG Professor");
            });

            ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                egui::warn_if_debug_build(ui);
            });
        });

        egui::SidePanel::right("right_panel").show(ctx, |ui| {

        });
    }

    /// Called by the framework to save state before shutdown.
    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        eframe::set_value(storage, eframe::APP_KEY, self);
    }
}
