use crate::GameWindow;
use eframe::emath::{Pos2, Vec2};
use egui::{Modal, RichText, UiKind, ViewportCommand};
use professor_core::{Card, CardDB, CardID};
use std::sync::Arc;

// Main window state
#[derive(serde::Deserialize, serde::Serialize, Default)]
#[serde(default)]
pub struct SetupState {
    p1_deck: String,
    p2_deck: String,
}

pub struct SetupWindow {
    sized: bool,
    card_db: Arc<CardDB>,
    pub(crate) state: SetupState,
    error_modal: (Option<String>, Option<String>),

    #[cfg(debug_assertions)]
    debug_game_window: Option<GameWindow>,
}

impl SetupWindow {
    pub fn new(card_db: Arc<CardDB>) -> Self {
        Self::new_with_state(card_db, SetupState::default())
    }

    pub fn new_with_state(card_db: Arc<CardDB>, state: SetupState) -> Self {
        Self {
            sized: false,
            card_db,
            state,
            error_modal: (None, None),
            #[cfg(debug_assertions)]
            debug_game_window: None,
        }
    }

    pub fn update(&mut self, ctx: &egui::Context) {
        if !self.sized {
            let monitor_size = ctx.input(|i| i.viewport().monitor_size.unwrap());
            // println!("monitor_size: {:?}", monitor_size);
            let target_window_w = monitor_size.x * 0.5;
            // let target_window_h = monitor_size.y * (5.0 / 9.0);
            let window_size = Vec2::new(target_window_w, target_window_w * (2.0 / 3.0));
            // println!("window_size: {:?}", window_size);
            ctx.send_viewport_cmd(ViewportCommand::InnerSize(window_size));
            ctx.send_viewport_cmd(ViewportCommand::MaxInnerSize(window_size));
            ctx.send_viewport_cmd(ViewportCommand::MinInnerSize(window_size));
            ctx.send_viewport_cmd(ViewportCommand::Resizable(false));
            // ctx.send_viewport_cmd(ViewportCommand::Visible(true));
            let pos = Pos2::new(
                (monitor_size.x - window_size.x) / 2.0, // Compute centered X position
                monitor_size.y * (1.0 / 6.0),
            );
            ctx.send_viewport_cmd(ViewportCommand::OuterPosition(pos));
            self.sized = true;
        }

        let window_size = ctx.viewport_rect().size();

        // Calculate some standard sizes early
        let side_size = window_size.x * 0.25;

        let y_xxs = window_size.y * (1.0 / 60.0);
        let y_sm = window_size.y * (1.0 / 15.0);
        let y_md = window_size.y * (2.0 / 15.0);

        let text_sm = window_size.y * (0.7 / 15.0);
        let text_md = window_size.y * (1.5 / 15.0);

        let deck_x = window_size.x * (17.0 / 96.0);
        let deck_y = window_size.y * (2.0 / 5.0);

        let style = ctx.style();

        // Left panel | P2 Deck
        egui::SidePanel::left("left_panel")
            .exact_width(side_size)
            .resizable(false)
            .show_separator_line(false)
            .frame(egui::Frame::new().fill(style.visuals.window_fill))
            .show(ctx, |ui| {
                #[cfg(debug_assertions)]
                {
                    ui.add(
                        egui::Label::new(
                            RichText::new("⚠ Debug build ⚠")
                                .small()
                                .color(ui.visuals().warn_fg_color),
                        )
                        .sense(egui::Sense::click()),
                    )
                    .context_menu(|ui| {
                        if ui.add(egui::Button::new("Open Game Window")).clicked() {
                            self.debug_game_window =
                                Some(GameWindow::new(Arc::clone(&self.card_db)));
                        }
                    });
                }

                ui.with_layout(egui::Layout::bottom_up(egui::Align::Center), |ui| {
                    // egui::warn_if_debug_build(ui);
                    ui.add_space(y_sm);
                    ui.add_sized(
                        Vec2::new(deck_x, deck_y),
                        egui::TextEdit::multiline(&mut self.state.p1_deck),
                    );
                    ui.add_space(y_xxs);
                    ui.add(egui::Label::new(
                        egui::RichText::new("Player 1 Deck").size(text_sm),
                    ));
                });
            });

        // Right panel | P2 Deck
        egui::SidePanel::right("right_panel")
            .exact_width(window_size.x * 0.25)
            .resizable(false)
            .show_separator_line(false)
            .frame(egui::Frame::new().fill(style.visuals.window_fill))
            .show(ctx, |ui| {
                ui.with_layout(egui::Layout::bottom_up(egui::Align::Center), |ui| {
                    ui.add_space(y_sm);
                    ui.add_sized(
                        Vec2::new(deck_x, deck_y),
                        egui::TextEdit::multiline(&mut self.state.p2_deck),
                    );
                    ui.add_space(y_xxs);
                    ui.add(egui::Label::new(
                        egui::RichText::new("Player 2 Deck").size(text_sm),
                    ));
                });
            });

        // Central Section
        egui::CentralPanel::default()
            // .frame((egui::Frame::default().inner_margin(0.0)))
            .show(ctx, |ui| {
                ui.with_layout(egui::Layout::top_down(egui::Align::Center), |ui| {
                    ui.add_space(y_md);
                    ui.add_sized(
                        Vec2::new(window_size.x / 2.0, y_md),
                        egui::Label::new(egui::RichText::new("PTCG Professor").size(text_md)),
                    );

                    ui.add_space(window_size.y * (8.0 / 15.0));

                    let play_res = ui.add_sized(
                        Vec2::new(window_size.x / 6.0, y_sm),
                        egui::Button::new(egui::RichText::new("Play").size(text_sm)),
                    );

                    if play_res.clicked() {
                        let p1_deck = parse_deck(&self.state.p1_deck, &self.card_db);
                        let p2_deck = parse_deck(&self.state.p2_deck, &self.card_db);

                        if let Ok(p1_deck) = p1_deck
                            && let Ok(p2_deck) = p2_deck
                        {
                            // Start game | TODO
                        } else {
                            self.error_modal = (p1_deck.err(), p2_deck.err());
                        }
                    }
                });
            });

        // Render error modal if necessary
        if self.error_modal.0.is_some() || self.error_modal.1.is_some() {
            let modal = Modal::new("error_modal".into()).show(ctx, |ui| {
                ui.heading("Error");
                ui.separator();
                if let Some(p1_error) = &self.error_modal.0 {
                    ui.label(egui::RichText::new("Player 1 Deck: ").small().strong());
                    ui.label(egui::RichText::new(p1_error).small());
                }
                if let Some(p2_error) = &self.error_modal.1 {
                    ui.label(egui::RichText::new("Player 2 Deck: ").small().strong());
                    ui.label(egui::RichText::new(p2_error).small());
                }
                ui.separator();
                if ui.button("Ok").clicked() {
                    ui.close_kind(UiKind::Modal);
                }
            });

            if modal.should_close() {
                self.error_modal = (None, None);
            }
        }

        // Render debug game window
        #[cfg(debug_assertions)]
        {
            if self.debug_game_window.is_some() {
                ctx.show_viewport_immediate(
                    egui::ViewportId::from_hash_of("debug_game_window"),
                    egui::ViewportBuilder::default()
                        .with_visible(false) // prevents initial visual glitchyness
                        .with_title("PTCG Professor | Debug Game")
                        .with_inner_size([760.0, 480.0])
                        .with_min_inner_size([760.0, 480.0]),
                    |ctx, class| {
                        assert!(
                            class == egui::ViewportClass::Immediate,
                            "This egui backend doesn't support multiple viewports"
                        );

                        self.debug_game_window.as_mut().unwrap().update(ctx);

                        if ctx.input(|i| i.viewport().close_requested()) {
                            self.debug_game_window = None;
                            ctx.send_viewport_cmd_to(
                                ctx.parent_viewport_id(),
                                egui::ViewportCommand::Focus,
                            );
                        }
                    },
                );
            }
        }
    }
}

fn parse_deck<'a>(deck_str: &str, card_db: &'a CardDB) -> Result<[&'a Card; 60], String> {
    // Example Deck
    // sv1-82:3
    // sv1-245:3
    // sv1-212:4
    // sv1-211:4
    // sv1-142:3
    // sv1-140:4
    // sv1-172:4
    // sv1-250:3
    // sv1-180:3
    // sv1-255:4
    // sv1-240:2
    // sv1-241:2
    // sv1-191:3
    // sv1-196:4
    // sve-5:14
    let mut deck: Vec<&'a Card> = Vec::with_capacity(60);
    for line in deck_str.lines() {
        let line = line.trim();
        if let Some((set_code, rest)) = line.split_once('-')
            && let Some((id_str, count_str)) = rest.split_once(':')
            && let Ok(id) = id_str.parse::<u16>()
            && let Ok(count) = count_str.parse::<u8>()
            && let Some(card) = card_db.find_by_id(&CardID::new(set_code.to_string(), id))
        {
            deck.append(&mut [card].repeat(count as usize))
        }
    }
    deck.try_into()
        .map_err(|_| "Deck must have exactly 60 cards".to_string())
}
