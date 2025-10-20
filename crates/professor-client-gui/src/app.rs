use crate::{GameWindow, SetupWindow};
use egui::{Margin, Vec2};

pub enum AppWindow {
    Setup(SetupWindow),
    _Game(GameWindow),
}
impl AppWindow {
    pub fn update(&mut self, ctx: &egui::Context) {
        match self {
            AppWindow::Setup(setup_window) => setup_window.update(ctx),
            AppWindow::_Game(game_window) => game_window.update(ctx),
        }
    }
}

pub struct App {
    window: AppWindow,
}

impl App {
    const STORAGE_KEY: &'static str = "app";

    /// Called once before the first frame.
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        // This is also where you can customize the look and feel of egui using
        // `cc.egui_ctx.set_visuals` and `cc.egui_ctx.set_fonts`.
        cc.egui_ctx.all_styles_mut(|style| {
            style.spacing.item_spacing = Vec2::ZERO;
            style.spacing.window_margin = Margin::ZERO;
            style.always_scroll_the_only_direction = true; // allows horizontal scroll without Shift key
        });

        egui_extras::install_image_loaders(&cc.egui_ctx);

        // Load previous app state (if any).
        // Note that you must enable the `persistence` feature for this to work.
        let setup_window = if let Some(storage) = cc.storage
            && let Some(Some(setup_window)) =
                eframe::get_value::<Option<SetupWindow>>(storage, Self::STORAGE_KEY)
        {
            setup_window
        } else {
            SetupWindow::default()
        };
        Self {
            window: AppWindow::Setup(setup_window),
        }
    }
}

impl eframe::App for App {
    /// Called each time the UI needs repainting, which may be many times per second
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.window.update(ctx);
    }

    /// Called by the framework to save state before shutdown.
    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        if let AppWindow::Setup(setup_window) = &mut self.window {
            eframe::set_value(storage, Self::STORAGE_KEY, &Some(setup_window));
        } else {
            eframe::set_value(storage, Self::STORAGE_KEY, &None::<SetupWindow>);
        }
    }
}
