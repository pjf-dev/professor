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
            // Centered
            let pos = Pos2::new(
                (monitor_size.x - window_size.x) / 2.0,
                (monitor_size.y - window_size.y) / 2.0,
            );
            ctx.send_viewport_cmd(ViewportCommand::OuterPosition(pos));
            self.sized = true;
        }
    }
}
