use crate::game_window::Sizes;
use crate::widgets;
use egui::panel::Side;
use egui::{
    Align, Button, Context, Direction, Id, Layout, Margin, Pos2, Rect, Response, ScrollArea, Sense,
    Ui, Vec2, Widget, WidgetWithState,
};
use professor_engine::{GCard, ObservedGameState};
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

pub struct CardMod<'a> {
    modify_card: Option<Box<dyn (FnOnce(widgets::Card) -> widgets::Card) + 'a>>,
    on_click: Option<Box<dyn FnOnce() + 'a>>,
}

impl<'a> CardMod<'a> {
    pub fn new() -> Self {
        Self {
            modify_card: None,
            on_click: None,
        }
    }
    pub fn with_modify(
        mut self,
        modify_card: impl FnOnce(widgets::Card) -> widgets::Card + 'a,
    ) -> Self {
        self.modify_card = Some(Box::from(modify_card));
        self
    }
    pub fn with_click(mut self, on_click: impl FnOnce() + 'a) -> Self {
        self.on_click = Some(Box::from(on_click));
        self
    }
}

pub struct BoardHalf<'a> {
    half: HalfType,
    state: &'a ObservedGameState,
    sizes: &'a Sizes,
    active_mod: Option<CardMod<'a>>,
    bench_mods: Option<Vec<Option<CardMod<'a>>>>,
    hand_mods: Option<Vec<Option<CardMod<'a>>>>,
    discard_mod: Option<CardMod<'a>>,
    discard_modal_mods: Option<Vec<Option<CardMod<'a>>>>,
    deck_mod: Option<CardMod<'a>>,
    prize_mods: Option<Vec<Option<CardMod<'a>>>>,
    pass_click: Option<Box<dyn FnOnce() + 'a>>,
}

impl<'a> BoardHalf<'a> {
    pub fn new(half_type: HalfType, state: &'a ObservedGameState, sizes: &'a Sizes) -> Self {
        Self {
            half: half_type,
            state,
            sizes,
            active_mod: None,
            bench_mods: None,
            hand_mods: None,
            discard_mod: None,
            discard_modal_mods: None,
            deck_mod: None,
            prize_mods: None,
            pass_click: None,
        }
    }

