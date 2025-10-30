use egui::{
    Align2, Color32, FontId, Rect, Response, Sense, Stroke, StrokeKind, Ui, Vec2, Widget, pos2,
};

const DEFAULT_WINDOW_WIDTH: f32 = 60.0;
const NUMBER_SPACING: f32 = 40.0;
const CORNER_RADIUS: f32 = 4.0;
const GRADIENT_WIDTH: f32 = 20.0;
const GRADIENT_ALPHA: u8 = 20;
const DISPLAY_RANGE: u8 = 2;

pub struct NumberPicker {
    value: u8,
    range: std::ops::RangeInclusive<u8>,
    window_width: f32,
}

impl NumberPicker {
    pub fn new(value: u8, range: std::ops::RangeInclusive<u8>) -> Self {
        Self {
            value: value.clamp(*range.start(), *range.end()),
            range,
            window_width: DEFAULT_WINDOW_WIDTH,
        }
    }

    pub fn _window_width(mut self, width: f32) -> Self {
        self.window_width = width;
        self
    }

    fn update_state(&self, ui: &mut Ui, response_id: egui::Id, value: u8, drag_accum: f32) {
        ui.data_mut(|d| {
            *d.get_temp_mut_or_insert_with(response_id, || self.value) = value;
            let accum_id = response_id.with("drag_accum");
            *d.get_temp_mut_or_insert_with(accum_id, || 0.0) = drag_accum;
        });
    }

    fn handle_click(
        &self,
        response: &mut Response,
        ui: &mut Ui,
        window_rect: Rect,
        value: &mut u8,
        drag_accum: &mut f32,
    ) {
        if !response.clicked() || response.dragged() {
            return;
        }

        let Some(click_pos) = response.interact_pointer_pos() else {
            return;
        };

        let min = *self.range.start();
        let max = *self.range.end();

        if click_pos.x < window_rect.min.x && *value > min {
            *value -= 1;
            *drag_accum = *value as f32;
            self.update_state(ui, response.id, *value, *drag_accum);
            response.mark_changed();
        } else if click_pos.x > window_rect.max.x && *value < max {
            *value += 1;
            *drag_accum = *value as f32;
            self.update_state(ui, response.id, *value, *drag_accum);
            response.mark_changed();
        }
    }

    fn handle_drag(
        &self,
        response: &mut Response,
        ui: &mut Ui,
        rect: Rect,
        value: &mut u8,
        drag_accum: &mut f32,
    ) {
        if !response.dragged() {
            *drag_accum = *value as f32;
            self.update_state(ui, response.id, *value, *drag_accum);
            return;
        }

        let min = *self.range.start();
        let max = *self.range.end();
        let range_size = (max - min) as f32;

        let delta = response.drag_delta().x;
        let sensitivity = range_size / (rect.width() - self.window_width);
        *drag_accum = (*drag_accum - delta * sensitivity).clamp(min as f32, max as f32);

        let snapped_value = drag_accum.round() as u8;
        if snapped_value != *value {
            *value = snapped_value;
            response.mark_changed();
        }

        self.update_state(ui, response.id, *value, *drag_accum);
    }

    fn handle_scroll(
        &self,
        response: &mut Response,
        ui: &mut Ui,
        value: &mut u8,
        drag_accum: &mut f32,
    ) {
        let scroll_delta = ui.input(|i| i.raw_scroll_delta.y);
        if scroll_delta == 0.0 || !response.hovered() {
            return;
        }

        let min = *self.range.start();
        let max = *self.range.end();
        let delta = -scroll_delta.signum() as i16;
        let new_value = (*value as i16 + delta).clamp(min as i16, max as i16) as u8;

        if new_value != *value {
            *value = new_value;
            *drag_accum = new_value as f32;
            self.update_state(ui, response.id, *value, *drag_accum);
            response.mark_changed();
        }
    }

