use egui::{Response, Ui, Vec2};

pub struct Card {
    rotation: f32,
    size: Option<Vec2>,
    highlight: bool,
}

impl Card {
    pub fn new() -> Self {
        Self {
            rotation: 0.0,
            size: None,
            highlight: false,
        }
    }

    pub fn rotation(mut self, rotation: f32) -> Self {
        self.rotation = rotation;
        self
    }

    pub fn size(mut self, size: impl Into<Vec2>) -> Self {
        self.size = Some(size.into());
        self
    }

    pub fn highlight(mut self, highlight: bool) -> Self {
        self.highlight = highlight;
        self
    }
}

impl egui::Widget for Card {
    fn ui(self, ui: &mut Ui) -> Response {
        let size = self.size.unwrap_or({
            let window_size = ui.ctx().viewport_rect().size();
            egui::Vec2::new(window_size.x / 18.0, window_size.y / 8.0)
        });
        let mut frame = egui::Frame::new();
        if self.highlight {
            frame = frame.stroke(egui::Stroke::new(1.0, egui::Color32::WHITE));
        }
        frame
            .show(ui, |ui| {
                ui.add_sized(
                    size,
                    egui::Image::new(egui::include_image!("../../assets/back.png"))
                        .shrink_to_fit()
                        .maintain_aspect_ratio(true)
                        .rotate(self.rotation, Vec2::splat(0.5)),
                );
            })
            .response
    }
}
