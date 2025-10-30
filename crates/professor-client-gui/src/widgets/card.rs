use egui::{CornerRadius, ImageSource, Response, Stroke, Ui, Vec2};

#[derive(Clone, Default)]
pub struct Card<'a> {
    rotation: f32,
    size: Option<Vec2>,
    stroke: Stroke,
    source: Option<ImageSource<'a>>,
    corner_radius: CornerRadius,
}

pub const BACK_IMG: ImageSource = egui::include_image!("../../assets/back.png");

impl<'a> Card<'a> {
    pub const BACK: Self = Self {
        source: Some(BACK_IMG),
        ..Card::EMPTY
    };

    pub const EMPTY: Self = Self {
        rotation: 0.0,
        size: None,
        stroke: Stroke::NONE,
        source: None,
        corner_radius: CornerRadius::ZERO,
    };

    pub fn new() -> Self {
        Self::EMPTY
    }

    pub fn rotation(mut self, rotation: f32) -> Self {
        self.rotation = rotation;
        self
    }

    pub fn size(mut self, size: impl Into<Vec2>) -> Self {
        self.size = Some(size.into());
        self
    }

    pub fn stroke(mut self, stroke: Stroke) -> Self {
        self.stroke = stroke;
        self
    }

    pub fn source(mut self, source: impl Into<ImageSource<'a>>) -> Self {
        self.source = Some(source.into());
        self
    }

    pub fn corner_radius(mut self, corner_radius: impl Into<CornerRadius>) -> Self {
        self.corner_radius = corner_radius.into();
        self
    }
}

impl egui::Widget for Card<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let frame = egui::Frame::new()
            .corner_radius(self.corner_radius)
            .stroke(self.stroke);
        let size = self.size.unwrap_or(ui.available_size());
        frame
            .show(ui, |ui| {
                if let Some(source) = self.source {
                    ui.add_sized(
                        size,
                        egui::Image::new(source)
                            .shrink_to_fit()
                            .maintain_aspect_ratio(true)
                            .rotate(self.rotation, Vec2::splat(0.5)),
                    );
                } else {
                    ui.set_min_size(size);
                }
            })
            .response
    }
}
