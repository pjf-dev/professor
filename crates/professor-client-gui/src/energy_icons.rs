use egui::{ImageSource, include_image};
use professor_core::types::EnergyType;

pub const COLORLESS: ImageSource = include_image!("../assets/energy_icons/colorless.png");
pub const DARK: ImageSource = include_image!("../assets/energy_icons/dark.png");
pub const DRAGON: ImageSource = include_image!("../assets/energy_icons/dragon.png");
pub const FAIRY: ImageSource = include_image!("../assets/energy_icons/fairy.png");
pub const FIGHTING: ImageSource = include_image!("../assets/energy_icons/fighting.png");
pub const FIRE: ImageSource = include_image!("../assets/energy_icons/fire.png");
pub const GRASS: ImageSource = include_image!("../assets/energy_icons/grass.png");
pub const LIGHTNING: ImageSource = include_image!("../assets/energy_icons/lightning.png");
pub const METAL: ImageSource = include_image!("../assets/energy_icons/metal.png");
pub const PSYCHIC: ImageSource = include_image!("../assets/energy_icons/psychic.png");
pub const WATER: ImageSource = include_image!("../assets/energy_icons/water.png");

pub const fn energy_icon(energy: &'_ EnergyType) -> ImageSource<'_> {
    match energy {
        EnergyType::Grass => GRASS,
        EnergyType::Fire => FIRE,
        EnergyType::Water => WATER,
        EnergyType::Lightning => LIGHTNING,
        EnergyType::Psychic => PSYCHIC,
        EnergyType::Fighting => FIGHTING,
        EnergyType::Darkness => DARK,
        EnergyType::Metal => METAL,
        EnergyType::Colorless => COLORLESS,
        EnergyType::Dragon => DRAGON,
    }
}
