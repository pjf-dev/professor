use crate::game_window::{Sizes, Targeting};
use crate::{energy_icons, widgets};
use crossbeam_channel::Sender;
use eframe::epaint::Color32;
use eframe::epaint::textures::{TextureFilter, TextureOptions};
use egui::panel::Side;
use egui::{
    Align, Button, Context, Direction, Frame, Id, Image, Layout, Margin, Popup, Pos2, Rect,
    Response, RichText, ScrollArea, Sense, Shadow, Stroke, StrokeKind, Ui, UiBuilder, Vec2,
    ViewportCommand, Widget, WidgetWithState,
};
use professor_core::Energy;
use professor_engine::{Action, AttackChoice, GCard, GPokemon, ObservedGameState, PokemonTarget};
use std::cell::{Cell, RefCell};
use std::cmp::PartialEq;
use std::f32::consts::PI;
use std::sync::Arc;

#[derive(Debug, Copy, Clone, PartialEq)]
pub enum HalfType {
    Player,
    Opponent,
}
impl HalfType {
    fn id_prefix(&self) -> &'static str {
        match self {
            HalfType::Player => "player",
            HalfType::Opponent => "opponent",
        }
    }
}

#[derive(Default, Copy, Clone)]
pub struct HalfState {
    pub discard_modal_active: bool,
    pub init_modal: bool,
}

impl HalfState {
    pub fn load(ctx: &Context, id: impl Into<Id>) -> Option<Self> {
        ctx.data(|d| d.get_temp(id.into()))
    }
    pub fn store(self, ctx: &Context, id: impl Into<Id>) {
        ctx.data_mut(|d| d.insert_temp(id.into(), self));
    }
}

#[derive(Default, Clone)]
pub enum CardAction {
    Decide(Action),
    Target(Targeting),
    DecideAttack(Vec<AttackChoice>),
    #[default]
    None,
}

const PRIMARY_HIGHLIGHT: Color32 = Color32::CYAN;
const TARGET_HIGHLIGHT: Color32 = Color32::RED;

pub struct BoardHalf<'a> {
    half: HalfType,
    state: &'a ObservedGameState,
    sizes: &'a Sizes,
    decision_tx: &'a Sender<Action>,
    targeting: &'a RefCell<Targeting>,
    refresh_actions: &'a Cell<bool>,
}

impl<'a> BoardHalf<'a> {
    pub fn new(
        half_type: HalfType,
        state: &'a ObservedGameState,
        sizes: &'a Sizes,
        decision_tx: &'a Sender<Action>,
        targeting: &'a RefCell<Targeting>,
        refresh_actions: &'a Cell<bool>,
    ) -> Self {
        Self {
            half: half_type,
            state,
            sizes,
            decision_tx,
            targeting,
            refresh_actions,
        }
    }
}

impl WidgetWithState for BoardHalf<'_> {
    type State = HalfState;
}

