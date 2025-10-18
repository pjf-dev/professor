use egui::epaint::MarginF32;
use egui::panel::Side;
use egui::{Response, Ui, Vec2, Widget};
use std::f32::consts::PI;
use std::sync::Arc;

pub enum HalfType {
    Player,
    Opponent,
}
impl HalfType {
    fn id_prefix(&self) -> &'static str {
        match self {
            HalfType::Player => "player",
            HalfType::Opponent => "opponent",
        }
    }
}

pub struct BoardHalf {
    half: HalfType,
}

impl BoardHalf {
    pub fn new(half_type: HalfType) -> Self {
        Self { half: half_type }
    }
}

impl Widget for BoardHalf {
    fn ui(self, ui: &mut Ui) -> Response {
        let size = ui.available_size();
        let style = Arc::clone(ui.style());

        let side_x = size.x * 0.25;

        let (prize_side, deck_side, rotation) = match self.half {
            HalfType::Player => (Side::Left, Side::Right, 0.0),
            HalfType::Opponent => (Side::Right, Side::Left, PI),
        };

        egui::Frame::new()
            .show(ui, |ui| {
                // Prize Cards
                egui::SidePanel::new(prize_side, format!("{}_prize", self.half.id_prefix()))
                    .resizable(false)
                    .exact_width(side_x)
                    .show_separator_line(true)
                    .frame(egui::Frame::new().fill(style.visuals.window_fill))
                    .show_inside(ui, |ui| {
                        ui.vertical(|ui| {
                            ui.add_space(size.y / 24.0);
                            ui.horizontal_top(|ui| {
                                ui.add_space(side_x * (3.5 / 18.0));
                                egui::Frame::new()
                                    .stroke(egui::Stroke::new(1.0, egui::Color32::WHITE))
                                    .inner_margin(MarginF32::symmetric(
                                        side_x / 18.0,
                                        size.y / 24.0,
                                    ))
                                    .show(ui, |ui| {
                                        egui::Grid::new(format!(
                                            "{}_prize_grid",
                                            self.half.id_prefix()
                                        ))
                                        .spacing(Vec2::new(side_x / 18.0, size.y / 24.0))
                                        .show(ui, |ui| {
                                            ui.add(crate::widgets::Card::new().rotation(rotation));
                                            ui.add(crate::widgets::Card::new().rotation(rotation));
                                            ui.end_row();
                                            ui.add(crate::widgets::Card::new().rotation(rotation));
                                            ui.add(crate::widgets::Card::new().rotation(rotation));
                                            ui.end_row();
                                            ui.add(crate::widgets::Card::new().rotation(rotation));
                                            ui.add(crate::widgets::Card::new().rotation(rotation));
                                            ui.end_row();
                                        });
                                    });
                            });
                        });
                    });
                // Deck + Discard
                egui::SidePanel::new(deck_side, format!("{}_deck", self.half.id_prefix()))
                    .resizable(false)
                    .exact_width(side_x)
                    .show_separator_line(true)
                    .frame(egui::Frame::new().fill(style.visuals.window_fill))
                    .show_inside(ui, |ui| {
                        ui.vertical(|ui| {
                            ui.add_space(size.y / 24.0);
                            ui.horizontal_top(|ui| {
                                ui.add_space(side_x * (5.0 / 18.0));
                                egui::Frame::new()
                                    .stroke(egui::Stroke::new(1.0, egui::Color32::WHITE))
                                    .inner_margin(MarginF32::symmetric(
                                        side_x / 18.0,
                                        size.y / 24.0,
                                    ))
                                    .show(ui, |ui| {
                                        ui.vertical(|ui| {
                                            // Deck
                                            egui::Grid::new(format!(
                                                "{}_deck_grid",
                                                self.half.id_prefix()
                                            ))
                                            .spacing(Vec2::new(0.0, size.y / 6.0))
                                            .show(
                                                ui,
                                                |ui| {
                                                    egui::Frame::new()
                                                        .stroke(egui::Stroke::new(
                                                            1.0,
                                                            egui::Color32::WHITE,
                                                        ))
                                                        .inner_margin(MarginF32::symmetric(
                                                            side_x / 18.0,
                                                            size.y / 24.0,
                                                        ))
                                                        .show(ui, |ui| {
                                                            ui.add(
                                                                crate::widgets::Card::new()
                                                                    .rotation(rotation),
                                                            );
                                                        });
                                                    ui.end_row();
                                                    egui::Frame::new()
                                                        .stroke(egui::Stroke::new(
                                                            1.0,
                                                            egui::Color32::WHITE,
                                                        ))
                                                        .inner_margin(MarginF32::symmetric(
                                                            side_x / 18.0,
                                                            size.y / 24.0,
                                                        ))
                                                        .show(ui, |ui| {
                                                            ui.add(
                                                                crate::widgets::Card::new()
                                                                    .rotation(rotation),
                                                            );
                                                        });
                                                },
                                            );
                                        });
                                    });
                            });
                        });
                    });
                // Active, Bench, Hand
                egui::CentralPanel::default()
                    .frame(egui::Frame::new().fill(style.visuals.window_fill))
                    .show_inside(ui, |_ui| {});
            })
            .response
    }
}
