use crate::widgets::{BoardHalf, HalfType};
use crate::{util, widgets};
use eframe::emath::{Pos2, Vec2};
use egui::epaint::MarginF32;
use egui::{
    Align, Button, Color32, Frame, Layout, Modal, Popup, Rect, RichText, ScrollArea, Stroke,
    UiKind, ViewportCommand,
};
use professor_core::CardDB;
use std::iter::repeat_n;
use std::sync::Arc;

/// Essentially acts as a cache for computed sizes to avoid recalculating sizes every frame
#[derive(Default)]
pub struct Sizes {
    pub window_size: Vec2,
    pub card_size: Vec2,
    pub card_corner: f32,
    pub card_size_mag: Vec2,
    pub card_corner_mag: f32,
    pub space_xs: Vec2,
    pub space_sm: Vec2,
    pub space_md: Vec2,
    pub side_x: f32,
    pub central_x: f32,
    pub between_space: f32,
    pub discard_modal_width: f32,
}

#[derive(Default)]
struct MulliganModalSizes {
    cards_per_row: u8,
    modal_width: f32,
}

// Game window state
pub struct GameWindow {
    sized: bool,
    sizes: Sizes,
    mulligans: (bool, Option<Vec<Vec<u8>>>, MulliganModalSizes), // init, mulligans, sizing
    card_db: Arc<CardDB>,
}

impl GameWindow {
    pub fn new(card_db: Arc<CardDB>) -> Self {
        Self {
            sized: false,
            sizes: Default::default(),
            mulligans: (false, None, Default::default()),
            card_db,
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
            let card_size = util::size_to_ratio(
                Vec2::new(desired_width, desired_height),
                Vec2::new(245.0, 342.0),
            );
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
            let card_corner_ratio_w = 3.0 / 63.5;
            let card_corner = card_size.x * card_corner_ratio_w;
            let card_corner_mag = card_size_mag.x * card_corner_ratio_w;
            let sizes = Sizes {
                window_size,
                card_size,
                card_corner,
                card_size_mag,
                card_corner_mag,
                space_xs: Vec2::new(card_size.x / 18.0, card_size.y / 24.0),
                space_sm: Vec2::new(card_size.x / 12.0, card_size.y / 16.0),
                space_md: Vec2::new(card_size.x / 6.0, card_size.y / 8.0),
                side_x: window_size.x * 0.25,
                central_x: window_size.x * 0.5,
                between_space: card_size.y / 2.0,
                discard_modal_width: window_size.x * 0.75,
            };
            self.sizes = sizes;
            // Calculate mulligan modal sizings
            let old_size = &self.mulligans.2;
            let max_width = window_size.x * 0.6;

            let mut cards_per_row: u8 = old_size.cards_per_row;
            let mut modal_width = cards_per_row as f32 * self.sizes.card_size_mag.x
                + ((cards_per_row as f32 - 1.0) * self.sizes.space_sm.x)
                + (2.0 * self.sizes.space_sm.x);

            let card_with_space = card_size_mag.x + self.sizes.space_sm.x;
            // Grow to max
            while modal_width + card_with_space < max_width && cards_per_row < u8::MAX {
                cards_per_row += 1;
                modal_width += card_with_space;
            }
            // Shrink if needed
            while modal_width > max_width && cards_per_row > 1 {
                cards_per_row -= 1;
                modal_width -= card_size_mag.x + self.sizes.space_sm.x;
            }
            self.mulligans.2 = MulliganModalSizes {
                cards_per_row,
                modal_width,
            };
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

                    let debug_text = RichText::new("⚠").color(ctx.style().visuals.warn_fg_color);

                    let button = Button::new(debug_text).min_size(debug_size);

                    let button_res = ui.place(button_rect, button);
                    Popup::menu(&button_res).show(|ui| {
                        if ui.add(Button::new("Show Mulligan")).clicked() {
                            // Activate mulligan modal
                            let mulligan_count: usize = 4;

                            let mulligan = vec![0, 1, 2, 3, 4, 5, 6];
                            let mulligans = repeat_n(mulligan, mulligan_count).collect::<Vec<_>>();
                            self.mulligans.0 = true;
                            self.mulligans.1 = Some(mulligans);
                        }
                    });
                }
            });

        if let Some(mulligans) = &self.mulligans.1 {
            // Show mulligan modal
            let sizing = &self.mulligans.2;

            let modal = Modal::new("mulligan_modal".into())
                .frame(Frame::popup(&style).inner_margin(MarginF32::from(self.sizes.space_sm)))
                .show(ctx, |ui| {
                    ui.allocate_ui_with_layout(
                        Vec2::new(sizing.modal_width, window_size.y),
                        Layout::top_down(Align::Center),
                        |ui| {
                            ui.heading("Opponent Mulligans");
                            ui.add_space(self.sizes.space_xs.y);
                            ui.separator();
                            ui.add_space(self.sizes.space_xs.y);
                            let mut scroll_area = ScrollArea::vertical()
                                .min_scrolled_height(ui.available_height() * 0.8)
                                .max_height(ui.available_height() * 0.8);
                            if self.mulligans.0 {
                                scroll_area = scroll_area.vertical_scroll_offset(0.0);
                                self.mulligans.0 = false;
                            }
                            let scroll_area = scroll_area.show(ui, |ui| {
                                for (i, mulligan) in mulligans.iter().enumerate() {
                                    Frame::new()
                                        .stroke(Stroke::new(1.0, Color32::WHITE))
                                        .inner_margin(MarginF32::from(self.sizes.space_sm))
                                        .corner_radius(self.sizes.card_corner_mag)
                                        // .shadow(style.visuals.popup_shadow)
                                        .show(ui, |ui| {
                                            ui.heading(format!("Mulligan {}", i + 1));
                                            ui.add_space(self.sizes.space_sm.y);
                                            ui.separator();
                                            ui.add_space(self.sizes.space_sm.y);
                                            let chunks =
                                                mulligan.chunks(sizing.cards_per_row as usize);
                                            let chunks_len = chunks.len();
                                            for (j, chunk) in chunks.enumerate() {
                                                ui.with_layout(
                                                    Layout::left_to_right(Align::TOP),
                                                    |ui| {
                                                        for (k, _card) in chunk.iter().enumerate() {
                                                            ui.add(
                                                                widgets::Card::TEST_FRONT
                                                                    .size(self.sizes.card_size_mag),
                                                            );
                                                            if k != chunk.len() - 1 {
                                                                ui.add_space(self.sizes.space_sm.x);
                                                            }
                                                        }
                                                    },
                                                );
                                                if j != chunks_len - 1 {
                                                    ui.add_space(self.sizes.space_sm.y);
                                                }
                                            }
                                        });
                                    if i != mulligans.len() - 1 {
                                        ui.add_space(self.sizes.space_sm.y);
                                        ui.separator();
                                        ui.add_space(self.sizes.space_sm.y);
                                    }
                                }
                            });
                            ui.add_space(self.sizes.space_xs.y);
                            ui.separator();
                            ui.add_space(self.sizes.space_xs.y);
                            let done_button = Button::new("Done").min_size(Vec2::new(
                                scroll_area.content_size.x,
                                ui.available_height() * 0.10,
                            ));
                            let done_button = ui.add(done_button);
                            if done_button.clicked() {
                                ui.close_kind(UiKind::Modal);
                            }
                        },
                    );
                });
            if modal.should_close() {
                self.mulligans.0 = false;
                self.mulligans.1 = None;
            }
        }
    }
}
