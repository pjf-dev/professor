use egui::epaint::MarginF32;
use egui::panel::Side;
use egui::{Align, Direction, Layout, Pos2, Response, Ui, Vec2, Widget};
use std::cmp::PartialEq;
use std::f32::consts::PI;
use std::sync::Arc;

#[derive(Debug, Copy, Clone, PartialEq)]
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
        let central_x = size.x * 0.5;

        let (prize_side, deck_side, vertical_dir, bench_dir, rotation) = match self.half {
            HalfType::Player => (
                Side::Left,
                Side::Right,
                Direction::TopDown,
                Direction::TopDown,
                0.0,
            ),
            HalfType::Opponent => (
                Side::Right,
                Side::Left,
                Direction::BottomUp,
                Direction::LeftToRight,
                PI,
            ),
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
                        ui.horizontal_top(|ui| {
                            ui.add_space(side_x * (5.0 / 18.0));
                            ui.with_layout(Layout::top_down(Align::LEFT), |ui| {
                                ui.add_space(size.y / 24.0);
                                egui::Frame::new()
                                    .stroke(egui::Stroke::new(1.0, egui::Color32::WHITE))
                                    .inner_margin(MarginF32::symmetric(
                                        side_x / 18.0,
                                        size.y / 24.0,
                                    ))
                                    .show(ui, |ui| {
                                        // Deck
                                        egui::Grid::new(format!(
                                            "{}_deck_grid",
                                            self.half.id_prefix()
                                        ))
                                        .spacing(Vec2::new(0.0, size.y / 6.0))
                                        .show(ui, |ui| {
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
                                        });
                                    });
                            });
                        });
                    });
                // Active, Bench, Hand
                egui::CentralPanel::default()
                    .frame(egui::Frame::new().fill(style.visuals.window_fill))
                    .show_inside(ui, |ui| {
                        ui.with_layout(
                            Layout::from_main_dir_and_cross_align(vertical_dir, Align::Center),
                            |ui| {
                                let space_xs = size.y / 48.0;
                                let space_s = size.y / 24.0;

                                ui.add_space(space_xs);
                                // Active
                                egui::Frame::new()
                                    .stroke(egui::Stroke::new(1.0, egui::Color32::WHITE))
                                    .inner_margin(MarginF32::symmetric(side_x / 18.0, space_s))
                                    .show(ui, |ui| {
                                        ui.add(crate::widgets::Card::new().rotation(rotation));
                                    });
                                ui.add_space(space_xs);
                                // Bench
                                egui::Frame::new()
                                    .stroke(egui::Stroke::new(1.0, egui::Color32::WHITE))
                                    .inner_margin(MarginF32::symmetric(side_x / 18.0, space_s))
                                    .show(ui, |ui| {
                                        // Extra layout to make grid happy
                                        ui.with_layout(
                                            Layout::from_main_dir_and_cross_align(
                                                bench_dir,
                                                Align::Center,
                                            ),
                                            |ui| {
                                                egui::Grid::new(format!(
                                                    "{}_bench",
                                                    self.half.id_prefix()
                                                ))
                                                .spacing(Vec2::new(central_x / 36.0, space_s))
                                                .show(ui, |ui| {
                                                    let cards: Vec<u8> = vec![0, 1, 2, 3, 4];
                                                    let cards_iter: Box<dyn Iterator<Item = &u8>> =
                                                        match self.half {
                                                            HalfType::Player => {
                                                                Box::new(cards.iter())
                                                            }
                                                            HalfType::Opponent => {
                                                                Box::new(cards.iter().rev())
                                                            }
                                                        };
                                                    for _card in cards_iter {
                                                        ui.add(
                                                            crate::widgets::Card::new()
                                                                .rotation(rotation),
                                                        );
                                                    }
                                                });
                                            },
                                        );
                                    });
                                ui.add_space(space_xs);
                                // Hand
                                let window_size = ui.ctx().viewport_rect().size();
                                let card_size =
                                    egui::Vec2::new(window_size.x / 18.0, window_size.y / 8.0);
                                let cards: Vec<u8> = vec![0, 1, 2, 3, 4, 5, 6, 7, 8, 9];
                                let total_width = cards.len() as f32 * (card_size.x / 2.0);
                                let start_pos: Pos2 = Pos2::new(
                                    (ui.cursor().min.x + (central_x / 2.0))
                                        - (total_width / 2.0)
                                        - (card_size.x / 4.0),
                                    ui.cursor().min.y,
                                );
                                for card in cards.iter() {
                                    let pos = Pos2::new(
                                        start_pos.x + (*card as f32 * (card_size.x / 2.0)),
                                        start_pos.y,
                                    );
                                    egui::Area::new(
                                        format!("{}_hand_{}", self.half.id_prefix(), card).into(),
                                    )
                                    .fixed_pos(pos)
                                    .movable(false)
                                    .show(ui.ctx(), |ui| {
                                        ui.add(crate::widgets::Card::new().rotation(rotation));
                                    });
                                }
                            },
                        );
                    });
            })
            .response
    }
}
