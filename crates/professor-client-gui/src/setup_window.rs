use crate::GameWindow;
use eframe::emath::{Pos2, Vec2};
use egui::{RichText, ViewportCommand};

// Main window state
#[derive(serde::Deserialize, serde::Serialize)]
#[serde(default)]
pub struct SetupWindow {
    #[serde(skip)]
    sized: bool,
    p1_deck: String,
    p2_deck: String,
    #[cfg(debug_assertions)]
    #[serde(skip)]
    debug_game_window: Option<GameWindow>,
}

impl Default for SetupWindow {
    fn default() -> Self {
        Self {
            sized: false,
            p1_deck: String::new(),
            p2_deck: String::new(),
            debug_game_window: None,
        }
    }
}

impl SetupWindow {
    pub fn update(&mut self, ctx: &egui::Context) {
        if !self.sized {
            let monitor_size = ctx.input(|i| i.viewport().monitor_size.unwrap());
            // println!("monitor_size: {:?}", monitor_size);
            let window_size = Vec2::new(monitor_size.x * 0.5, monitor_size.y * (5.0 / 9.0));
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
        let text_md = window_size.y * (1.7 / 15.0);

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
                            self.debug_game_window = Some(GameWindow::new());
                        }
                    });
                }

                ui.with_layout(egui::Layout::bottom_up(egui::Align::Center), |ui| {
                    // egui::warn_if_debug_build(ui);
                    ui.add_space(y_sm);
                    ui.add_sized(
                        Vec2::new(deck_x, deck_y),
                        egui::TextEdit::multiline(&mut self.p1_deck),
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
                        egui::TextEdit::multiline(&mut self.p2_deck),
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

                    ui.add_sized(
                        Vec2::new(window_size.x / 6.0, y_sm),
                        egui::Button::new(egui::RichText::new("Play").size(text_sm)),
                    );
                });
            });

        // Render debug game window
        #[cfg(debug_assertions)]
        {
            if self.debug_game_window.is_some() {
                ctx.show_viewport_immediate(
                    egui::ViewportId::from_hash_of("debug_game_window"),
                    egui::ViewportBuilder::default()
                        .with_title("PTCG Professor | Debug Game")
                        .with_inner_size([640.0, 960.0])
                        .with_min_inner_size([640.0, 960.0]),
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
