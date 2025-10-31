use egui::{
    CornerRadius, ImageSource, Response, Stroke, StrokeKind, TextureFilter, TextureOptions, Ui,
    Vec2,
};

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
        Self::default()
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
        let size = self.size.unwrap_or(ui.available_size());

        ui.allocate_ui(size, |ui| {
            ui.set_min_size(size);
            let rect = ui.max_rect();
            ui.painter()
                .rect_stroke(rect, self.corner_radius, self.stroke, StrokeKind::Outside);
            if let Some(source) = self.source {
                let image = egui::Image::new(source)
                    .texture_options(
                        TextureOptions::NEAREST.with_mipmap_mode(Some(TextureFilter::Linear)),
                    )
                    .shrink_to_fit()
                    .maintain_aspect_ratio(true)
                    .rotate(self.rotation, Vec2::splat(0.5));
                ui.place(rect, image);
            }
        })
        .response
    }
}
