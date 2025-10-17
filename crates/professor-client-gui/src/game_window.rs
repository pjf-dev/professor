use eframe::emath::{Pos2, Vec2};
use egui::ViewportCommand;
use std::f32::consts::PI;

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

        let window_size = ctx.viewport_rect().size();

        egui::TopBottomPanel::bottom("player")
            .exact_height(window_size.y * 0.5)
            .resizable(false)
            .show_separator_line(true)
            .show(ctx, |ui| ui.add(crate::widgets::BoardHalf::new("player")));
        // TODO: Fix spacing
        egui::TopBottomPanel::top("opponent")
            .exact_height(window_size.y * 0.5)
            .resizable(false)
            .show_separator_line(true)
            .show(ctx, |ui| {
                ui.add(crate::widgets::BoardHalf::new("opponent").rotate(PI));
            });
    }
}
