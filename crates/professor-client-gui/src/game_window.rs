use crate::widgets::{BoardHalf, CardAction, HalfType};
use crate::{util, widgets};
use crossbeam_channel::{Receiver, Sender, TryRecvError};
use eframe::emath::{Pos2, Vec2};
use egui::epaint::MarginF32;
use egui::{
    Align, Button, Color32, Frame, Id, ImageSource, Layout, Modal, Popup, Rect, RichText,
    ScrollArea, Stroke, UiKind, ViewportCommand,
};
use professor_core::types::SharedCard;
use professor_engine::{
    Action, AttackChoice, ChoiceSpec, ObservedGameState, PokemonTarget, StepResult,
};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

/// Essentially acts as a cache for computed sizes to avoid recalculating sizes every frame
#[derive(Default)]
pub struct Sizes {
    pub window_size: Vec2,
    pub card_size: Vec2,
    pub card_corner: f32,
    pub card_size_mag: Vec2,
    pub card_corner_mag: f32,
    pub space_xxs: Vec2,
    pub space_xs: Vec2,
    pub space_sm: Vec2,
    pub space_md: Vec2,
    pub space_lg: Vec2,
    pub side_x: f32,
    pub central_x: f32,
    pub pass_size: f32,
    pub discard_modal_width: f32,
    pub stroke_width: f32,
}

#[derive(Default)]
struct MulliganModalSizes {
    cards_per_row: u8,
    modal_width: f32,
}

struct MulliganStats {
    init: bool,
    mulligans: Vec<Vec<SharedCard>>,
}

#[derive(Debug)]
struct Choices {
    draw: Option<(u8, u8)>,                          // draw count
    prize: Option<u8>,                               // prize count
    play_starter: Option<Vec<u8>>,                   // hand indexes
    play_basic: Option<(Vec<u8>, Vec<u8>)>,          // hand indexes, bench indexes
    evolve: Option<HashMap<u8, Vec<PokemonTarget>>>, // hand index + list of legal targets
    set_active: Option<Vec<u8>>,                     // bench indexes
    attack: Option<Vec<AttackChoice>>,               // attack indexes
    energy: Option<(Vec<u8>, Vec<PokemonTarget>)>,   // hand indexes, legal targets
    item: Option<Vec<u8>>,                           // hand indexes
    supporter: Option<Vec<u8>>,                      // hand indexes
    stadium: Option<Vec<u8>>,                        // hand indexes
    tool: Option<(Vec<u8>, Vec<PokemonTarget>)>,     // hand indexes, legal targets
    retreat: Option<(u8, Vec<u8>)>,                  // req energy, bench indexes
    pass: bool,                                      // Is almost always true
}

impl Choices {
    fn from_choice_specs(choices: Vec<ChoiceSpec>) -> Self {
        let mut zone_choices = Self {
            draw: None,
            prize: None,
            play_starter: None,
            play_basic: None,
            evolve: None,
            set_active: None,
            attack: None,
            energy: None,
            item: None,
            supporter: None,
            stadium: None,
            tool: None,
            retreat: None,
            pass: false,
        };
        for choice in choices {
            // todo: finish
            match choice {
                ChoiceSpec::Draw(min, max) => {
                    zone_choices.draw = Some((min, max));
                }
                ChoiceSpec::Prize(n) => {
                    zone_choices.prize = Some(n);
                }
                ChoiceSpec::PlayStarterPokemon { hand_indices } => {
                    zone_choices.play_starter = Some(hand_indices);
                }
                ChoiceSpec::PlayBasicPokemon {
                    hand_indices,
                    bench_slots_available,
                } => {
                    zone_choices.play_basic = Some((hand_indices, bench_slots_available));
                }
                ChoiceSpec::EvolvePokemon { evolution_choices } => {
                    zone_choices.evolve = Some(evolution_choices);
                }
                ChoiceSpec::SetActiveFromBench { bench_indices } => {
                    zone_choices.set_active = Some(bench_indices);
                }
                ChoiceSpec::AttachEnergy {
                    hand_indices,
                    valid_targets,
                } => {
                    zone_choices.energy = Some((hand_indices, valid_targets));
                }
                ChoiceSpec::PlayItem { hand_indices } => {
                    zone_choices.item = Some(hand_indices);
                }
                ChoiceSpec::PlaySupporter { hand_indices } => {
                    zone_choices.supporter = Some(hand_indices);
                }
                ChoiceSpec::PlayStadium { hand_indices } => {
                    zone_choices.stadium = Some(hand_indices);
                }
                ChoiceSpec::AttachTool {
                    hand_indices,
                    valid_targets,
                } => {
                    zone_choices.tool = Some((hand_indices, valid_targets));
                }
                ChoiceSpec::Attack { available_attacks } => {
                    zone_choices.attack = Some(available_attacks);
                }
                ChoiceSpec::Retreat {
                    required_energy,
                    bench_indices,
                } => {
                    zone_choices.retreat = Some((required_energy, bench_indices));
                }
                ChoiceSpec::Pass => {
                    zone_choices.pass = true;
                }
            }
        }
        zone_choices
    }
}