    pub fn with_active_mod(mut self, active_mod: Option<CardMod<'a>>) -> Self {
        self.active_mod = active_mod;
        self
    }
    pub fn with_bench_mods(mut self, bench_mods: Option<Vec<Option<CardMod<'a>>>>) -> Self {
        self.bench_mods = bench_mods;
        self
    }
    pub fn with_hand_mods(mut self, hand_mods: Option<Vec<Option<CardMod<'a>>>>) -> Self {
        self.hand_mods = hand_mods;
        self
    }
    pub fn with_discard_mod(mut self, discard_mod: Option<CardMod<'a>>) -> Self {
        self.discard_mod = discard_mod;
        self
    }
    pub fn with_discard_modal_mods(
        mut self,
        discard_mods: Option<Vec<Option<CardMod<'a>>>>,
    ) -> Self {
        self.discard_modal_mods = discard_mods;
        self
    }
    pub fn with_deck_mod(mut self, deck_mod: Option<CardMod<'a>>) -> Self {
        self.deck_mod = deck_mod;
        self
    }
    pub fn with_prize_mods(mut self, prize_mods: Option<Vec<Option<CardMod<'a>>>>) -> Self {
        self.prize_mods = prize_mods;
        self
    }
    pub fn with_pass_click(mut self, pass_click: Option<impl FnOnce() + 'a>) -> Self {
        self.pass_click = pass_click.map(|f| Box::from(f) as _);
        self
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
                                    let mut prize_mods = self.prize_mods;
                                    for (i, chunk) in chunks.enumerate() {
                                        ui.with_layout(h_layout, |ui| {
                                            let chunk_len = chunk.len();
                                            for (j, taken) in chunk.iter().enumerate() {
                                                let idx = (i * 2) + j;
                                                let mut card = widgets::Card::new()
                                                    .rotation(rotation)
                                                    .size(card_size)
                                                    .corner_radius(card_corner);
                                                if !taken {
                                                    card = card.source(widgets::card::BACK_IMG)
                                                }
                                                let card_mod: Option<CardMod> =
                                                    prize_mods.as_mut().and_then(|m| {
                                                        m.get_mut(idx).and_then(|c| c.take())
                                                    });
                                                let (modify_card, on_click) = card_mod
                                                    .map(|c| (c.modify_card, c.on_click))
                                                    .unwrap_or((None, None));
                                                if let Some(modify_card) = modify_card {
                                                    card = modify_card(card);
                                                }
                                                let card_res = ui.add(card);
                                                if let Some(on_click) = on_click
                                                    && card_res.interact(Sense::click()).clicked()
                                                {
                                                    on_click();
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
                                let (deck_modify, deck_click) = self
                                    .deck_mod
                                    .map(|c| (c.modify_card, c.on_click))
                                    .unwrap_or((None, None));
                                let mut deck_card = widgets::Card::BACK
                                    .rotation(rotation)
                                    .size(card_size)
                                    .corner_radius(card_corner);
                                if let Some(modify_card) = deck_modify {
                                    deck_card = modify_card(deck_card);
                                }
                                let deck_res = ui.add(deck_card);
                                if let Some(on_click) = deck_click
                                    && deck_res.interact(Sense::click()).clicked()
                                {
                                    on_click();
                                }
                                ui.add_space(space_sm.y);
                                // Pass button
                                match self.half {
                                    HalfType::Player => {
                                        ui.add_enabled_ui(self.pass_click.is_some(), |ui| {
                                            let pass_res = ui.add_sized(
                                                Vec2::new(card_size.x, pass_size),
                                                Button::new("Pass").corner_radius(card_corner),
                                            );
                                            if let Some(pass_click) = self.pass_click
                                                && pass_res.clicked()
                                            {
                                                pass_click();
                                            }
                                        });
                                    }
                                    HalfType::Opponent => {
                                        ui.add_space(pass_size);
                                    }
                                }
                                ui.add_space(space_sm.y);
                                // Discard
                                let (discard_modify, discard_click) = self
                                    .discard_mod
                                    .map(|c| (c.modify_card, c.on_click))
                                    .unwrap_or((None, None));
                                let mut discard_top = widgets::Card::new()
                                    .rotation(rotation)
                                    .size(card_size)
                                    .corner_radius(card_corner);
                                if let Some(top) = discard.first() {
                                    discard_top = discard_top.source(&*top.img_url);
                                }
                                if let Some(modify_card) = discard_modify {
                                    discard_top = modify_card(discard_top);
                                }
                                let discard_res = ui.add(discard_top);
                                if !discard.is_empty()
                                    && discard_res.interact(Sense::click()).clicked()
                                {
                                    if let Some(on_click) = discard_click {
                                        on_click();
                                    } else {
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
                            let (active_modify, active_click) = self
                                .active_mod
                                .map(|c| (c.modify_card, c.on_click))
                                .unwrap_or((None, None));
                            let mut active_card = widgets::Card::new()
                                .rotation(rotation)
                                .size(card_size)
                                .corner_radius(card_corner);
                            let active_res = if let Some(active) = active {
                                active_card = active_card.source(&*active.base().img_url);
                                let mut active_clone = active_card.clone();
                                if let Some(modify_card) = active_modify {
                                    active_clone = modify_card(active_clone);
                                }
                                ui.add(active_clone).on_hover_ui(|ui| {
                                    ui.add(
                                        active_card
                                            .rotation(0.0)
                                            .size(card_size_mag)
                                            .corner_radius(card_corner_mag),
                                    );
                                })
                            } else {
                                if let Some(modify_card) = active_modify {
                                    active_card = modify_card(active_card);
                                }
                                ui.add(active_card)
                            };
                            if let Some(on_click) = active_click
                                && active_res.interact(Sense::click()).clicked()
                            {
                                on_click();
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
                                            let mut bench_mods = self.bench_mods;
                                            for (i, pokemon) in bench.iter().enumerate() {
                                                let card_mod: Option<CardMod> =
                                                    bench_mods.as_mut().and_then(|m| {
                                                        m.get_mut(i).and_then(|c| c.take())
                                                    });
                                                let (modify_card, on_click) = card_mod
                                                    .map(|c| (c.modify_card, c.on_click))
                                                    .unwrap_or((None, None));
                                                let mut card = widgets::Card::new()
                                                    .rotation(rotation)
                                                    .size(card_size)
                                                    .corner_radius(card_corner);
                                                let card_res = match pokemon {
                                                    Some(pokemon) => {
                                                        card =
                                                            card.source(&*pokemon.base().img_url);
                                                        let mut card_clone = card.clone();
                                                        if let Some(modify_card) = modify_card {
                                                            card_clone = modify_card(card_clone);
                                                        }
                                                        ui.add(card_clone).on_hover_ui(|ui| {
                                                            ui.add(
                                                                card.rotation(0.0)
                                                                    .size(card_size_mag)
                                                                    .corner_radius(card_corner_mag),
                                                            );
                                                        })
                                                    }
                                                    None => {
                                                        if let Some(modify_card) = modify_card {
                                                            card = modify_card(card);
                                                        }
                                                        ui.add(card)
                                                    }
                                                };
                                                if let Some(on_click) = on_click
                                                    && card_res.interact(Sense::click()).clicked()
                                                {
                                                    on_click();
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
                            let mut hand_mods = self.hand_mods;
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
                                        let card_mod: Option<CardMod> = hand_mods
                                            .as_mut()
                                            .and_then(|m| m.get_mut(i).and_then(|c| c.take()));
                                        let (modify_card, on_click) = card_mod
                                            .map(|c| (c.modify_card, c.on_click))
                                            .unwrap_or((None, None));
                                        // Purposely no rotation as that's how it'd look when someone else is holding the cards upright
                                        match self.half {
                                            HalfType::Player => {
                                                let card = &self.state.player_hand[i];
                                                let mut ui_card = widgets::Card::new()
                                                    .source(&*card.img_url)
                                                    .size(card_size)
                                                    .corner_radius(card_corner);
                                                if let Some(modify_card) = modify_card {
                                                    ui_card = modify_card(ui_card);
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
                                                if on_click.is_some() {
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
                                                if let Some(on_click) = on_click
                                                    && interact_res.clicked()
                                                {
                                                    on_click();
                                                }
                                            }
                                            HalfType::Opponent => {
                                                let mut card = widgets::Card::BACK
                                                    .size(card_size)
                                                    .corner_radius(card_corner);
                                                if let Some(modify_card) = modify_card {
                                                    card = modify_card(card);
                                                }
                                                let card_res = ui.add(card);
                                                if let Some(on_click) = on_click
                                                    && card_res.interact(Sense::click()).clicked()
                                                {
                                                    on_click();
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
                                let mut discard_mods = self.discard_modal_mods;
                                for (i, card) in discard.iter().enumerate() {
                                    let card_mod: Option<CardMod> = discard_mods
                                        .as_mut()
                                        .and_then(|m| m.get_mut(i).and_then(|c| c.take()));
                                    let (modify_card, on_click) = card_mod
                                        .map(|c| (c.modify_card, c.on_click))
                                        .unwrap_or((None, None));
                                    let mut card = widgets::Card::new()
                                        .source(&*card.img_url)
                                        .size(card_size_mag)
                                        .corner_radius(card_corner_mag);
                                    if let Some(modify_card) = modify_card {
                                        card = modify_card(card);
                                    }
                                    let card_res = ui.add(card);
                                    if let Some(on_click) = on_click
                                        && card_res.interact(Sense::click()).clicked()
                                    {
                                        on_click();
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
