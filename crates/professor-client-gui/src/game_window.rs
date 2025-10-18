use crate::widgets::HalfType;
use eframe::emath::{Pos2, Vec2};
use egui::ViewportCommand;

// Game window state
pub struct GameWindow {
    sized: bool,
}

impl GameWindow {
    pub fn new() -> Self {
        Self { sized: false }
    }

    pub fn update(&mut self, ctx: &egui::Context) {
        if !self.sized {
            let monitor_size = ctx.input(|i| i.viewport().monitor_size.unwrap());
            let window_size = Vec2::new(monitor_size.x * 0.75, monitor_size.y * (8.0 / 9.0));
            ctx.send_viewport_cmd(ViewportCommand::InnerSize(window_size));
            ctx.send_viewport_cmd(ViewportCommand::MaxInnerSize(window_size));
            ctx.send_viewport_cmd(ViewportCommand::MinInnerSize(window_size));
            ctx.send_viewport_cmd(ViewportCommand::Resizable(false));
            let pos = Pos2::new(
                (monitor_size.x - window_size.x) / 2.0, // Center X
                monitor_size.y * (1.0 / 36.0),
            );
            ctx.send_viewport_cmd(ViewportCommand::OuterPosition(pos));
            self.sized = true;
        }
        let style = ctx.style();

        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(style.visuals.window_fill))
            .show(ctx, |ui| {
                ui.with_layout(egui::Layout::bottom_up(egui::Align::Center), |ui| {
                    ui.add_sized(
                        Vec2::new(ui.available_width(), ui.available_height() * 0.5),
                        crate::widgets::BoardHalf::new(HalfType::Player),
                    );
                    ui.separator();
                    ui.add_sized(
                        Vec2::new(ui.available_width(), ui.available_height()),
                        crate::widgets::BoardHalf::new(HalfType::Opponent),
                    );
                });
            });
    }
}