#[derive(Default, Clone, Debug)]
pub struct Targeting {
    pub sources: Option<HashMap<PokemonTarget, CardAction>>,
    pub targets: Option<HashMap<PokemonTarget, CardAction>>,
    pub pass_enabled: bool,
}

// Game window state
pub struct GameWindow {
    sized: bool,
    sizes: Sizes,
    mulligan_sizes: MulliganModalSizes,
    player_mulligans: Option<MulliganStats>,
    opponent_mulligans: Option<MulliganStats>,
    draw_modal_size: Vec2,
    draw_choice: u8,
    step_rx: Receiver<StepResult>,
    choices_rx: Receiver<Option<Vec<ChoiceSpec>>>,
    decision_tx: Sender<Action>,
    player_state: ObservedGameState,
    choices: Option<Choices>,
    targeting: Rc<RefCell<Targeting>>,
    refresh_actions: Rc<Cell<bool>>,
    game_over: bool,
    game_winner: Option<bool>,
}

impl GameWindow {
    pub fn new(
        step_rx: Receiver<StepResult>,
        choices_rx: Receiver<Option<Vec<ChoiceSpec>>>,
        decision_tx: Sender<Action>,
    ) -> Self {
        Self {
            sized: false,
            sizes: Default::default(),
            mulligan_sizes: Default::default(),
            player_mulligans: None,
            opponent_mulligans: None,
            draw_modal_size: Default::default(),
            draw_choice: 0,
            step_rx,
            choices_rx,
            decision_tx,
            player_state: Default::default(),
            choices: None,
            targeting: Rc::new(RefCell::new(Targeting::default())),
            refresh_actions: Rc::new(Cell::new(false)),
            game_over: false,
            game_winner: None,
        }
    }

