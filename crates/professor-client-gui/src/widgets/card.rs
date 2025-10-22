use egui::{CornerRadius, Direction, ImageSource, Response, Ui, Vec2};

#[derive(Clone, Default)]
pub struct Card<'a> {
    rotation: f32,
    size: Option<Vec2>,
    highlight: bool,
    source: Option<ImageSource<'a>>,
    corner_radius: CornerRadius,
}

const BACK_IMG: ImageSource = egui::include_image!("../../assets/back.png");

impl<'a> Card<'a> {
    pub const BACK: Self = Self {
        rotation: 0.0,
        size: None,
        highlight: false,
        source: Some(BACK_IMG),
        corner_radius: CornerRadius::ZERO,
    };

    pub const TEST_FRONT: Self = Self {
        rotation: 0.0,
        size: None,
        highlight: false,
        source: Some(egui::include_image!("../../assets/223_hires_testing.png")),
        corner_radius: CornerRadius::ZERO,
    };

    pub const EMPTY: Self = Self {
        rotation: 0.0,
        size: None,
        highlight: false,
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

    pub fn highlight(mut self, highlight: bool) -> Self {
        self.highlight = highlight;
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
        let mut frame = egui::Frame::new().corner_radius(self.corner_radius);
        if self.highlight {
            frame = frame.stroke(egui::Stroke::new(1.0, egui::Color32::WHITE));
        }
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
                    match ui.layout().main_dir {
                        Direction::TopDown | Direction::BottomUp => {
                            ui.add_space(size.y);
                        }
                        Direction::LeftToRight | Direction::RightToLeft => {
                            ui.add_space(size.x);
                        }
                    }
                }
            })
            .response
    }
}
