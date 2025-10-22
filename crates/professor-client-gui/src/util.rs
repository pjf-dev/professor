use egui::Vec2;

pub fn size_to_ratio(desired: Vec2, ratio: Vec2) -> Vec2 {
    let calc_width = desired.y * (ratio.x / ratio.y);
    if calc_width > desired.x {
        let calc_height = desired.x * (ratio.y / ratio.x);
        Vec2::new(desired.x, calc_height)
    } else {
        Vec2::new(calc_width, desired.y)
    }
}