    pub fn update(&mut self, ctx: &egui::Context) {
        if !self.sized {
            let monitor_size = ctx.input(|i| i.viewport().monitor_size.unwrap());
            let window_size = Vec2::new(monitor_size.x * 0.75, monitor_size.y * (8.0 / 9.0));
            ctx.send_viewport_cmd(ViewportCommand::InnerSize(window_size));
            ctx.send_viewport_cmd(ViewportCommand::MaxInnerSize(monitor_size));
            ctx.send_viewport_cmd(ViewportCommand::MinInnerSize(Vec2::new(760.0, 480.0)));
            ctx.send_viewport_cmd(ViewportCommand::EnableButtons {
                close: true,
                minimized: true,
                maximize: true,
            });
            ctx.send_viewport_cmd(ViewportCommand::Resizable(true));
            let pos = Pos2::new(
                (monitor_size.x - window_size.x) / 2.0, // Center X
                monitor_size.y * (1.0 / 36.0),
            );
            ctx.send_viewport_cmd(ViewportCommand::OuterPosition(pos));
            ctx.send_viewport_cmd(ViewportCommand::Visible(true));
            ctx.send_viewport_cmd(ViewportCommand::Focus);
            self.sized = true;
        }

        if !self.game_over {
            // Check for StepResult and update accordingly, also clears step_result
            match self.step_rx.try_recv() {
                Ok(step_result) => {
                    match step_result {
                        StepResult::PlayerMulligan(mulligans) => {
                            self.player_mulligans = Some(MulliganStats {
                                init: true,
                                mulligans,
                            });
                        }
                        StepResult::OpponentMulligan(mulligans) => {
                            self.opponent_mulligans = Some(MulliganStats {
                                init: true,
                                mulligans,
                            });
                        }
                        StepResult::Success(diffs) | StepResult::Update(diffs) => {
                            for diff in diffs {
                                self.player_state.apply_diff(diff);
                            }
                        }
                        StepResult::End(winner) => {
                            self.game_over = true;
                            self.game_winner = winner;
                        }
                        StepResult::Rejected => {
                            // Display error when implemented
                        }
                    }
                }
                Err(err) => {
                    match err {
                        TryRecvError::Empty => {} // Simply continue
                        TryRecvError::Disconnected => {
                            // Game thread panicked
                            ctx.send_viewport_cmd(ViewportCommand::Close);
                        }
                    }
                }
            }

            // Check for new choices and update choice actions
            match self.choices_rx.try_recv() {
                Ok(choices) => {
                    self.choices = choices.map(Choices::from_choice_specs);
                    if let Some(choices) = &self.choices {
                        self.refresh_actions.set(true);
                        if let Some((_min, max)) = choices.draw {
                            self.draw_choice = max;
                        }
                    } else {
                        self.targeting.replace(Targeting::default());
                    }
                }
                Err(err) => {
                    match err {
                        TryRecvError::Empty => {} // Continue
                        TryRecvError::Disconnected => {
                            // Game thread panicked
                            ctx.send_viewport_cmd(ViewportCommand::Close);
                        }
                    }
                }
            }
        }

        let style = ctx.style();

        let window_size = ctx.available_rect().size();
        // let central_width = window_size.y * (245.0 / 342.0);
        if window_size != self.sizes.window_size {
            // println!("{window_size:?}");
            // Reclac sizes
            // let card_ratio: f32 = 245.0 / 342.0;
            let height_div: f32 = 7.0;
            let width_div: f32 = 15.5;
            let desired_height = window_size.y / height_div;
            let desired_width = window_size.x / width_div;
            // let calc_width = (245.0 / 342.0) * desired_height;
            let card_size = util::size_to_ratio(
                Vec2::new(desired_width, desired_height),
                Vec2::new(245.0, 342.0),
            );
            let mag: f32 = if card_size.y < desired_height {
                //{{123.87096774,2.0},{82.580645,2.5},{41.290322580,5}}
                0.000586548 * (card_size.x * card_size.x) - 0.133203 * card_size.x + 9.5
            } else {
                //{{182.857143,2.0},{121.904762,2.5},{60.952381,5}}
                //0.000269165 x^2 - 0.0902344 x + 9.5
                0.000269165 * (card_size.y * card_size.y) - 0.0902344 * card_size.y + 9.5
            };
            let card_size_mag =
                if card_size.x >= (1920.0 / width_div) && card_size.y >= (1280.0 / height_div) {
                    card_size * 2.0
                } else {
                    card_size * mag
                };
            let card_corner_ratio_w = 3.0 / 63.5;
            let card_corner = card_size.x * card_corner_ratio_w;
            let card_corner_mag = card_size_mag.x * card_corner_ratio_w;
            let space_xxs = Vec2::new(card_size.x / 42.0, card_size.y / 56.0); // skips 2 sizes
            let space_xs = Vec2::new(card_size.x / 24.0, card_size.y / 32.0);
            let space_sm = Vec2::new(card_size.x / 18.0, card_size.y / 24.0);
            let space_md = Vec2::new(card_size.x / 12.0, card_size.y / 16.0);
            let space_lg = Vec2::new(card_size.x / 6.0, card_size.y / 8.0);
            let sizes = Sizes {
                window_size,
                card_size,
                card_corner,
                card_size_mag,
                card_corner_mag,
                space_xxs,
                space_xs,
                space_sm,
                space_md,
                space_lg,
                side_x: window_size.x * 0.25,
                central_x: window_size.x * 0.5,
                pass_size: (card_size.y / 2.0) - (space_md.y * 2.0),
                discard_modal_width: window_size.x * 0.75,
                stroke_width: 1.5,
            };
            self.sizes = sizes;
            // Calculate mulligan modal sizings
            let old_size = &self.mulligan_sizes;
            let max_width = window_size.x * 0.6;

            let mut cards_per_row: u8 = old_size.cards_per_row;
            let mut modal_width = cards_per_row as f32 * self.sizes.card_size_mag.x
                + ((cards_per_row as f32 - 1.0) * self.sizes.space_md.x)
                + (2.0 * self.sizes.space_md.x);

            let card_with_space = card_size_mag.x + self.sizes.space_md.x;
            // Grow to max
            while modal_width + card_with_space < max_width && cards_per_row < u8::MAX {
                cards_per_row += 1;
                modal_width += card_with_space;
            }
            // Shrink if needed
            while modal_width > max_width && cards_per_row > 1 {
                cards_per_row -= 1;
                modal_width -= card_size_mag.x + self.sizes.space_md.x;
            }
            self.mulligan_sizes = MulliganModalSizes {
                cards_per_row,
                modal_width,
            };
            // calculate draw modal width
            self.draw_modal_size = Vec2::new(self.sizes.central_x / 2.0, window_size.y / 3.0);
        }

        if self.refresh_actions.get()
            && let Some(choices) = &self.choices
        {
            let mut sources = HashMap::new();
            let mut targets = HashMap::new();
            if let Some(starter_choices) = &choices.play_starter {
                sources = (0..self.player_state.player_hand.len())
                    .filter(|i| starter_choices.contains(&(*i as u8)))
                    .map(|i| {
                        (
                            PokemonTarget::PlayerHand(i as u8),
                            CardAction::Decide(Action::PlayStarterPokemon {
                                hand_index: i as u8,
                            }),
                        )
                    })
                    .collect();
                targets = [(PokemonTarget::PlayerActive, CardAction::None)].into();
            } else if let Some(bench_idxes) = &choices.set_active {
                sources = bench_idxes
                    .iter()
                    .map(|i| {
                        (
                            PokemonTarget::PlayerBench(*i),
                            CardAction::Decide(Action::SetActiveFromBench { bench_index: *i }),
                        )
                    })
                    .collect();
                targets = [(PokemonTarget::PlayerActive, CardAction::None)].into();
            } else if let Some(_prize_count) = choices.prize {
                for (i, taken) in self.player_state.player_prize.iter().enumerate() {
                    if !taken {
                        // TODO: Support multiple prize in a single action
                        sources.insert(
                            PokemonTarget::PlayerPrize(i as u8),
                            CardAction::Decide(Action::Prize(vec![i as u8])),
                        );
                    }
                }
            } else {
                // Hand targeting
                // basic, energy, item, supporter, tool, stadium should all be exclusive of each other on each card
                for (i, _card) in self.player_state.player_hand.iter().enumerate() {
                    if let Some((hand_indexes, bench_indexes)) = &choices.play_basic
                        && hand_indexes.contains(&(i as u8))
                    {
                        let action_sources =
                            [(PokemonTarget::PlayerHand(i as u8), CardAction::None)].into();
                        let action_targets = bench_indexes
                            .iter()
                            .map(|&bench_index| {
                                (
                                    PokemonTarget::PlayerBench(bench_index),
                                    CardAction::Decide(Action::PlayBasicPokemon {
                                        hand_index: i as u8,
                                        bench_index,
                                    }),
                                )
                            })
                            .collect();
                        sources.insert(
                            PokemonTarget::PlayerHand(i as u8),
                            CardAction::Target(Targeting {
                                sources: Some(action_sources),
                                targets: Some(action_targets),
                                pass_enabled: false,
                            }),
                        );
                    } else if let Some(evos) = &choices.evolve
                        && let Some(evo_targets) = evos.get(&(i as u8))
                    {
                        let action_sources =
                            [(PokemonTarget::PlayerHand(i as u8), CardAction::None)].into();
                        let action_targets = evo_targets
                            .iter()
                            .map(|&target| {
                                (
                                    target,
                                    CardAction::Decide(Action::EvolvePokemon {
                                        hand_index: i as u8,
                                        target_pokemon: target,
                                    }),
                                )
                            })
                            .collect();
                        sources.insert(
                            PokemonTarget::PlayerHand(i as u8),
                            CardAction::Target(Targeting {
                                sources: Some(action_sources),
                                targets: Some(action_targets),
                                pass_enabled: false,
                            }),
                        );
                    } else if let Some((hand_indexes, targets)) = &choices.energy
                        && hand_indexes.contains(&(i as u8))
                    {
                        let action_sources =
                            [(PokemonTarget::PlayerHand(i as u8), CardAction::None)].into();
                        let action_targets = targets
                            .iter()
                            .map(|&target| {
                                (
                                    target,
                                    CardAction::Decide(Action::AttachEnergy {
                                        hand_index: i as u8,
                                        target_pokemon: target,
                                    }),
                                )
                            })
                            .collect();
                        sources.insert(
                            PokemonTarget::PlayerHand(i as u8),
                            CardAction::Target(Targeting {
                                sources: Some(action_sources),
                                targets: Some(action_targets),
                                pass_enabled: false,
                            }),
                        );
                    } else if let Some(item_indexes) = &choices.item
                        && item_indexes.contains(&(i as u8))
                    {
                        let action_sources = [(
                            PokemonTarget::PlayerHand(i as u8),
                            CardAction::Decide(Action::PlayItem {
                                hand_index: i as u8,
                            }),
                        )]
                        .into();
                        sources.insert(
                            PokemonTarget::PlayerHand(i as u8),
                            CardAction::Target(Targeting {
                                sources: Some(action_sources),
                                targets: None,
                                pass_enabled: false,
                            }),
                        );
                    } else if let Some(supporter_indexes) = &choices.supporter
                        && supporter_indexes.contains(&(i as u8))
                    {
                        let action_sources = [(
                            PokemonTarget::PlayerHand(i as u8),
                            CardAction::Decide(Action::PlaySupporter {
                                hand_index: i as u8,
                            }),
                        )]
                        .into();
                        sources.insert(
                            PokemonTarget::PlayerHand(i as u8),
                            CardAction::Target(Targeting {
                                sources: Some(action_sources),
                                targets: None,
                                pass_enabled: false,
                            }),
                        );
                    } else if let Some(stadium_indexes) = &choices.stadium
                        && stadium_indexes.contains(&(i as u8))
                    {
                        let action_sources = [(
                            PokemonTarget::PlayerHand(i as u8),
                            CardAction::Decide(Action::PlayStadium {
                                hand_index: i as u8,
                            }),
                        )]
                        .into();
                        sources.insert(
                            PokemonTarget::PlayerHand(i as u8),
                            CardAction::Target(Targeting {
                                sources: Some(action_sources),
                                targets: None,
                                pass_enabled: false,
                            }),
                        );
                    } else if let Some((tool_indexes, targets)) = &choices.tool
                        && tool_indexes.contains(&(i as u8))
                    {
                        let action_sources =
                            [(PokemonTarget::PlayerHand(i as u8), CardAction::None)].into();
                        let action_targets = targets
                            .iter()
                            .map(|&target| {
                                (
                                    target,
                                    CardAction::Decide(Action::AttachTool {
                                        hand_index: i as u8,
                                        target_pokemon: target,
                                    }),
                                )
                            })
                            .collect();
                        sources.insert(
                            PokemonTarget::PlayerHand(i as u8),
                            CardAction::Target(Targeting {
                                sources: Some(action_sources),
                                targets: Some(action_targets),
                                pass_enabled: false,
                            }),
                        );
                    } else if let Some((_retreat_cost, bench_indexes)) = &choices.retreat {
                        let action_sources =
                            [(PokemonTarget::PlayerHand(i as u8), CardAction::None)].into();
                        let action_targets = bench_indexes
                            .iter()
                            .map(|&i| {
                                (
                                    PokemonTarget::PlayerBench(i),
                                    CardAction::Decide(Action::Retreat {
                                        energy_indices: vec![], // Todo: Energy selection
                                        bench_index: i,
                                    }),
                                )
                            })
                            .collect();
                        sources.insert(
                            PokemonTarget::PlayerHand(i as u8),
                            CardAction::Target(Targeting {
                                sources: Some(action_sources),
                                targets: Some(action_targets),
                                pass_enabled: false,
                            }),
                        );
                    }
                }
                // Bench targeting
                // Active targeting
                if let Some(attacks) = &choices.attack {
                    sources.insert(
                        PokemonTarget::PlayerActive,
                        CardAction::DecideAttack(attacks.clone()),
                    );
                }
            }
            let targeting = Targeting {
                sources: Some(sources),
                targets: Some(targets),
                pass_enabled: self.choices.as_ref().map(|c| c.pass).unwrap_or_default(),
            };
            self.targeting.replace(targeting);
            self.refresh_actions.set(false);
        }

        egui::CentralPanel::default()
            .frame(
                egui::Frame::new().fill(style.visuals.window_fill), // Set to always ensure card frame size is scaled to aspect ratio
                                                                    // .inner_margin(MarginF32::symmetric(central_width, 0.0))
            )
            .show(ctx, |ui| {
                ui.with_layout(egui::Layout::bottom_up(egui::Align::Center), |ui| {
                    ui.add_sized(
                        Vec2::new(ui.available_width(), ui.available_height() * 0.5),
                        BoardHalf::new(
                            HalfType::Player,
                            &self.player_state,
                            &self.sizes,
                            &self.decision_tx,
                            &self.targeting,
                            &self.refresh_actions,
                        ),
                    );
                    ui.separator();
                    ui.add_sized(
                        Vec2::new(ui.available_width(), ui.available_height()),
                        BoardHalf::new(
                            HalfType::Opponent,
                            &self.player_state,
                            &self.sizes,
                            &self.decision_tx,
                            &self.targeting,
                            &self.refresh_actions,
                        ),
                    );
                });
                // Debug Menu
                #[cfg(debug_assertions)]
                {
                    let debug_ratio = Vec2::new(1.0, 1.0);
                    let debug_size = util::size_to_ratio(self.sizes.space_lg, debug_ratio);
                    let debug_space = util::size_to_ratio(self.sizes.space_lg, debug_ratio);
                    let bottom_right = ctx.input(|i| i.content_rect().max);
                    let debug_pos = Pos2::new(
                        bottom_right.x - (debug_size.x + debug_space.x),
                        bottom_right.y - (debug_size.y + debug_space.y),
                    );
                    let button_rect = Rect::from_min_size(debug_pos, debug_size);

                    let debug_text = RichText::new("⚠").color(ctx.style().visuals.warn_fg_color);

                    let button = Button::new(debug_text).min_size(debug_size);

                    let button_res = ui.place(button_rect, button);
                    Popup::menu(&button_res).show(|ui| {
                        if ui.add(Button::new("Player State")).clicked() {
                            println!("{:#?}", self.player_state)
                        }
                        if ui.add(Button::new("Choices")).clicked() {
                            println!("{:#?}", self.choices)
                        }
                        if ui.add(Button::new("Targeting")).clicked() {
                            println!("{:#?}", self.targeting)
                        }
                    });
                }
            });

        let (show_mulligans, side_str) = if self.player_mulligans.is_some() {
            (&mut self.player_mulligans, "Player")
        } else if self.opponent_mulligans.is_some() {
            (&mut self.opponent_mulligans, "Opponent")
        } else {
            (&mut None, "")
        };

        if show_mulligans.is_some() {
            // Show mulligan modal
            let sizing = &self.mulligan_sizes;
            let modal = Modal::new(Id::from(ctx.viewport_id()).with("mulligan_modal"))
                .frame(Frame::popup(&style).inner_margin(MarginF32::from(self.sizes.space_md)))
                .show(ctx, |ui| {
                    let mulligan_stats = show_mulligans.as_mut().unwrap();
                    ui.allocate_ui_with_layout(
                        Vec2::new(sizing.modal_width, window_size.y),
                        Layout::top_down(Align::Center),
                        |ui| {
                            ui.heading(format!("{side_str} Mulligans"));
                            ui.add_space(self.sizes.space_sm.y);
                            ui.separator();
                            ui.add_space(self.sizes.space_sm.y);
                            let mut scroll_area = ScrollArea::vertical()
                                .min_scrolled_height(ui.available_height() * 0.8)
                                .max_height(ui.available_height() * 0.8);
                            if mulligan_stats.init {
                                scroll_area = scroll_area.vertical_scroll_offset(0.0);
                                mulligan_stats.init = false;
                            }
                            let scroll_area = scroll_area.show(ui, |ui| {
                                for (i, mulligan) in mulligan_stats.mulligans.iter().enumerate() {
                                    Frame::new()
                                        .stroke(Stroke::new(1.0, Color32::WHITE))
                                        .inner_margin(MarginF32::from(self.sizes.space_md))
                                        .corner_radius(self.sizes.card_corner_mag)
                                        // .shadow(style.visuals.popup_shadow)
                                        .show(ui, |ui| {
                                            ui.heading(format!("Mulligan {}", i + 1));
                                            ui.add_space(self.sizes.space_md.y);
                                            ui.separator();
                                            ui.add_space(self.sizes.space_md.y);
                                            let chunks =
                                                mulligan.chunks(sizing.cards_per_row as usize);
                                            let chunks_len = chunks.len();
                                            for (j, chunk) in chunks.enumerate() {
                                                ui.with_layout(
                                                    Layout::left_to_right(Align::TOP),
                                                    |ui| {
                                                        for (k, card) in chunk.iter().enumerate() {
                                                            ui.add(
                                                                widgets::Card::new()
                                                                    .source(ImageSource::from(
                                                                        &*card.img_url,
                                                                    ))
                                                                    .size(self.sizes.card_size_mag),
                                                            );
                                                            if k != chunk.len() - 1 {
                                                                ui.add_space(self.sizes.space_md.x);
                                                            }
                                                        }
                                                    },
                                                );
                                                if j != chunks_len - 1 {
                                                    ui.add_space(self.sizes.space_md.y);
                                                }
                                            }
                                        });
                                    if i != mulligan_stats.mulligans.len() - 1 {
                                        ui.add_space(self.sizes.space_md.y);
                                        ui.separator();
                                        ui.add_space(self.sizes.space_md.y);
                                    }
                                }
                            });
                            ui.add_space(self.sizes.space_sm.y);
                            ui.separator();
                            ui.add_space(self.sizes.space_sm.y);
                            let done_button = Button::new("Done").min_size(Vec2::new(
                                scroll_area.content_size.x,
                                ui.available_height() * 0.10,
                            ));
                            let done_button = ui.add(done_button);
                            if done_button.clicked() {
                                ui.close_kind(UiKind::Modal);
                            }
                        },
                    );
                });
            if modal.should_close() {
                show_mulligans.take();
            }
        } else if let Some((min, max)) = // Draw choice should always be exclusive
            self.choices.as_ref().and_then(|c| c.draw)
        {
            // Show draw modal
            let _modal = Modal::new(Id::from(ctx.viewport_id()).with("draw_modal"))
                .frame(Frame::popup(&style).inner_margin(MarginF32::from(self.sizes.space_md)))
                .show(ctx, |ui| {
                    ui.allocate_ui_with_layout(
                        self.draw_modal_size,
                        Layout::top_down(Align::Center),
                        |ui| {
                            ui.heading("Draw Cards");
                            ui.add_space(self.sizes.space_sm.y);
                            ui.separator();
                            ui.add_space(self.sizes.space_md.y);
                            let picker = widgets::number_picker(&mut self.draw_choice, min..=max);
                            ui.add(picker);
                            ui.add_space(self.sizes.space_md.y);
                            ui.separator();
                            ui.add_space(self.sizes.space_sm.y);
                            let ok_button = Button::new("Ok").min_size(Vec2::new(
                                ui.available_width(),
                                ui.available_height() * 0.10,
                            ));
                            let ok_res = ui.add(ok_button);
                            if ok_res.clicked()
                                && self
                                    .decision_tx
                                    .send(Action::Draw(self.draw_choice))
                                    .is_err()
                            {
                                // Decision channel disconnected
                                ctx.send_viewport_cmd(ViewportCommand::Close);
                            }
                        },
                    );
                });
            // Draws modal shouldn't close until draw choice becomes None
        } else if self.game_over {
            let over_modal = Modal::new(Id::from(ctx.viewport_id()).with("game_over_modal"))
                .frame(Frame::popup(&style).inner_margin(MarginF32::from(self.sizes.space_md)))
                .show(ctx, |ui| {
                    ui.allocate_ui_with_layout(
                        self.draw_modal_size,
                        Layout::top_down(Align::Center),
                        |ui| {
                            ui.heading("Game Over");
                            ui.add_space(self.sizes.space_sm.y);
                            ui.separator();
                            ui.add_space(self.sizes.space_sm.y);
                            let over_str = match self.game_winner {
                                Some(true) => "You win, congratulations on your victory!",
                                Some(false) => "You lost, better luck next time.",
                                None => "Nobody wins, the game ended in a draw.",
                            };
                            ui.label(over_str);
                            ui.add_space(self.sizes.space_sm.y);
                            ui.separator();
                            ui.add_space(self.sizes.space_sm.y);
                            let ok_button = Button::new("Ok").min_size(Vec2::new(
                                ui.available_width(),
                                ui.available_height() * 0.10,
                            ));
                            let ok_res = ui.add(ok_button);
                            if ok_res.clicked() {
                                ctx.send_viewport_cmd(ViewportCommand::Close);
                            }
                        },
                    );
                });
            if over_modal.should_close() {
                ctx.send_viewport_cmd(ViewportCommand::Close);
            }
        }
    }
}
