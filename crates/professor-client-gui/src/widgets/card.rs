use egui::{Response, Ui, Vec2};

pub struct Card {
    rotation: f32,
    _tmp: (),
}

impl Card {
    pub fn new() -> Self {
        Self {
            rotation: 0.0,
            _tmp: (),
        }
    }

    pub fn rotation(mut self, rotation: f32) -> Self {
        self.rotation = rotation;
        self
    }
}

impl egui::Widget for Card {
    fn ui(self, ui: &mut Ui) -> Response {
        let window_size = ui.ctx().viewport_rect().size();
        ui.allocate_ui(
            egui::Vec2::new(window_size.x / 18.0, window_size.y / 8.0),
            |ui| {
                egui::Frame::new()
                    .stroke(egui::Stroke::new(1.0, egui::Color32::WHITE))
                    .show(ui, |ui| {
                        ui.add(
                            egui::Image::new(egui::include_image!(
                                "../../assets/223_hires_testing.png"
                            ))
                            .shrink_to_fit()
                            .maintain_aspect_ratio(true)
                            .rotate(self.rotation, Vec2::splat(0.5)),
                        );
                    });
            },
        )
        .response
    }
}