impl Widget for BoardHalf<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let state_id = ui.id().with(self.half.id_prefix());
        let style = Arc::clone(ui.style());

        let card_size = self.sizes.card_size;
        let card_corner = self.sizes.card_corner;
        let card_size_mag = self.sizes.card_size_mag;
        let card_corner_mag = self.sizes.card_corner_mag;
        let side_x = self.sizes.side_x;
        let central_x = self.sizes.central_x;
        let stroke_width = self.sizes.stroke_width;

        let space_xxs = self.sizes.space_xxs;
        let space_xs = self.sizes.space_xs;
        let space_sm = self.sizes.space_sm;
        let space_md = self.sizes.space_md;
        let space_lg = self.sizes.space_lg;

        let margin_sm = Margin::from(space_sm);
        let margin_md = Margin::from(space_md);
        let margin_lg = Margin::from(space_lg);

        let pass_size = self.sizes.pass_size;

        let (prize_side, deck_side, (v_dir, rev_v_dir), (h_dir, rev_h_dir), h_align, rotation) =
            match self.half {
                HalfType::Player => (
                    Side::Left,
                    Side::Right,
                    (Direction::TopDown, Direction::BottomUp),
                    (Direction::LeftToRight, Direction::RightToLeft),
                    Align::TOP,
                    0.0,
                ),
                HalfType::Opponent => (
                    Side::Right,
                    Side::Left,
                    (Direction::BottomUp, Direction::TopDown),
                    (Direction::RightToLeft, Direction::LeftToRight),
                    Align::BOTTOM,
                    PI,
                ),
            };
        let v_layout = Layout::from_main_dir_and_cross_align(v_dir, Align::Center);
        let h_layout = Layout::from_main_dir_and_cross_align(h_dir, h_align);

        let (discard, active, bench, hand_count, prizes) = match self.half {
            HalfType::Player => (
                &self.state.player_discard,
                &self.state.player_active,
                &self.state.player_bench,
                self.state.player_hand.len(),
                &self.state.player_prize,
            ),
            HalfType::Opponent => (
                &self.state.opponent_discard,
                &self.state.opponent_active,
                &self.state.opponent_bench,
                self.state.opponent_hand_count as usize,
                &self.state.opponent_prize,
            ),
        };

        // Highlights and actions
        let (
            target_active,
            target_bench,
            target_hand,
            target_discard,
            target_discard_modal,
            target_prize,
            target_deck,
        ): (
            PokemonTarget,
            fn(u8) -> PokemonTarget,
            fn(u8) -> PokemonTarget,
            PokemonTarget,
            fn(u8) -> PokemonTarget,
            fn(u8) -> PokemonTarget,
            PokemonTarget,
        ) = match self.half {
            HalfType::Player => (
                PokemonTarget::PlayerActive,
                |i: u8| PokemonTarget::PlayerBench(i),
                |i: u8| PokemonTarget::PlayerHand(i),
                PokemonTarget::PlayerDiscard,
                |i: u8| PokemonTarget::PlayerDiscardModal(i),
                |i: u8| PokemonTarget::PlayerPrize(i),
                PokemonTarget::PlayerDeck,
            ),
            HalfType::Opponent => (
                PokemonTarget::OpponentActive,
                |i: u8| PokemonTarget::OpponentBench(i),
                |i: u8| PokemonTarget::OpponentHand(i),
                PokemonTarget::OpponentDiscard,
                |i: u8| PokemonTarget::OpponentDiscardModal(i),
                |i: u8| PokemonTarget::OpponentPrize(i),
                PokemonTarget::OpponentDeck,
            ),
        };

        let primary_stroke = Stroke::new(stroke_width, PRIMARY_HIGHLIGHT);
        let target_stroke = Stroke::new(stroke_width, TARGET_HIGHLIGHT);
        let invis_stroke = Stroke::new(stroke_width, Color32::TRANSPARENT);
        // If we have a highlight, we also have an action
        let get_stroke = |target: PokemonTarget| {
            let targeting = self.targeting.borrow();
            if targeting
                .targets
                .as_ref()
                .and_then(|t| t.get(&target))
                .is_some()
            {
                target_stroke
            } else if targeting
                .sources
                .as_ref()
                .and_then(|s| s.get(&target))
                .is_some()
            {
                primary_stroke
            } else {
                invis_stroke
            }
        };

        let has_action = |target: PokemonTarget| {
            let targeting = self.targeting.borrow();
            targeting
                .targets
                .as_ref()
                .is_some_and(|t| t.contains_key(&target))
                || targeting
                    .sources
                    .as_ref()
                    .is_some_and(|s| s.contains_key(&target))
        };

        let get_action = |target: PokemonTarget| {
            let mut targeting = self.targeting.borrow_mut();
            if let Some(action) = targeting.targets.as_mut().and_then(|t| t.remove(&target)) {
                Some(action)
            } else {
                targeting.sources.as_mut().and_then(|s| s.remove(&target))
            }
        };
        let get_action_clone = |target: PokemonTarget| {
            let targeting = self.targeting.borrow();
            if let Some(action) = targeting
                .targets
                .as_ref()
                .and_then(|t| t.get(&target).cloned())
            {
                Some(action)
            } else {
                targeting
                    .targets
                    .as_ref()
                    .and_then(|t| t.get(&target).cloned())
            }
        };

        let ctx = ui.ctx().clone();
        let apply_action = |target: PokemonTarget, action: CardAction| match action {
            CardAction::Decide(action) => {
                if self.decision_tx.send(action).is_ok() {
                    self.refresh_actions.set(true);
                } else {
                    // Decision channel disconnected
                    ctx.send_viewport_cmd(ViewportCommand::Close);
                }
            }
            CardAction::Target(targeting) => {
                self.targeting.replace(targeting);
            }
            CardAction::None => {
                self.refresh_actions.set(true);
            }
            CardAction::DecideAttack(_attacks) => {} // Shouldn't reach apply_action
        };

        let show_pokemon = |pokemon: Option<&GPokemon>,
                            target: PokemonTarget,
                            ui: &mut Ui|
         -> Response {
            let mut card = widgets::Card::new()
                .rotation(rotation)
                .size(card_size)
                .corner_radius(card_corner)
                .stroke(get_stroke(target));
            let card_res = if let Some(pokemon) = pokemon {
                card = card.source(&*pokemon.base().img_url);
                let card_res = ui.add(card.clone());
                // Overlay widget
                ui.scope_builder(
                    UiBuilder::new().layout(v_layout).max_rect(card_res.rect),
                    |ui| {
                        // Health
                        ui.with_layout(
                            Layout::from_main_dir_and_cross_align(rev_h_dir, h_align),
                            |ui| {
                                Frame::new()
                                    .corner_radius(card_corner)
                                    .stroke(Stroke::new(1.0, Color32::WHITE))
                                    .fill(Color32::WHITE)
                                    .shadow(Shadow {
                                        offset: [0, 0],
                                        blur: 1,
                                        spread: 1,
                                        color: Color32::BLACK,
                                    })
                                    .show(ui, |ui| {
                                        ui.add_space(space_xxs.x);
                                        let src =
                                            energy_icons::energy_icon(&pokemon.base_typed().r#type);
                                        let image = Image::new(src)
                                            .texture_options(
                                                TextureOptions::NEAREST
                                                    .with_mipmap_mode(Some(TextureFilter::Linear)),
                                            )
                                            .max_height(space_md.y)
                                            .maintain_aspect_ratio(true);
                                        ui.add(image);
                                        ui.add_space(space_xxs.x);
                                        let health_str = format!("{}hp", pokemon.current_hp);
                                        let label = RichText::new(health_str)
                                            .size(space_md.y)
                                            .color(Color32::BLACK);
                                        ui.label(label);
                                        ui.add_space(space_xxs.x);
                                    });
                            },
                        );
                        // Energy
                        ui.with_layout(
                            Layout::from_main_dir_and_cross_align(rev_v_dir, Align::Center),
                            |ui| {
                                ui.add_space(space_xs.y);
                                let e_types = pokemon
                                    .attached_energy
                                    .iter()
                                    .filter_map(|energy| match energy.base_typed() {
                                        Energy::Basic(e_type) => Some(e_type),
                                        Energy::Special(_) => None,
                                    })
                                    .collect::<Vec<_>>();
                                for chunk in e_types.chunks(5) {
                                    ui.with_layout(
                                        Layout::from_main_dir_and_cross_align(
                                            h_dir,
                                            h_align.flip(),
                                        ),
                                        |ui| {
                                            ui.add_space(space_xxs.x);
                                            for src in chunk {
                                                let src = energy_icons::energy_icon(src);
                                                let image = Image::new(src)
                                                    .texture_options(
                                                        TextureOptions::NEAREST.with_mipmap_mode(
                                                            Some(TextureFilter::Linear),
                                                        ),
                                                    )
                                                    .max_width(space_lg.x)
                                                    .maintain_aspect_ratio(true);
                                                let img_rect = ui.add(image).rect;
                                                ui.painter().rect_stroke(
                                                    img_rect,
                                                    img_rect.size().max_elem(),
                                                    Stroke::new(0.5, Color32::BLACK),
                                                    StrokeKind::Inside,
                                                );
                                                ui.add_space(space_xxs.x);
                                            }
                                        },
                                    );
                                    ui.add_space(space_xxs.y);
                                }
                            },
                        );
                    },
                );
                // Ensure cursor is in the right spot
                ui.advance_cursor_after_rect(card_res.rect);
                // Magnification effect
                card_res.on_hover_ui(|ui| {
                    ui.add(
                        card.rotation(0.0)
                            .size(card_size_mag)
                            .corner_radius(card_corner_mag)
                            .stroke(Stroke::NONE),
                    );
                })
            } else {
                ui.add(card)
            };
            if has_action(target) && card_res.interact(Sense::click()).clicked() {
                if !matches!(
                    get_action_clone(target).unwrap(),
                    CardAction::DecideAttack(_)
                ) {
                    apply_action(target, get_action(target).unwrap());
                }
            }
            card_res
        };

        let response = egui::Frame::new()
            .show(ui, |ui| {
                // Prize Cards
                egui::SidePanel::new(
                    prize_side,
                    ui.id().with(format!("{}_prize", self.half.id_prefix())),
                )
                .resizable(false)
                .exact_width(side_x)
                .show_separator_line(false)
                .frame(egui::Frame::new().fill(style.visuals.window_fill))
                .show_inside(ui, |ui| {
                    ui.with_layout(v_layout, |ui| {
                        ui.add_space(space_md.y);
                        // Prize Cards
                        let prize_frame_width = 2.0 * (card_size.x + space_md.x) + space_md.x;
                        let prize_frame_height = 3.0 * (card_size.y + space_md.y) + space_md.y;
                        ui.allocate_ui(Vec2::new(prize_frame_width, prize_frame_height), |ui| {
                            egui::Frame::new()
                                .stroke(egui::Stroke::new(1.0, egui::Color32::WHITE))
                                .corner_radius(card_corner)
                                .inner_margin(margin_sm)
                                .show(ui, |ui| {
                                    let chunks = prizes.chunks(2);
                                    let chunks_len = chunks.len();
                                    for (i, chunk) in chunks.enumerate() {
                                        ui.with_layout(h_layout, |ui| {
                                            let chunk_len = chunk.len();
                                            for (j, taken) in chunk.iter().enumerate() {
                                                let idx = (i * 2) + j;
                                                let target = target_prize(idx as u8);
                                                let mut card = widgets::Card::new()
                                                    .rotation(rotation)
                                                    .size(card_size)
                                                    .corner_radius(card_corner)
                                                    .stroke(get_stroke(target));
                                                if !taken {
                                                    card = card.source(widgets::card::BACK_IMG)
                                                }
                                                let card_res = ui.add(card);
                                                if has_action(target)
                                                    && card_res.interact(Sense::click()).clicked()
                                                {
                                                    apply_action(
                                                        target,
                                                        get_action(target).unwrap(),
                                                    );
                                                }
                                                if j != chunk_len - 1 {
                                                    ui.add_space(space_md.x);
                                                }
                                            }
                                        });
                                        if i != chunks_len - 1 {
                                            ui.add_space(space_md.y);
                                        }
                                    }
                                });
                        });
                    });
                });
                // Deck + Discard
                egui::SidePanel::new(
                    deck_side,
                    ui.id().with(format!("{}_deck", self.half.id_prefix())),
                )
                .resizable(false)
                .exact_width(side_x)
                .show_separator_line(false)
                .frame(egui::Frame::new().fill(style.visuals.window_fill))
                .show_inside(ui, |ui| {
                    ui.with_layout(v_layout, |ui| {
                        ui.add_space(space_lg.y * 2.0);
                        egui::Frame::new()
                            .stroke(egui::Stroke::new(1.0, egui::Color32::WHITE))
                            .corner_radius(card_corner)
                            .inner_margin(margin_lg * 2.0)
                            .show(ui, |ui| {
                                // Deck (Mostly decoration, eventually used for animations)
                                let deck_card = widgets::Card::BACK
                                    .rotation(rotation)
                                    .size(card_size)
                                    .corner_radius(card_corner)
                                    .stroke(get_stroke(target_deck));
                                let deck_res = ui.add(deck_card);
                                if has_action(target_deck)
                                    && deck_res.interact(Sense::click()).clicked()
                                {
                                    apply_action(target_deck, get_action(target_deck).unwrap());
                                }
                                ui.add_space(space_md.y);
                                // Pass button
                                match self.half {
                                    HalfType::Player => {
                                        let pass_enabled = self.targeting.borrow().pass_enabled;
                                        ui.add_enabled_ui(pass_enabled, |ui| {
                                            let pass_res = ui.add_sized(
                                                Vec2::new(card_size.x, pass_size),
                                                Button::new("Pass").corner_radius(card_corner),
                                            );
                                            if pass_enabled && pass_res.clicked() {
                                                self.decision_tx.send(Action::Pass).unwrap();
                                            }
                                        });
                                    }
                                    HalfType::Opponent => {
                                        ui.add_space(pass_size);
                                    }
                                }
                                ui.add_space(space_md.y);
                                // Discard
                                let mut discard_top = widgets::Card::new()
                                    .rotation(rotation)
                                    .size(card_size)
                                    .corner_radius(card_corner)
                                    .stroke(get_stroke(target_discard));
                                if let Some(top) = discard.last() {
                                    discard_top = discard_top.source(&*top.img_url);
                                }
                                let discard_res = ui.add(discard_top);
                                if discard_res.interact(Sense::click()).clicked() {
                                    if has_action(target_discard) {
                                        apply_action(
                                            target_discard,
                                            get_action(target_discard).unwrap(),
                                        );
                                    } else if !discard.is_empty() {
                                        let half_state = HalfState {
                                            discard_modal_active: true,
                                            init_modal: true,
                                        };
                                        HalfState::store(half_state, ui.ctx(), state_id);
                                    }
                                }
                            });
                    });
                });
                // Active, Bench, Hand
                egui::CentralPanel::default()
                    .frame(egui::Frame::new().fill(style.visuals.window_fill))
                    .show_inside(ui, |ui| {
                        ui.with_layout(v_layout, |ui| {
                            ui.add_space(space_sm.y);
                            // Active
                            let card_res = show_pokemon(active.as_ref(), target_active, ui);
                            if let Some(action) = self
                                .targeting
                                .borrow()
                                .sources
                                .as_ref()
                                .and_then(|s| s.get(&target_active))
                                && let CardAction::DecideAttack(attacks) = action
                            {
                                Popup::menu(&card_res).show(|ui| {
                                    for (i, _attack) in attacks.iter().enumerate() {
                                        // TODO: Attack targeting if needed
                                        // TODO: Energy cost choosing if needed
                                        if ui.button(format!("Attack {i}")).clicked() {
                                            self.decision_tx
                                                .send(Action::Attack {
                                                    attack_index: i as u8,
                                                    target_pokemon: PokemonTarget::OpponentActive,
                                                })
                                                .unwrap();
                                        }
                                    }
                                });
                            }

                            ui.add_space(space_sm.y);
                            // Bench
                            let bench_len = bench.len();
                            let bench_space_x = space_md.x;
                            let min_bench_width = (5.0 * card_size.x)
                                + (4.0 * bench_space_x)
                                + (2.0 * space_md.x)
                                + 1.0; // 1.0 from stroke
                            let calc_bench_width = (bench_len as f32 * card_size.x)
                                + ((bench_len - 1) as f32 * bench_space_x)
                                + (2.0 * space_md.x)
                                + 1.0;
                            let bench_width = if min_bench_width < calc_bench_width {
                                calc_bench_width
                            } else {
                                min_bench_width
                            };
                            let bench_height = card_size.y + (space_md.y * 2.0);
                            // println!("bench_width: {bench_width}\ncentral x: {central_x}\nbench space: {}", (central_x - bench_width) / 2.0);
                            ui.with_layout(h_layout, |ui| {
                                ui.add_space((central_x - bench_width) / 2.0);
                                ui.allocate_ui(Vec2::new(bench_width, bench_height), |ui| {
                                    egui::Frame::new()
                                        .stroke(egui::Stroke::new(1.0, egui::Color32::WHITE))
                                        .corner_radius(card_corner)
                                        .inner_margin(margin_md)
                                        .show(ui, |ui| {
                                            for (i, pokemon) in bench.iter().enumerate() {
                                                let target = target_bench(i as u8);
                                                show_pokemon(pokemon.as_ref(), target, ui);
                                                if i != bench_len - 1 {
                                                    ui.add_space(bench_space_x);
                                                }
                                            }
                                        });
                                });
                            });
                            ui.add_space(space_sm.y);
                            // Hand
                            let total_width = hand_count as f32 * (card_size.x / 2.0);
                            let cursor_pos = {
                                let cursor = ui.cursor();
                                match self.half {
                                    HalfType::Player => cursor.min,
                                    HalfType::Opponent => {
                                        Pos2::new(cursor.min.x, cursor.max.y - card_size.y)
                                    }
                                }
                            };
                            let start_pos: Pos2 = Pos2::new(
                                (cursor_pos.x + (central_x / 2.0))
                                    - (total_width / 2.0)
                                    - (card_size.x / 4.0),
                                cursor_pos.y,
                            );
                            for i in 0..hand_count {
                                let target = target_hand(i as u8);
                                let has_action = has_action(target);
                                let pos = Pos2::new(
                                    start_pos.x + (i as f32 * (card_size.x / 2.0)),
                                    start_pos.y,
                                );
                                // let id =
                                //     ui.id()
                                //         .with(format!("{}_hand_{}", self.half.id_prefix(), i));
                                let rect = Rect::from_min_size(pos, card_size);
                                ui.place(rect, |ui: &mut Ui| {
                                    let mut ui_card = widgets::Card::new()
                                        .size(card_size)
                                        .corner_radius(card_corner)
                                        .stroke(get_stroke(target));
                                    match self.half {
                                        HalfType::Player => {
                                            let card = &self.state.player_hand[i];
                                            ui_card = ui_card.source(&*card.img_url);
                                        }
                                        HalfType::Opponent => {
                                            ui_card = ui_card.source(widgets::card::BACK_IMG);
                                        }
                                    }
                                    if has_action || self.half == HalfType::Player {
                                        let card_res = ui.add(ui_card.clone());
                                        // Calculate and draw interaction area
                                        let interact_width = if i != hand_count - 1 {
                                            card_size.x / 2.0
                                        } else {
                                            card_size.x
                                        };
                                        let interact_rect = Rect::from_min_size(
                                            pos,
                                            Vec2::new(interact_width, card_size.y),
                                        );
                                        let mut sense = Sense::hover();
                                        if has_action {
                                            sense |= Sense::click();
                                        }
                                        let mut interact_res =
                                            ui.allocate_rect(interact_rect, sense);
                                        if self.half == HalfType::Player {
                                            interact_res = interact_res.on_hover_ui(|ui| {
                                                ui.add(
                                                    ui_card
                                                        .size(card_size_mag)
                                                        .corner_radius(card_corner_mag)
                                                        .stroke(Stroke::NONE),
                                                );
                                            });
                                        }
                                        if has_action && interact_res.clicked() {
                                            apply_action(target, get_action(target).unwrap());
                                        }
                                        card_res
                                    } else {
                                        ui.add(ui_card)
                                    }
                                });
                                // egui::Area::new(id)
                                //     .fixed_pos(pos)
                                //     .movable(false)
                                //     .interactable(false)
                                //     .show(ui.ctx(), |ui| {
                                //         // Purposely no rotation as that's how it'd look when someone else is holding the cards upright
                                //
                                //     });
                            }
                        });
                    });
            })
            .response;
        let half_state = HalfState::load(ui.ctx(), state_id);
        if let Some(mut half_state) = half_state
            && half_state.discard_modal_active
        {
            let modal =
                egui::Modal::new(ui.id().with(format!("{}_discard", self.half.id_prefix())))
                    .frame(egui::Frame::popup(&style).inner_margin(margin_md))
                    .show(ui.ctx(), |ui| {
                        let mut scroll_area = ScrollArea::horizontal()
                            .min_scrolled_width(self.sizes.discard_modal_width)
                            .max_width(self.sizes.discard_modal_width);
                        if half_state.init_modal {
                            scroll_area = scroll_area.horizontal_scroll_offset(0.0);
                            half_state.init_modal = false;
                            HalfState::store(half_state, ui.ctx(), state_id);
                        }
                        scroll_area.show(ui, |ui| {
                            ui.with_layout(Layout::left_to_right(egui::Align::Center), |ui| {
                                for (i, card) in discard.iter().rev().enumerate() {
                                    let target = target_discard_modal(i as u8);
                                    let card = widgets::Card::new()
                                        .source(&*card.img_url)
                                        .size(card_size_mag)
                                        .corner_radius(card_corner_mag)
                                        .stroke(get_stroke(target));
                                    let card_res = ui.add(card);
                                    if has_action(target)
                                        && card_res.interact(Sense::click()).clicked()
                                    {
                                        apply_action(target, get_action(target).unwrap());
                                    }
                                    if i != discard.len() - 1 {
                                        ui.add_space(space_md.y);
                                    }
                                }
                            });
                        });
                    });
            if modal.should_close() {
                half_state.discard_modal_active = false;
                HalfState::store(half_state, ui.ctx(), state_id);
            }
        }
        response
    }
}
