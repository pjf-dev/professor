use egui::epaint::MarginF32;
use egui::{Response, Ui, Vec2, Widget};

pub struct BoardHalf {
    id_prefix: &'static str,
    rotation: f32,
}

impl BoardHalf {
    pub fn new(id_prefix: &'static str) -> Self {
        Self {
            id_prefix,
            rotation: 0.0,
        }
    }

    pub fn rotate(mut self, angle: f32) -> Self {
        self.rotation = angle;
        self
    }
}

impl Widget for BoardHalf {
    fn ui(self, ui: &mut Ui) -> Response {
        let size = ui.available_size();

        let side_x = size.x * 0.25;

        egui::Frame::new()
            .show(ui, |ui| {
                // Prize Cards
                egui::SidePanel::left(format!("{}_left", self.id_prefix))
                    .resizable(false)
                    .exact_width(side_x)
                    .show_separator_line(false)
                    .show_inside(ui, |ui| {
                        ui.with_layout(
                            egui::Layout::top_down(egui::Align::Center)
                                .with_cross_align(egui::Align::Center),
                            |ui| {
                                egui::Frame::new()
                                    .stroke(egui::Stroke::new(1.0, egui::Color32::WHITE))
                                    .inner_margin(MarginF32::symmetric(
                                        side_x / 24.0,
                                        size.y / 18.0,
                                    ))
                                    .show(ui, |ui| {
                                        egui::Grid::new(format!("{}_prize", self.id_prefix))
                                            .spacing(Vec2::new(side_x / 24.0, size.y / 18.0))
                                            .show(ui, |ui| {
                                                ui.add(
                                                    crate::widgets::Card::new()
                                                        .rotation(self.rotation),
                                                );
                                                ui.add(
                                                    crate::widgets::Card::new()
                                                        .rotation(self.rotation),
                                                );
                                                ui.end_row();
                                                ui.add(
                                                    crate::widgets::Card::new()
                                                        .rotation(self.rotation),
                                                );
                                                ui.add(
                                                    crate::widgets::Card::new()
                                                        .rotation(self.rotation),
                                                );
                                                ui.end_row();
                                                ui.add(
                                                    crate::widgets::Card::new()
                                                        .rotation(self.rotation),
                                                );
                                                ui.add(
                                                    crate::widgets::Card::new()
                                                        .rotation(self.rotation),
                                                );
                                            });
                                    });
                            },
                        );
                    });
                // Deck + Discard
                egui::SidePanel::right(format!("{}_right", self.id_prefix))
                    .resizable(false)
                    .exact_width(side_x)
                    .show_separator_line(false)
                    .show_inside(ui, |ui| {
                        ui.with_layout(
                            egui::Layout::top_down(egui::Align::Center)
                                .with_cross_align(egui::Align::Center),
                            |ui| {
                                egui::Frame::new()
                                    .stroke(egui::Stroke::new(1.0, egui::Color32::WHITE))
                                    .inner_margin(MarginF32::symmetric(
                                        side_x / 24.0,
                                        size.y / 18.0,
                                    ))
                                    .show(ui, |ui| {
                                        ui.with_layout(
                                            egui::Layout::top_down(egui::Align::Center),
                                            |ui| {
                                                // Deck
                                                egui::Frame::new()
                                                    .stroke(egui::Stroke::new(
                                                        1.0,
                                                        egui::Color32::WHITE,
                                                    ))
                                                    .inner_margin(MarginF32::symmetric(
                                                        side_x / 24.0,
                                                        size.y / 18.0,
                                                    ))
                                                    .show(ui, |ui| {
                                                        ui.add(
                                                            crate::widgets::Card::new()
                                                                .rotation(self.rotation),
                                                        );
                                                    });

                                                ui.add_space(size.y / 6.0);

                                                // Discard
                                                egui::Frame::new()
                                                    .stroke(egui::Stroke::new(
                                                        1.0,
                                                        egui::Color32::WHITE,
                                                    ))
                                                    .inner_margin(MarginF32::symmetric(
                                                        side_x / 24.0,
                                                        size.y / 18.0,
                                                    ))
                                                    .show(ui, |ui| {
                                                        ui.add(
                                                            crate::widgets::Card::new()
                                                                .rotation(self.rotation),
                                                        );
                                                    });
                                            },
                                        )
                                    });
                            },
                        );
                    });
                // Active, Bench, Hand
                egui::CentralPanel::default().show_inside(ui, |_ui| {});
            })
            .response
    }
}
