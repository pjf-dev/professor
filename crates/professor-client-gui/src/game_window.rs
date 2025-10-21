use crate::util;
use crate::widgets::{BoardHalf, HalfType};
use eframe::emath::{Pos2, Vec2};
use egui::{Button, Popup, Rect, RichText, ViewportCommand};

#[derive(Default)]
pub struct Sizes {
    pub window_size: Vec2,
    pub card_size: Vec2,
    pub card_size_mag: Vec2,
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
            // println!("{window_size:?}");
            // Reclac sizes
            // let card_ratio: f32 = 245.0 / 342.0;
            let height_div: f32 = 7.0;
            let width_div: f32 = 15.5;
            let desired_height = window_size.y / height_div;
            let desired_width = window_size.x / width_div;
            // let calc_width = (245.0 / 342.0) * desired_height;
            let card_size = util::size_to_ratio(Vec2::new(desired_width, desired_height), Vec2::new(245.0, 342.0));
            let card_size_mag =
                if card_size.x >= (1920.0 / width_div) && card_size.y >= (1280.0 / height_div) {
                    card_size * 2.0
                } else {
                    let mag: f32 = if card_size.y < desired_height {
                        //{{123.87096774,2.0},{82.580645,2.5},{41.290322580,5}}
                        0.000586548 * (card_size.x * card_size.x) - 0.133203 * card_size.x + 9.5
                    } else {
                        //{{182.857143,2.0},{121.904762,2.5},{60.952381,5}}
                        //0.000269165 x^2 - 0.0902344 x + 9.5
                        0.000269165 * (card_size.y * card_size.y) - 0.0902344 * card_size.y + 9.5
                    };
                    card_size * mag
                };
            let sizes = Sizes {
                window_size,
                card_size,
                card_size_mag,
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

                // Debug Menu
                #[cfg(debug_assertions)]
                {
                    let debug_ratio = Vec2::new(1.0, 1.0);
                    let debug_size = util::size_to_ratio(self.sizes.space_md, debug_ratio);
                    let debug_space = util::size_to_ratio(self.sizes.space_md, debug_ratio);
                    let bottom_right = ctx.input(|i| i.content_rect().max);
                    let debug_pos = Pos2::new(
                        bottom_right.x - (debug_size.x + debug_space.x),
                        bottom_right.y - (debug_size.y + debug_space.y),
                    );
                    let button_rect = Rect::from_min_size(debug_pos, debug_size);

                    let debug_text = RichText::new("⚠")
                        .color(ctx.style().visuals.warn_fg_color);

                    let button = Button::new(debug_text)
                        .min_size(debug_size);

                    let button_res = ui.place(
                        button_rect,
                        button
                    );
                    Popup::menu(&button_res).show(|ui| {
                        if ui.add(egui::Button::new("Show Mulligan")).clicked() {
                            // TODO
                        }
                    });
                }
            });
    }
}
