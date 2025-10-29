use crate::game_window::{Sizes, Targeting};
use crate::widgets;
use crossbeam_channel::Sender;
use eframe::epaint::Color32;
use egui::panel::Side;
use egui::{
    Align, Button, Context, Direction, Id, Layout, Margin, Pos2, Rect, Response, ScrollArea, Sense,
    Ui, Vec2, Widget, WidgetWithState,
};
use professor_engine::{Action, GCard, ObservedGameState, Target};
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

pub enum CardAction {
    Decide(Action),
    Target(Targeting),
    None,
}
impl Default for CardAction {
    fn default() -> Self {
        Self::None
    }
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

        let space_xs = self.sizes.space_xs;
        let space_sm = self.sizes.space_sm;
        let space_md = self.sizes.space_md;

        let margin_xs = Margin::from(space_xs);
        let margin_sm = Margin::from(space_sm);
        let margin_md = Margin::from(space_md);

        let pass_size = self.sizes.pass_size;

        let (prize_side, deck_side, v_layout, h_layout, rotation) = match self.half {
            HalfType::Player => (
                Side::Left,
                Side::Right,
                Layout::from_main_dir_and_cross_align(Direction::TopDown, Align::Center),
                Layout::from_main_dir_and_cross_align(Direction::LeftToRight, Align::TOP),
                0.0,
            ),
            HalfType::Opponent => (
                Side::Right,
                Side::Left,
                Layout::from_main_dir_and_cross_align(Direction::BottomUp, Align::Center),
                Layout::from_main_dir_and_cross_align(Direction::RightToLeft, Align::BOTTOM),
                PI,
            ),
        };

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
            Target,
            fn(u8) -> Target,
            fn(u8) -> Target,
            Target,
            fn(u8) -> Target,
            fn(u8) -> Target,
            Target,
        ) = match self.half {
            HalfType::Player => (
                Target::PlayerActive,
                |i: u8| Target::PlayerBench(i),
                |i: u8| Target::PlayerHand(i),
                Target::PlayerDiscard,
                |i: u8| Target::PlayerDiscardModal(i),
                |i: u8| Target::PlayerPrize(i),
                Target::PlayerDeck,
            ),
            HalfType::Opponent => (
                Target::OpponentActive,
                |i: u8| Target::OpponentBench(i),
                |i: u8| Target::OpponentHand(i),
                Target::OpponentDiscard,
                |i: u8| Target::OpponentDiscardModal(i),
                |i: u8| Target::OpponentPrize(i),
                Target::OpponentDeck,
            ),
        };

        // If we have a highlight, we also have an action
        let get_highlight = |target: Target| {
            let targeting = self.targeting.borrow();
            if targeting
                .targets
                .as_ref()
                .and_then(|t| t.get(&target))
                .is_some()
            {
                Some(TARGET_HIGHLIGHT)
            } else if targeting
                .sources
                .as_ref()
                .and_then(|s| s.get(&target))
                .is_some()
            {
                Some(PRIMARY_HIGHLIGHT)
            } else {
                None
            }
        };

        let get_action = |target: Target| {
            let mut targeting = self.targeting.borrow_mut();
            if let Some(action) = targeting.targets.as_mut().and_then(|t| t.remove(&target)) {
                Some(action)
            } else if let Some(action) = targeting.sources.as_mut().and_then(|s| s.remove(&target))
            {
                Some(action)
            } else {
                None
            }
        };

        let apply_action = |target: Target| match get_action(target).unwrap() {
            CardAction::Decide(action) => {
                self.decision_tx.send(action).unwrap();
                self.refresh_actions.set(true);
            }
            CardAction::Target(targeting) => {
                self.targeting.replace(targeting);
            }
            CardAction::None => {
                self.refresh_actions.set(true);
            }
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
                        ui.add_space(space_sm.y);
                        // Prize Cards
                        let prize_frame_width = 2.0 * (card_size.x + space_sm.x) + space_sm.x;
                        let prize_frame_height = 3.0 * (card_size.y + space_sm.y) + space_sm.y;
                        ui.allocate_ui(Vec2::new(prize_frame_width, prize_frame_height), |ui| {
                            egui::Frame::new()
                                .stroke(egui::Stroke::new(1.0, egui::Color32::WHITE))
                                .corner_radius(card_corner)
                                .inner_margin(margin_xs)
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
                                                    .corner_radius(card_corner);
                                                if !taken {
                                                    card = card.source(widgets::card::BACK_IMG)
                                                }
                                                if let Some(color) = get_highlight(target) {
                                                    card =
                                                        card.highlight(true).highlight_color(color);
                                                    let card_res = ui.add(card);
                                                    if card_res.interact(Sense::click()).clicked() {
                                                        apply_action(target);
                                                    }
                                                } else {
                                                    ui.add(card);
                                                }
                                                if j != chunk_len - 1 {
                                                    ui.add_space(space_sm.x);
                                                }
                                            }
                                        });
                                        if i != chunks_len - 1 {
                                            ui.add_space(space_sm.y);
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
                        ui.add_space(space_md.y * 2.0);
                        egui::Frame::new()
                            .stroke(egui::Stroke::new(1.0, egui::Color32::WHITE))
                            .corner_radius(card_corner)
                            .inner_margin(margin_md * 2.0)
                            .show(ui, |ui| {
                                // Deck (Mostly decoration, eventually used for animations)
                                let mut deck_card = widgets::Card::BACK
                                    .rotation(rotation)
                                    .size(card_size)
                                    .corner_radius(card_corner);
                                if let Some(color) = get_highlight(target_deck) {
                                    deck_card = deck_card.highlight(true).highlight_color(color);
                                    let deck_res = ui.add(deck_card);
                                    if deck_res.interact(Sense::click()).clicked() {
                                        apply_action(target_deck);
                                    }
                                } else {
                                    ui.add(deck_card);
                                }
                                ui.add_space(space_sm.y);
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
                                ui.add_space(space_sm.y);
                                // Discard
                                let mut discard_top = widgets::Card::new()
                                    .rotation(rotation)
                                    .size(card_size)
                                    .corner_radius(card_corner);
                                if let Some(top) = discard.first() {
                                    discard_top = discard_top.source(&*top.img_url);
                                }
                                if let Some(color) = get_highlight(target_discard) {
                                    discard_top =
                                        discard_top.highlight(true).highlight_color(color);
                                    let discard_res = ui.add(discard_top);
                                    if discard_res.interact(Sense::click()).clicked() {
                                        apply_action(target_discard);
                                    }
                                } else {
                                    let discard_res = ui.add(discard_top);
                                    if discard_res.interact(Sense::click()).clicked() {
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
                            ui.add_space(space_xs.y);
                            // Active
                            let mut active_card = widgets::Card::new()
                                .rotation(rotation)
                                .size(card_size)
                                .corner_radius(card_corner);
                            if let Some(active) = active {
                                active_card = active_card.source(&*active.base().img_url);
                                let active_clone = active_card.clone();
                                let active_res = if let Some(color) = get_highlight(target_active) {
                                    active_card =
                                        active_card.highlight(true).highlight_color(color);
                                    let res = ui.add(active_clone);
                                    if res.interact(Sense::click()).clicked() {
                                        apply_action(target_active);
                                    }
                                    res
                                } else {
                                    ui.add(active_clone)
                                };
                                active_res.on_hover_ui(|ui| {
                                    ui.add(
                                        active_card
                                            .rotation(0.0)
                                            .size(card_size_mag)
                                            .corner_radius(card_corner_mag),
                                    );
                                });
                            } else {
                                if let Some(color) = get_highlight(target_active) {
                                    active_card =
                                        active_card.highlight(true).highlight_color(color);
                                    let active_res = ui.add(active_card);
                                    if active_res.interact(Sense::click()).clicked() {
                                        apply_action(target_active);
                                    }
                                } else {
                                    ui.add(active_card);
                                }
                            }
                            ui.add_space(space_xs.y);
                            // Bench
                            let bench_len = bench.len();
                            let bench_space_x = space_sm.x;
                            let min_bench_width = (5.0 * card_size.x)
                                + (4.0 * bench_space_x)
                                + (2.0 * space_sm.x)
                                + 2.0; // 2.0 from stroke
                            let calc_bench_width = (bench_len as f32 * card_size.x)
                                + ((bench_len - 1) as f32 * bench_space_x)
                                + (2.0 * space_sm.x)
                                + 2.0;
                            let bench_width = if min_bench_width < calc_bench_width {
                                calc_bench_width
                            } else {
                                min_bench_width
                            };
                            let bench_height = card_size.y + (space_sm.y * 2.0);
                            // println!("bench_width: {bench_width}\ncentral x: {central_x}\nbench space: {}", (central_x - bench_width) / 2.0);
                            ui.with_layout(h_layout, |ui| {
                                ui.add_space((central_x - bench_width) / 2.0);
                                ui.allocate_ui(Vec2::new(bench_width, bench_height), |ui| {
                                    egui::Frame::new()
                                        .stroke(egui::Stroke::new(1.0, egui::Color32::WHITE))
                                        .corner_radius(card_corner)
                                        .inner_margin(margin_sm)
                                        .show(ui, |ui| {
                                            for (i, pokemon) in bench.iter().enumerate() {
                                                let mut card = widgets::Card::new()
                                                    .rotation(rotation)
                                                    .size(card_size)
                                                    .corner_radius(card_corner);
                                                let target = target_bench(i as u8);
                                                match pokemon {
                                                    Some(pokemon) => {
                                                        card =
                                                            card.source(&*pokemon.base().img_url);
                                                        let card_clone = card.clone();
                                                        let res = if let Some(color) =
                                                            get_highlight(target)
                                                        {
                                                            card = card
                                                                .highlight(true)
                                                                .highlight_color(color);
                                                            let res = ui.add(card);
                                                            if res
                                                                .interact(Sense::click())
                                                                .clicked()
                                                            {
                                                                apply_action(target);
                                                            }
                                                            res
                                                        } else {
                                                            ui.add(card)
                                                        };
                                                        res.on_hover_ui(|ui| {
                                                            ui.add(
                                                                card_clone
                                                                    .rotation(0.0)
                                                                    .size(card_size_mag)
                                                                    .corner_radius(card_corner_mag),
                                                            );
                                                        });
                                                    }
                                                    None => {
                                                        if let Some(color) = get_highlight(target) {
                                                            card = card
                                                                .highlight(true)
                                                                .highlight_color(color);
                                                            let res = ui.add(card);
                                                            if res
                                                                .interact(Sense::click())
                                                                .clicked()
                                                            {
                                                                apply_action(target);
                                                            }
                                                        } else {
                                                            ui.add(card);
                                                        }
                                                    }
                                                }
                                                if i != bench_len - 1 {
                                                    ui.add_space(bench_space_x);
                                                }
                                            }
                                        });
                                });
                            });
                            ui.add_space(space_xs.y);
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
                                let pos = Pos2::new(
                                    start_pos.x + (i as f32 * (card_size.x / 2.0)),
                                    start_pos.y,
                                );
                                let id =
                                    ui.id()
                                        .with(format!("{}_hand_{}", self.half.id_prefix(), i));
                                egui::Area::new(id)
                                    .fixed_pos(pos)
                                    .movable(false)
                                    .interactable(false)
                                    .show(ui.ctx(), |ui| {
                                        // Purposely no rotation as that's how it'd look when someone else is holding the cards upright
                                        let target = target_hand(i as u8);
                                        match self.half {
                                            HalfType::Player => {
                                                let card = &self.state.player_hand[i];
                                                let mut ui_card = widgets::Card::new()
                                                    .source(&*card.img_url)
                                                    .size(card_size)
                                                    .corner_radius(card_corner);
                                                let mut has_action = false;
                                                if let Some(color) = get_highlight(target) {
                                                    ui_card = ui_card
                                                        .highlight(true)
                                                        .highlight_color(color);
                                                    has_action = true;
                                                }
                                                ui.add(ui_card);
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
                                                let interact_res =
                                                    ui.allocate_rect(interact_rect, sense);
                                                let interact_res = interact_res.on_hover_ui(|ui| {
                                                    ui.add(
                                                        widgets::Card::new()
                                                            .source(&*card.img_url)
                                                            .size(card_size_mag)
                                                            .corner_radius(card_corner_mag),
                                                    );
                                                });
                                                if has_action && interact_res.clicked() {
                                                    apply_action(target);
                                                }
                                            }
                                            HalfType::Opponent => {
                                                let mut card = widgets::Card::BACK
                                                    .size(card_size)
                                                    .corner_radius(card_corner);
                                                if let Some(color) = get_highlight(target) {
                                                    card =
                                                        card.highlight(true).highlight_color(color);
                                                    let card_res = ui.add(card);
                                                    if card_res.interact(Sense::click()).clicked() {
                                                        apply_action(target);
                                                    }
                                                } else {
                                                    ui.add(card);
                                                }
                                            }
                                        }
                                    });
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
                    .frame(egui::Frame::popup(&style).inner_margin(margin_sm))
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
                                for (i, card) in discard.iter().enumerate() {
                                    let mut card = widgets::Card::new()
                                        .source(&*card.img_url)
                                        .size(card_size_mag)
                                        .corner_radius(card_corner_mag);
                                    let target = target_discard_modal(i as u8);
                                    if let Some(color) = get_highlight(target) {
                                        card = card.highlight(true).highlight_color(color);
                                        let card_res = ui.add(card);
                                        if card_res.interact(Sense::click()).clicked() {
                                            apply_action(target);
                                        }
                                    } else {
                                        ui.add(card);
                                    }
                                    if i != discard.len() - 1 {
                                        ui.add_space(space_sm.y);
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
