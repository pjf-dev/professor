use crate::human_agent::HumanPlayerAgent;
use crate::setup_window::SetupState;
use crate::{GameWindow, SetupWindow};
use egui::{Margin, Vec2, ViewportCommand};
use std::thread;

pub enum AppWindow {
    Setup(Box<SetupWindow>),
    Game(Box<GameWindow>),
}

pub struct App {
    window: AppWindow,
    secondary_game_window: Option<Box<GameWindow>>,
}

impl App {
    const STORAGE_KEY: &'static str = "app";

    /// Called once before the first frame.
    pub fn new(cc: &eframe::CreationContext<'_>) -> Result<Self, bitcode::Error> {
        cc.egui_ctx.all_styles_mut(|style| {
            style.spacing.item_spacing = Vec2::ZERO;
            style.spacing.window_margin = Margin::ZERO;
            style.always_scroll_the_only_direction = true; // allows horizontal scroll without Shift key
        });

        egui_extras::install_image_loaders(&cc.egui_ctx);

        let setup_window = load_setup_window(cc.storage, Self::STORAGE_KEY);

        Ok(Self {
            window: AppWindow::Setup(Box::new(setup_window)),
            secondary_game_window: None,
        })
    }
}

impl eframe::App for App {
    /// Called each time the UI needs repainting, which may be many times per second
    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        match &mut self.window {
            AppWindow::Setup(setup_window) => {
                if let Some(game) = setup_window.update(ctx) {
                    // Start game
                    let (p1_step_tx, p1_step_rx) = crossbeam_channel::bounded(0);
                    let (p1_choices_tx, p1_choices_rx) = crossbeam_channel::bounded(0);
                    let (p1_decision_tx, p1_decision_rx) = crossbeam_channel::bounded(0);
                    let p1_agent = HumanPlayerAgent::new(
                        p1_step_tx,
                        p1_choices_tx,
                        p1_decision_rx,
                        ctx.clone(),
                    );

                    let (p2_step_tx, p2_step_rx) = crossbeam_channel::bounded(0);
                    let (p2_choices_tx, p2_choices_rx) = crossbeam_channel::bounded(0);
                    let (p2_decision_tx, p2_decision_rx) = crossbeam_channel::bounded(0);
                    let p2_agent = HumanPlayerAgent::new(
                        p2_step_tx,
                        p2_choices_tx,
                        p2_decision_rx,
                        ctx.clone(),
                    );

                    // Thread will die when game ends or when either decision_txs are closed
                    thread::spawn(move || {
                        let rng = rand::rng();
                        let winner = game.run(p1_agent, p2_agent, rng);
                        println!("Game ended, winner: {:?}", winner);
                    });

                    // Save setup_window state
                    if let Some(storage) = frame.storage_mut() {
                        eframe::set_value(storage, Self::STORAGE_KEY, &Some(&setup_window.state));
                    }

                    let game_window = GameWindow::new(p1_step_rx, p1_choices_rx, p1_decision_tx);
                    let secondary_game_window =
                        GameWindow::new(p2_step_rx, p2_choices_rx, p2_decision_tx);
                    self.window = AppWindow::Game(Box::new(game_window));
                    self.secondary_game_window = Some(Box::new(secondary_game_window));
                }
            }
            AppWindow::Game(game_window) => game_window.update(ctx),
        }
        if self.secondary_game_window.is_some() {
            ctx.show_viewport_immediate(
                egui::ViewportId::from_hash_of("secondary_game_window"),
                egui::ViewportBuilder::default()
                    .with_visible(false) // prevents initial visual glitchyness
                    .with_title("PTCG Professor | Player 2")
                    .with_inner_size([760.0, 480.0])
                    .with_min_inner_size([760.0, 480.0]),
                |ctx, class| {
                    assert!(
                        class == egui::ViewportClass::Immediate,
                        "This egui backend doesn't support multiple viewports"
                    );

                    self.secondary_game_window.as_mut().unwrap().update(ctx);

                    if ctx.input(|i| i.viewport().close_requested()) {
                        self.secondary_game_window = None;
                    }
                },
            );
        }
        let is_game_window = matches!(self.window, AppWindow::Game(_));
        let cancel_close = ctx.input(|i| i.viewport().close_requested()) && is_game_window;
        let return_to_setup =
            cancel_close || (self.secondary_game_window.is_none() && is_game_window);
        if cancel_close {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
        }
        if return_to_setup {
            self.secondary_game_window = None;
            self.window = AppWindow::Setup(Box::new(load_setup_window(
                frame.storage(),
                Self::STORAGE_KEY,
            )));
        }
    }

    /// Called by the framework to save state before shutdown.
    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        if let AppWindow::Setup(setup_window) = &mut self.window {
            eframe::set_value(storage, Self::STORAGE_KEY, &Some(&setup_window.state));
        }
    }
}

fn load_setup_window(storage: Option<&dyn eframe::Storage>, storage_key: &str) -> SetupWindow {
    if let Some(storage) = storage
        && let Some(Some(setup_state)) =
            eframe::get_value::<Option<SetupState>>(storage, storage_key)
    {
        SetupWindow::new_with_state(setup_state)
    } else {
        SetupWindow::new()
    }
}
