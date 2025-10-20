use crate::widgets::{BoardHalf, HalfType};
use eframe::emath::{Pos2, Vec2};
use egui::ViewportCommand;

#[derive(Default)]
pub struct Sizes {
    pub window_size: Vec2,
    pub card_size: Vec2,
    pub card_size_2x: Vec2,
    pub space_xs: Vec2,
    pub space_sm: Vec2,
    pub space_md: Vec2,
    pub side_x: f32,
    pub central_x: f32,
    pub between_space: f32,
    pub modal_width: f32,
}

// Game window state
pub struct GameWindow {
    sized: bool,
    sizes: Sizes,
}

impl GameWindow {
    pub fn new() -> Self {
        Self {
            sized: false,
            sizes: Default::default(),
        }
    }

    pub fn update(&mut self, ctx: &egui::Context) {
        if !self.sized {
            let monitor_size = ctx.input(|i| i.viewport().monitor_size.unwrap());
            let window_size = Vec2::new(monitor_size.x * 0.75, monitor_size.y * (8.0 / 9.0));
            ctx.send_viewport_cmd(ViewportCommand::InnerSize(window_size));
            // ctx.send_viewport_cmd(ViewportCommand::MaxInnerSize(window_size));
            // ctx.send_viewport_cmd(ViewportCommand::MinInnerSize(window_size));
            ctx.send_viewport_cmd(ViewportCommand::Resizable(true));
            let pos = Pos2::new(
                (monitor_size.x - window_size.x) / 2.0, // Center X
                monitor_size.y * (1.0 / 36.0),
            );
            ctx.send_viewport_cmd(ViewportCommand::OuterPosition(pos));
            ctx.send_viewport_cmd(ViewportCommand::Visible(true));
            ctx.send_viewport_cmd(ViewportCommand::Focus);
            self.sized = true;
        }
        let style = ctx.style();

        let window_size = ctx.available_rect().size();
        // let central_width = window_size.y * (245.0 / 342.0);
        if window_size != self.sizes.window_size {
            // Reclac sizes
            // let card_ratio: f32 = 245.0 / 342.0;
            let desired_height = window_size.y / 7.0;
            let desired_width = window_size.x / 15.5;
            let calc_width = (245.0 / 342.0) * desired_height;
            let card_size = if calc_width > desired_width {
                let calc_height = desired_width * (342.0 / 245.0);
                Vec2::new(desired_width, calc_height)
            } else {
                Vec2::new(calc_width, desired_height)
            };
            let sizes = Sizes {
                window_size,
                card_size,
                card_size_2x: card_size * 2.0,
                space_xs: Vec2::new(card_size.x / 18.0, card_size.y / 24.0),
                space_sm: Vec2::new(card_size.x / 12.0, card_size.y / 16.0),
                space_md: Vec2::new(card_size.x / 6.0, card_size.y / 8.0),
                side_x: window_size.x * 0.25,
                central_x: window_size.x * 0.5,
                between_space: card_size.y / 2.0,
                modal_width: window_size.x * 0.75,
            };
            self.sizes = sizes;
        }

        egui::CentralPanel::default()
            .frame(
                egui::Frame::new().fill(style.visuals.window_fill), // Set to always ensure card frame size is scaled to aspect ratio
                                                                    // .inner_margin(MarginF32::symmetric(central_width, 0.0))
            )
            .show(ctx, |ui| {
                ui.with_layout(egui::Layout::bottom_up(egui::Align::Center), |ui| {
                    ui.add_sized(
                        Vec2::new(ui.available_width(), ui.available_height() * 0.5),
                        BoardHalf::new(HalfType::Player, &self.sizes),
                    );
                    ui.separator();
                    ui.add_sized(
                        Vec2::new(ui.available_width(), ui.available_height()),
                        BoardHalf::new(HalfType::Opponent, &self.sizes),
                    );
                });
            });
    }
}