    fn draw_background(&self, ui: &Ui, rect: Rect, value: u8) {
        ui.painter()
            .rect_filled(rect, CORNER_RADIUS, ui.visuals().extreme_bg_color);

        let min = *self.range.start();
        let max = *self.range.end();

        if value > min {
            let left_gradient =
                Rect::from_min_max(rect.min, pos2(rect.min.x + GRADIENT_WIDTH, rect.max.y));
            ui.painter().rect_filled(
                left_gradient,
                CORNER_RADIUS,
                Color32::from_black_alpha(GRADIENT_ALPHA),
            );
        }

        if value < max {
            let right_gradient =
                Rect::from_min_max(pos2(rect.max.x - GRADIENT_WIDTH, rect.min.y), rect.max);
            ui.painter().rect_filled(
                right_gradient,
                CORNER_RADIUS,
                Color32::from_black_alpha(GRADIENT_ALPHA),
            );
        }
    }

    fn draw_numbers(
        &self,
        ui: &Ui,
        window_rect: Rect,
        rect: Rect,
        value: u8,
        smooth_value: f32,
        visuals: &egui::style::WidgetVisuals,
    ) {
        let min = *self.range.start();
        let value_offset = (smooth_value - min as f32) * NUMBER_SPACING;

        let start = value.saturating_sub(DISPLAY_RANGE).max(min);
        let end = value.saturating_add(DISPLAY_RANGE).min(*self.range.end());

        for i in start..=end {
            let number_pos = (i - min) as f32 * NUMBER_SPACING;
            let x = window_rect.center().x + (number_pos - value_offset);

            let (font_size, alpha) = if i == value {
                (24.0, 1.0)
            } else {
                let steps_away = (i as i16 - value as i16).abs();
                match steps_away {
                    1 => (20.0, 0.6),
                    2 => (18.0, 0.3),
                    _ => (16.0, 0.15),
                }
            };

            let color = Color32::from_rgba_premultiplied(
                visuals.text_color().r(),
                visuals.text_color().g(),
                visuals.text_color().b(),
                (alpha * 255.0) as u8,
            );

            ui.painter().text(
                pos2(x, rect.center().y),
                Align2::CENTER_CENTER,
                i.to_string(),
                FontId::proportional(font_size),
                color,
            );
        }
    }

    fn draw_window_frame(&self, ui: &Ui, window_rect: Rect, visuals: &egui::style::WidgetVisuals) {
        ui.painter().rect_stroke(
            window_rect,
            CORNER_RADIUS,
            Stroke::new(2.0, visuals.fg_stroke.color),
            StrokeKind::Middle,
        );
    }
}

impl Widget for NumberPicker {
    fn ui(self, ui: &mut Ui) -> Response {
        let desired_size = Vec2::new(ui.available_width().min(300.0), 40.0);
        let (rect, mut response) = ui.allocate_exact_size(desired_size, Sense::click_and_drag());

        let window_rect =
            Rect::from_center_size(rect.center(), Vec2::new(self.window_width, rect.height()));

        let (mut value, mut drag_accum) = ui.data_mut(|d| {
            let val = *d.get_temp_mut_or_insert_with(response.id, || self.value);
            let accum_id = response.id.with("drag_accum");
            let accum = *d.get_temp_mut_or_insert_with(accum_id, || self.value as f32);
            (val, accum)
        });

        self.handle_click(&mut response, ui, window_rect, &mut value, &mut drag_accum);
        self.handle_drag(&mut response, ui, rect, &mut value, &mut drag_accum);
        self.handle_scroll(&mut response, ui, &mut value, &mut drag_accum);

        if ui.is_rect_visible(rect) {
            let visuals = ui.style().interact(&response);
            self.draw_background(ui, rect, value);
            self.draw_numbers(ui, window_rect, rect, value, drag_accum, visuals);
            self.draw_window_frame(ui, window_rect, visuals);
        }

        response
    }
}

pub fn number_picker(value: &mut u8, range: std::ops::RangeInclusive<u8>) -> impl Widget + '_ {
    move |ui: &mut Ui| {
        let picker = NumberPicker::new(*value, range.clone());
        let response = ui.add(picker);

        if response.changed() {
            *value = ui.data(|d| d.get_temp::<u8>(response.id).unwrap_or(*value));
        }

        response
    }
}
