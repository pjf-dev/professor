use crate::actions::{Action, AttackChoice, ChoiceSpec, PokemonTarget};
use crate::agent::PlayerAgent;
use crate::game_state::{GPokemon, GameState, PlayerState};
use crate::step_result::{ActiveDiff, BenchDiff, CardVecDiff, Diff, PokemonDiff, StepResult};
use crate::{GCard, GEnergy, GTrainer};
use professor_core::{
    Card, CardData, EffectAction, EffectCondition, EffectTarget, EffectTiming, Energy, EnergyType,
    PlayerID, PlayerTarget, PokemonAttribute, PokemonEffectTarget, PokemonStage, PokemonTargetSpec,
    SharedCard, StatusFlags, TrainerType,
};
use rand::Rng;
use std::collections::{HashMap, VecDeque};

// #[cfg(not(feature = "multi-thread"))]
// type CardDB = std::rc::Rc<professor_core::CardDB>;
// #[cfg(feature = "multi-thread")]
// type CardDB = std::sync::Arc<professor_core::CardDB>;

pub struct Game {
    state: GameState,
    choices: Vec<ChoiceSpec>,
    choice_queue: VecDeque<Vec<ChoiceSpec>>,
}

impl Game {
    //card_db: &'a CardDB,
    pub fn new(p1_deck: [SharedCard; 60], p2_deck: [SharedCard; 60]) -> Self {
        // TODO: Deck validation
        let p1_state = PlayerState::new(p1_deck);
        let p2_state = PlayerState::new(p2_deck);
        Self {
            state: GameState::new(p1_state, p2_state),
            choices: Vec::new(),
            choice_queue: VecDeque::new(),
        }
    }

    /// ## Start game loop:
    ///   - Setup
    ///   - Get legal moves for current player
    ///   - Ask agent to decide move
    ///   - Call step function with agents choice <-- most important stuff is here
    ///   - Update agent w/ step result
    ///   - Repeat until game over
    pub fn run(
        mut self,
        mut p1_agent: impl PlayerAgent,
        mut p2_agent: impl PlayerAgent,
        mut rng: impl Rng,
    ) -> Option<PlayerID> {
        let mut agents: [&mut dyn PlayerAgent; 2] = [&mut p1_agent, &mut p2_agent];

        let mut first_turn = true;
        if self.setup(&mut agents, &mut rng) {
            // Start game loop
            loop {
                // This is literally the whole game loop
                // Get choices -> Agent decides -> Call step function -> Update agent w/ result -> Repeat
                let turn = self.state.turn;
                let pid = turn as usize;
                let opp = pid ^ 1;
                // Save for later checking
                self.choices = if let Some(choices) = self.choice_queue.pop_front() {
                    choices
                } else {
                    self.get_choices()
                };
                let action = agents[pid].decide(&self.choices);
                let result = self.step(action, &mut agents, &mut rng);
                match result {
                    StepResult::PlayerMulligan(_) | StepResult::OpponentMulligan(_) => {} // Should never be reported by game::step
                    StepResult::Update(diff) => {
                        // Update without changing turn
                        let sanitized = diff.iter().map(|diff| diff.sanitize()).collect();
                        agents[pid].update(StepResult::Update(diff));
                        agents[opp].update(StepResult::Update(sanitized));
                    }
                    StepResult::Success(diff) => {
                        let sanitized = diff.iter().map(|diff| diff.sanitize()).collect();
                        agents[pid].update(StepResult::Success(diff));
                        agents[opp].update(StepResult::Success(sanitized));

                        // Switch to next player
                        self.state.turn = self.state.turn.invert();
                        let pid = self.state.turn as usize;
                        let opp = pid ^ 1;
                        let player = &mut self.state.player_state[pid];
                        // Reset turn flags
                        player.reset_turn_flags();
                        // Clear evolved flags on all Pokemon
                        if !first_turn {
                            // don't clear on first turn switch
                            if let Some(active) = &mut player.active_pokemon {
                                active.evolved = false;
                            }
                            for bench_pokemon in &mut player.bench.iter_mut().flatten() {
                                bench_pokemon.evolved = false;
                            }
                        } else {
                            first_turn = false;
                        }

                        // Draw a card at start of turn
                        if !player.deck.is_empty() {
                            let diff = player.draw(1);
                            agents[opp].update(StepResult::Update(vec![diff.sanitize()]));
                            agents[pid].update(StepResult::Update(vec![diff]));
                        } else {
                            // No cards to draw - opponent wins
                            let result = StepResult::End(Some(false));
                            agents[pid].update(result);
                            agents[opp].update(StepResult::End(Some(true)));
                            return Some(turn.invert());
                        }
                    }
                    StepResult::End(winner) => {
                        agents[pid].update(result);
                        // need to flip since StepResult is in perspective of current player
                        agents[opp].update(StepResult::End(winner.map(|winner| !winner)));
                        return winner.map(|winner| if winner { turn } else { turn.invert() });
                    }
                    StepResult::Rejected => agents[pid].update(result), // Only update player agent whose action got rejected
                }
            }
        } else {
            None
        }
    }

    /// ## Initialize game by:
    ///   - Flip coin to decide who goes first
    ///   - Shuffle decks
    ///   - Draw 7 cards (each player)
    ///   - Check for basic Pokemon, if none, reshuffle and note down for mulligan rule
    ///   - Display mulliaganed hands to players
    ///   - Determine mulligan draw and execute
    ///   - Determine starter active pokemon
    ///   - Update players with game state
    fn setup(&mut self, agents: &mut [&mut dyn PlayerAgent; 2], rng: &mut impl Rng) -> bool {
        if self.state.started {
            return false; // Maybe throw an error instead
        }

        // "Flip coin" deciding first player | TODO: Allow winner choice of who goes first
        self.state.turn = if rng.random::<bool>() {
            PlayerID::P1
        } else {
            PlayerID::P2
        };
        // Initially shuffle and draw cards for both players, noting mulligans
        let (p1_hand_diff, p1_mulligans) = self.state.player_state[0].init_draw_and_check(rng);
        let (p2_hand_diff, p2_mulligans) = self.state.player_state[1].init_draw_and_check(rng);

        // Draw prize cards from deck
        self.state.player_state[0].prize_cards = self.state.player_state[0]
            .deck
            .drain(0..6)
            .map(|c| Some(c))
            .collect();
        self.state.player_state[1].prize_cards = self.state.player_state[1]
            .deck
            .drain(0..6)
            .map(|c| Some(c))
            .collect();

        // Update agents with their hands and mulligans
        let p1_hand_sanitized = p1_hand_diff.sanitize();
        agents[0].update(StepResult::Update(vec![p1_hand_diff]));
        agents[1].update(StepResult::Update(vec![p1_hand_sanitized]));

        let p2_hand_sanitized = p2_hand_diff.sanitize();
        agents[1].update(StepResult::Update(vec![p2_hand_diff]));
        agents[0].update(StepResult::Update(vec![p2_hand_sanitized]));

        // determine draws, negative indicates p1 draws, positive indicates p2 draws
        let draws: isize = p1_mulligans.len() as isize - p2_mulligans.len() as isize;

        // Display mulliganed hands to both players
        if !p1_mulligans.is_empty() {
            agents[0].update(StepResult::PlayerMulligan(p1_mulligans.clone()));
            agents[1].update(StepResult::OpponentMulligan(p1_mulligans));
        }
        if !p2_mulligans.is_empty() {
            agents[1].update(StepResult::PlayerMulligan(p2_mulligans.clone()));
            agents[0].update(StepResult::OpponentMulligan(p2_mulligans));
        }
        // Request draws for player with least mulligans
        if draws != 0 {
            let mut pid: usize = 0;
            let draws = if draws.is_negative() {
                -draws
            } else {
                pid = 1;
                draws
            } as u8;
            let choice = vec![ChoiceSpec::Draw(0, draws)];
            loop {
                let action = agents[pid].decide(&choice);
                if let Action::Draw(n) = action
                    && n <= draws
                {
                    let diff = self.state.player_state[pid].draw(n);
                    agents[pid ^ 1].update(StepResult::Update(vec![diff.sanitize()]));
                    agents[pid].update(StepResult::Update(vec![diff]));
                    break;
                } else if let Action::Panic = action {
                    return false;
                } else {
                    agents[pid].update(StepResult::Rejected);
                } // continue looping until proper action is taken
            }
        }

        let init_hand_lens = [
            self.state.player_state[0].hand.len(),
            self.state.player_state[1].hand.len(),
        ];
        // Choose initial active & benched pokemon
        for (i, agent) in agents.iter_mut().enumerate() {
            let player = &mut self.state.player_state[i];
            let basic_pokemon_indices = player.find_basic_pokemon_in_hand(); // Never empty due to initial draw check
            let choice = vec![ChoiceSpec::PlayStarterPokemon {
                hand_indices: basic_pokemon_indices.clone(),
            }];
            loop {
                // Loop until valid choice is made
                let action = agent.decide(&choice);
                if let Action::PlayStarterPokemon { hand_index } = action
                    && basic_pokemon_indices.contains(&hand_index)
                {
                    // Todo: Faster removal
                    let base = player.hand.remove(hand_index as usize);
                    let g_pokemon = GPokemon::new(base); // Should always be some() from earlier checks
                    player.active_pokemon = g_pokemon.clone();
                    // update player with new active, opponent updated later
                    agent.update(StepResult::Success(vec![
                        Diff::PlayerActive(ActiveDiff::Added(g_pokemon.unwrap())),
                        Diff::PlayerHand(CardVecDiff::Removed(vec![hand_index as usize])),
                    ]));
                    break;
                } else if let Action::Panic = action {
                    return false;
                } else {
                    agent.update(StepResult::Rejected)
                }
            }
            // choose benched (if available)
            let mut choices: Option<Vec<ChoiceSpec>> = None;
            // refresh pokémon indices due to picking a card earlier
            let mut basic_pokemon_indices = player.find_basic_pokemon_in_hand();
            while !basic_pokemon_indices.is_empty() && !player.bench_full() {
                if choices.is_none() {
                    choices = Some(vec![
                        ChoiceSpec::PlayBasicPokemon {
                            hand_indices: basic_pokemon_indices.clone(),
                            bench_slots_available: player.available_bench_slots(),
                        },
                        ChoiceSpec::Pass, // can choose to not bench any
                    ]);
                }
                let action = agent.decide(choices.as_ref().unwrap()); // Safe unwrap since we always set choices if none
                if is_valid_action(choices.as_ref().unwrap(), &action) {
                    match action {
                        Action::Pass => break, // do nothing and continue to next part of setup
                        Action::PlayBasicPokemon {
                            hand_index,
                            bench_index,
                        } => {
                            let base = player.hand.remove(hand_index as usize);
                            basic_pokemon_indices
                                .remove(basic_pokemon_indices.binary_search(&hand_index).unwrap());
                            let g_pokemon = GPokemon::new(base).unwrap();
                            // Update player with new bench, opponent updated later
                            player.bench[bench_index as usize] = Some(g_pokemon.clone());
                            agent.update(StepResult::Success(vec![
                                Diff::PlayerBench(BenchDiff::Added(
                                    bench_index as usize,
                                    g_pokemon,
                                )),
                                Diff::PlayerHand(CardVecDiff::Removed(vec![hand_index as usize])),
                            ]));
                            choices = None;
                            basic_pokemon_indices = player.find_basic_pokemon_in_hand(); // refresh again
                        }
                        Action::Panic => return false,
                        _ => agent.update(StepResult::Rejected), // Continue looping
                    }
                }
            }
        }

        // Update agents with opponents active Pokemon, bench, and hand size
        for (i, agent) in agents.iter_mut().enumerate() {
            let opponent = &self.state.player_state[i ^ 1];
            let mut diffs = Vec::with_capacity(opponent.bench.len() + 1);
            diffs.push(Diff::OpponentActive(ActiveDiff::Added(
                opponent.active_pokemon.clone().unwrap(),
            )));
            opponent
                .bench
                .iter()
                .enumerate()
                .for_each(|(bench_index, card)| {
                    if let Some(card) = card {
                        diffs.push(Diff::OpponentBench(BenchDiff::Added(
                            bench_index,
                            card.clone(),
                        )))
                    }
                });
            let hand_len_diff = init_hand_lens[i ^ 1] - opponent.hand.len();
            diffs.push(Diff::OpponentHand(-(hand_len_diff as i8)));
            agent.update(StepResult::Update(diffs));
        }

        // Initial draw
        let pid = self.state.turn as usize;
        let draw_diff = self.state.player_state[pid].draw(1);
        agents[pid ^ 1].update(StepResult::Update(vec![draw_diff.sanitize()]));
        agents[pid].update(StepResult::Update(vec![draw_diff]));
        // First player cannot play a supporter on their first turn
        self.state.player_state[pid].played_supporter = true;

        self.state.started = true;
        true
    }

    fn step(
        &mut self,
        action: Action,
        agents: &mut [&mut dyn PlayerAgent; 2],
        rng: &mut impl Rng,
    ) -> StepResult {
        // Validate action is in current choices
        if !is_valid_action(&self.choices, &action) {
            return StepResult::Rejected;
        }

        let pid = self.state.turn as usize;
        let mut diffs = Vec::new();

        match action {
            Action::PlayBasicPokemon {
                hand_index,
                bench_index,
            } => {
                let player = &mut self.state.player_state[pid];
                let available_bench_slots = player.available_bench_slots();
                if hand_index as usize >= player.hand.len()
                    || !available_bench_slots.contains(&bench_index)
                {
                    return StepResult::Rejected;
                }
                let card = &player.hand[hand_index as usize];

                if let Some(g_pokemon) = GPokemon::new(card.clone()) {
                    player.hand.remove(hand_index as usize);
                    player.bench[bench_index as usize] = Some(g_pokemon.clone());
                    diffs.push(Diff::PlayerHand(CardVecDiff::Removed(vec![
                        hand_index as usize,
                    ])));
                    diffs.push(Diff::PlayerBench(BenchDiff::Added(
                        bench_index as usize,
                        g_pokemon,
                    )));
                } else {
                    return StepResult::Rejected;
                }
            }

            Action::EvolvePokemon {
                hand_index,
                target_pokemon: target_spec,
            } => {
                let player = &mut self.state.player_state[pid];
                if hand_index as usize >= player.hand.len() {
                    return StepResult::Rejected;
                }

                // Validate evolution before getting mutable reference (inline to avoid borrow conflict)
                let can_evolve = if let CardData::Pokemon(evolution_pokemon) =
                    &player.hand[hand_index as usize].data
                {
                    if let Some(evolves_from) = &evolution_pokemon.evolves_from {
                        match &target_spec {
                            PokemonTarget::PlayerActive => {
                                if let Some(active) = &player.active_pokemon {
                                    active.base().name == *evolves_from && !active.evolved
                                } else {
                                    false
                                }
                            }
                            PokemonTarget::PlayerBench(idx) => {
                                if let Some(Some(bench_poke)) = player.bench.get(*idx as usize) {
                                    bench_poke.base().name == *evolves_from && !bench_poke.evolved
                                } else {
                                    false
                                }
                            }
                            _ => false,
                        }
                    } else {
                        false
                    }
                } else {
                    false
                };

                if !can_evolve {
                    return StepResult::Rejected;
                }

                // Now get mutable reference to target Pokemon
                let target = match &target_spec {
                    PokemonTarget::PlayerActive => player.active_pokemon.as_mut(),
                    PokemonTarget::PlayerBench(idx) => {
                        player.bench.get_mut(*idx as usize).and_then(|p| p.as_mut())
                    }
                    _ => None,
                };

                if let Some(target_pokemon) = target {
                    // Remove card from hand
                    let card = player.hand.remove(hand_index as usize);
                    diffs.push(Diff::PlayerHand(CardVecDiff::Removed(vec![
                        hand_index as usize,
                    ])));

                    // Update Pokemon
                    if let Some(pokemon_diff) = target_pokemon.evolve(card) {
                        let pokemon_diffs = vec![pokemon_diff];

                        match target_spec {
                            PokemonTarget::PlayerActive => {
                                diffs.push(Diff::PlayerActive(ActiveDiff::Changed(pokemon_diffs)));
                            }
                            PokemonTarget::PlayerBench(idx) => {
                                diffs.push(Diff::PlayerBench(BenchDiff::Changed(
                                    idx as usize,
                                    pokemon_diffs,
                                )));
                            }
                            _ => {}
                        }
                    } else {
                        return StepResult::Rejected;
                    }
                } else {
                    return StepResult::Rejected;
                }
            }

            Action::SetActiveFromBench { bench_index } => {
                let player = &mut self.state.player_state[pid];
                match player.active_pokemon {
                    Some(_) => return StepResult::Rejected,
                    None => {
                        if bench_index >= player.bench.len() as u8 {
                            return StepResult::Rejected;
                        }
                        let new_active = player
                            .bench
                            .get_mut(bench_index as usize)
                            .unwrap()
                            .take()
                            .unwrap();
                        player.active_pokemon = Some(new_active);
                        diffs.push(Diff::PlayerBench(BenchDiff::Removed(bench_index as usize)));
                        diffs.push(Diff::PlayerActive(ActiveDiff::Added(
                            player.active_pokemon.clone().unwrap(),
                        )));
                    }
                }
            }

            Action::AttachEnergy {
                hand_index,
                target_pokemon: target_spec,
            } => {
                let player = &mut self.state.player_state[pid];
                if player.played_energy || hand_index as usize >= player.hand.len() {
                    return StepResult::Rejected;
                }

                if let CardData::Energy(_) = &player.hand[hand_index as usize].data {
                    let target = match &target_spec {
                        PokemonTarget::PlayerActive => player.active_pokemon.as_mut(),
                        PokemonTarget::PlayerBench(idx) => {
                            player.bench.get_mut(*idx as usize).and_then(|p| p.as_mut())
                        }
                        _ => None,
                    };

                    if let Some(target_poke) = target {
                        let energy = GEnergy::new(player.hand.remove(hand_index as usize)).unwrap();
                        target_poke.attached_energy.push(energy.clone());
                        player.played_energy = true;

                        diffs.push(Diff::PlayerHand(CardVecDiff::Removed(vec![
                            hand_index as usize,
                        ])));

                        let pokemon_diff = vec![PokemonDiff::EnergyAttached(energy)];
                        match target_spec {
                            PokemonTarget::PlayerActive => {
                                diffs.push(Diff::PlayerActive(ActiveDiff::Changed(pokemon_diff)));
                            }
                            PokemonTarget::PlayerBench(idx) => {
                                diffs.push(Diff::PlayerBench(BenchDiff::Changed(
                                    idx as usize,
                                    pokemon_diff,
                                )));
                            }
                            _ => {}
                        }
                    } else {
                        return StepResult::Rejected;
                    }
                } else {
                    return StepResult::Rejected;
                }
            }

            Action::PlayItem { hand_index }
            | Action::PlaySupporter { hand_index }
            | Action::PlayStadium { hand_index } => {
                let hand_index = hand_index as usize;
                if hand_index >= self.state.player_state[pid].hand.len() {
                    return StepResult::Rejected;
                }

                let card = self.state.player_state[pid]
                    .hand
                    .extract_if(hand_index..=hand_index, |card| {
                        if let CardData::Trainer(trainer) = &card.data
                            && trainer.r#type != TrainerType::Tool
                        {
                            return true;
                        }
                        false
                    })
                    .next();

                // Set played flag
                if let Some(card) = card {
                    let CardData::Trainer(trainer) = &card.data else {
                        unreachable!()
                    };
                    // early update of removal
                    let rm_diff = Diff::PlayerHand(CardVecDiff::Removed(vec![hand_index]));
                    agents[pid ^ 1].update(StepResult::Update(vec![rm_diff.sanitize()]));
                    agents[pid].update(StepResult::Update(vec![rm_diff]));
                    // let player = &mut self.state.player_state[pid];
                    let (player, opponent) = {
                        let states = self.state.player_state.split_first_mut().unwrap();
                        match self.state.turn {
                            PlayerID::P1 => (states.0, &mut states.1[0]),
                            PlayerID::P2 => (&mut states.1[0], states.0),
                        }
                    };
                    match trainer.r#type {
                        professor_core::TrainerType::Supporter
                        | professor_core::TrainerType::Item => {
                            if trainer.r#type == professor_core::TrainerType::Supporter {
                                if player.played_supporter {
                                    return StepResult::Rejected;
                                } else {
                                    player.played_supporter = true;
                                }
                            }
                            // TODO: Execute effect
                            for effect in &trainer.effects {
                                if effect.timing == EffectTiming::Immediate {
                                    match &effect.condition {
                                        EffectCondition::DiscardFromHand(
                                            _quantity,
                                            _valid_targets,
                                        ) => {
                                            // TODO: Fulfill condition
                                        }
                                        EffectCondition::None => {}
                                    }
                                    // Execute actions on target
                                    for action in &effect.body {
                                        match action {
                                            EffectAction::Draw(n) => {
                                                match &effect.target {
                                                    EffectTarget::Player(target_player) => {
                                                        let (p_draw, o_draw) = match target_player {
                                                            PlayerTarget::PlayerSelf => {
                                                                (true, false)
                                                            }
                                                            PlayerTarget::Opponent => (false, true),
                                                            PlayerTarget::Both => (true, true),
                                                        };
                                                        if p_draw {
                                                            diffs.push(player.draw(*n));
                                                        }
                                                        if o_draw {
                                                            let opp_diff = opponent.draw(*n);
                                                            diffs.push(opp_diff.sanitize());
                                                            // Update opponent with real cards
                                                            agents[pid ^ 1].update(
                                                                StepResult::Update(vec![opp_diff]),
                                                            );
                                                        }
                                                    }
                                                    _ => return StepResult::Rejected,
                                                }
                                            }
                                            EffectAction::RecoverConditions
                                            | EffectAction::ApplyConditions(_) => {
                                                let status =
                                                    if let EffectAction::ApplyConditions(status) =
                                                        action
                                                    {
                                                        *status
                                                    } else {
                                                        StatusFlags::None
                                                    };
                                                match &effect.target {
                                                    EffectTarget::Player(_) => {
                                                        return StepResult::Rejected;
                                                    }
                                                    EffectTarget::Pokemon(pokemon_target) => {
                                                        match pokemon_target {
                                                            PokemonEffectTarget::Single(
                                                                target_poke,
                                                            ) => {
                                                                let mut target = &mut None;
                                                                match target_poke {
                                                                    PokemonTargetSpec::PokemonSelf => return StepResult::Rejected,
                                                                    PokemonTargetSpec::PlayerActive => target = &mut player.active_pokemon,
                                                                    PokemonTargetSpec::OpponentActive => target = &mut opponent.active_pokemon,
                                                                    PokemonTargetSpec::PlayerBench | PokemonTargetSpec::OpponentBench => {
                                                                        // TODO: Choose target
                                                                    }
                                                                }
                                                                if let Some(target) = target {
                                                                    target.status_flags = status;
                                                                } else {
                                                                    return StepResult::Rejected;
                                                                }
                                                            }
                                                            _ => {
                                                                let (_n, _valid_targets) = match pokemon_target {
                                                                    PokemonEffectTarget::Single(_) => unreachable!(),
                                                                    PokemonEffectTarget::Any(valid_targets) => (1, valid_targets),
                                                                    PokemonEffectTarget::Many(n, valid_targets) => (*n, valid_targets),
                                                                };
                                                                // Todo: Choose targets
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                            EffectAction::Damage(_) => {
                                                // TODO
                                            }
                                            EffectAction::DiscardHand => {
                                                match &effect.target {
                                                    EffectTarget::Player(target_player) => {
                                                        let (discard_player, discard_opp) =
                                                            match target_player {
                                                                PlayerTarget::PlayerSelf => {
                                                                    (true, false)
                                                                }
                                                                PlayerTarget::Opponent => {
                                                                    (false, true)
                                                                }
                                                                PlayerTarget::Both => (true, true),
                                                            };
                                                        if discard_player {
                                                            let card_range = 0..player.hand.len();
                                                            let cards: Vec<SharedCard> = player
                                                                .hand
                                                                .drain(card_range.clone())
                                                                .collect();
                                                            diffs.push(Diff::PlayerHand(
                                                                CardVecDiff::Removed(
                                                                    card_range.collect(),
                                                                ),
                                                            ));
                                                            player.discard.extend(cards.clone());
                                                            diffs.push(Diff::PlayerDiscard(
                                                                CardVecDiff::Added(cards),
                                                            ))
                                                        }
                                                        if discard_opp {
                                                            let card_range = 0..opponent.hand.len();
                                                            let cards: Vec<SharedCard> = opponent
                                                                .hand
                                                                .drain(card_range.clone())
                                                                .collect();
                                                            opponent.discard.extend(cards.clone());
                                                            let rm_diff = Diff::PlayerHand(
                                                                CardVecDiff::Removed(
                                                                    card_range.collect(),
                                                                ),
                                                            );
                                                            let discard_diff = Diff::PlayerDiscard(
                                                                CardVecDiff::Added(cards),
                                                            );
                                                            diffs.push(rm_diff.sanitize());
                                                            diffs.push(discard_diff.sanitize());
                                                            // Update opponent with new real card status
                                                            agents[pid ^ 1].update(
                                                                StepResult::Update(vec![
                                                                    rm_diff,
                                                                    discard_diff,
                                                                ]),
                                                            );
                                                        }
                                                    }
                                                    EffectTarget::Pokemon(_) => {
                                                        return StepResult::Rejected;
                                                    }
                                                }
                                            }
                                            EffectAction::SearchDeck(_, _, _) => {
                                                // TODO
                                            }
                                            EffectAction::ShuffleDeck => match &effect.target {
                                                EffectTarget::Player(target_player) => {
                                                    let (p_shuffle, o_shuffle) = match target_player
                                                    {
                                                        PlayerTarget::PlayerSelf => (true, false),
                                                        PlayerTarget::Opponent => (false, true),
                                                        PlayerTarget::Both => (true, true),
                                                    };
                                                    if p_shuffle {
                                                        player.shuffle(rng);
                                                    }
                                                    if o_shuffle {
                                                        opponent.shuffle(rng);
                                                    }
                                                }
                                                EffectTarget::Pokemon(_) => {
                                                    return StepResult::Rejected;
                                                }
                                            },
                                        }
                                    }
                                }
                            }

                            player.discard.push(card.clone());
                            diffs.push(Diff::PlayerDiscard(CardVecDiff::Added(vec![card])));
                        }
                        professor_core::TrainerType::Stadium => {
                            if player.played_stadium {
                                return StepResult::Rejected;
                            }
                            player.played_stadium = true;
                            if let Some((old_stadium, old_pid)) = self
                                .state
                                .stadium
                                .replace((SharedCard::clone(&card), self.state.turn))
                            {
                                if old_pid == self.state.turn {
                                    player.discard.push(old_stadium.clone());
                                    diffs.push(Diff::PlayerDiscard(CardVecDiff::Added(vec![
                                        old_stadium,
                                    ])))
                                } else {
                                    self.state.player_state[pid ^ 1]
                                        .discard
                                        .push(old_stadium.clone());
                                    diffs.push(Diff::OpponentDiscard(CardVecDiff::Added(vec![
                                        old_stadium,
                                    ])))
                                }
                            }
                            diffs.push(Diff::Stadium(Some(card)));
                            // TODO: Execute initial stadium effect if needed
                        }
                        TrainerType::Tool => unreachable!(),
                    }
                } else {
                    return StepResult::Rejected;
                }
            }

            Action::AttachTool {
                hand_index,
                target_pokemon: target_spec,
            } => {
                let player = &mut self.state.player_state[pid];
                if hand_index as usize >= player.hand.len() {
                    return StepResult::Rejected;
                }

                if let CardData::Trainer(_) = &player.hand[hand_index as usize].data {
                    let target = match &target_spec {
                        PokemonTarget::PlayerActive => player.active_pokemon.as_mut(),
                        PokemonTarget::PlayerBench(idx) => {
                            player.bench.get_mut(*idx as usize).and_then(|p| p.as_mut())
                        }
                        _ => None,
                    };

                    if let Some(target_poke) = target {
                        let trainer =
                            GTrainer::new(player.hand.remove(hand_index as usize)).unwrap();

                        diffs.push(Diff::PlayerHand(CardVecDiff::Removed(vec![
                            hand_index as usize,
                        ])));

                        if let Some(old_tool) = target_poke.attached_tool.replace(trainer.clone()) {
                            // Todo: Remove old tool effect if necessary
                            diffs.push(Diff::PlayerDiscard(CardVecDiff::Added(vec![
                                old_tool.into_base(),
                            ])))
                        }

                        let pokemon_diff = vec![PokemonDiff::ToolAttached(trainer)];
                        match target_spec {
                            PokemonTarget::PlayerActive => {
                                diffs.push(Diff::PlayerActive(ActiveDiff::Changed(pokemon_diff)));
                            }
                            PokemonTarget::PlayerBench(idx) => {
                                diffs.push(Diff::PlayerBench(BenchDiff::Changed(
                                    idx as usize,
                                    pokemon_diff,
                                )));
                            }
                            _ => {}
                        }

                        // Todo: Apply tool effect
                    } else {
                        return StepResult::Rejected;
                    }
                } else {
                    return StepResult::Rejected;
                }
            }

            Action::Retreat {
                energy_indices,
                bench_index,
            } => {
                let player = &mut self.state.player_state[pid];
                if player.retreated || player.active_pokemon.is_none() || player.bench.is_empty() {
                    return StepResult::Rejected;
                }

                let active = player.active_pokemon.as_ref().unwrap();

                // Check status conditions
                if active
                    .status_flags
                    .contains(StatusFlags::Asleep | StatusFlags::Paralyzed)
                {
                    return StepResult::Rejected;
                }

                // Validate energy count
                if energy_indices.len() != active.base_typed().retreat_cost as usize {
                    return StepResult::Rejected;
                }

                // Remove energy (in reverse order to maintain indices)
                let mut active = player.active_pokemon.take().unwrap();
                let mut sorted_indices = energy_indices.clone();
                sorted_indices.sort_unstable_by(|a, b| b.cmp(a));

                for &idx in &sorted_indices {
                    if idx as usize >= active.attached_energy.len() {
                        return StepResult::Rejected;
                    }
                    active.attached_energy.remove(idx as usize);
                }

                player
                    .bench
                    .get_mut(bench_index as usize)
                    .unwrap()
                    .replace(active.clone());

                player.retreated = true;
                diffs.push(Diff::PlayerActive(ActiveDiff::Retreated));
                diffs.push(Diff::PlayerBench(BenchDiff::Added(
                    bench_index as usize,
                    active,
                )))

                // Note: Agent must choose which bench Pokemon becomes active in next step
            }

            Action::Attack {
                attack_index,
                target_pokemon,
            } => {
                let (player, opponent) = {
                    let states = self.state.player_state.split_first_mut().unwrap();
                    match self.state.turn {
                        PlayerID::P1 => (states.0, &mut states.1[0]),
                        PlayerID::P2 => (&mut states.1[0], states.0),
                    }
                };
                if let Some(active) = player.active_pokemon.as_mut()
                    && (attack_index as usize) < active.base_typed().attacks.len()
                {
                    let (attack, target_ref) = match target_pokemon {
                        PokemonTarget::PlayerActive => (
                            &active.base_typed().attacks[attack_index as usize].clone(),
                            Some(&mut player.active_pokemon),
                        ),
                        _ => {
                            let target_ref = match target_pokemon {
                                PokemonTarget::OpponentActive => Some(&mut opponent.active_pokemon),
                                PokemonTarget::PlayerBench(i) => player.bench.get_mut(i as usize),
                                PokemonTarget::OpponentBench(i) => {
                                    opponent.bench.get_mut(i as usize)
                                }
                                _ => None,
                            };
                            (
                                &active.base_typed().attacks[attack_index as usize],
                                target_ref,
                            )
                        }
                    };
                    if let Some(target_ref) = target_ref
                        && let Some(target) = target_ref
                    {
                        let dmg = if target.current_hp <= attack.base_damage {
                            target.current_hp
                        } else {
                            attack.base_damage
                        };
                        target.current_hp -= dmg;
                        let mut player_diffs = Vec::new();
                        let mut opp_diffs = Vec::new();
                        match target_pokemon {
                            PokemonTarget::PlayerActive => {
                                let active_dmg = Diff::PlayerActive(ActiveDiff::Changed(vec![
                                    PokemonDiff::Health(-(dmg as i16)),
                                ]));
                                opp_diffs.push(active_dmg.sanitize());
                                player_diffs.push(active_dmg);
                            }
                            PokemonTarget::OpponentActive => {
                                let active_dmg = Diff::PlayerActive(ActiveDiff::Changed(vec![
                                    PokemonDiff::Health(-(dmg as i16)),
                                ]));
                                player_diffs.push(active_dmg.sanitize());
                                opp_diffs.push(active_dmg);
                            }
                            PokemonTarget::PlayerBench(idx) => {
                                let bench_dmg = Diff::PlayerBench(BenchDiff::Changed(
                                    idx as usize,
                                    vec![PokemonDiff::Health(-(dmg as i16))],
                                ));
                                opp_diffs.push(bench_dmg.sanitize());
                                player_diffs.push(bench_dmg);
                            }
                            PokemonTarget::OpponentBench(idx) => {
                                let bench_dmg = Diff::PlayerBench(BenchDiff::Changed(
                                    idx as usize,
                                    vec![PokemonDiff::Health(-(dmg as i16))],
                                ));
                                player_diffs.push(bench_dmg.sanitize());
                                opp_diffs.push(bench_dmg);
                            }
                            _ => unreachable!(),
                        }
                        if target.current_hp == 0 {
                            // Knockout
                            let prize_count: usize = if target
                                .base_typed()
                                .attributes
                                .contains(&PokemonAttribute::ex)
                            {
                                2
                            } else {
                                1
                            };
                            let target = target_ref.take().unwrap().into_base();
                            opponent.discard.push(target.clone());
                            let discard_diff =
                                Diff::PlayerDiscard(CardVecDiff::Added(vec![target]));
                            match target_pokemon {
                                PokemonTarget::PlayerActive => {
                                    let active_ko = Diff::PlayerActive(ActiveDiff::Knockout);
                                    opp_diffs.push(active_ko.sanitize());
                                    player_diffs.push(active_ko);
                                    opp_diffs.push(discard_diff.sanitize());
                                    player_diffs.push(discard_diff);
                                }
                                PokemonTarget::OpponentActive => {
                                    let active_ko = Diff::PlayerActive(ActiveDiff::Knockout);
                                    player_diffs.push(active_ko.sanitize());
                                    opp_diffs.push(active_ko);
                                    player_diffs.push(discard_diff.sanitize());
                                    opp_diffs.push(discard_diff);
                                }
                                PokemonTarget::PlayerBench(idx) => {
                                    let bench_ko =
                                        Diff::PlayerBench(BenchDiff::Knockout(idx as usize));
                                    opp_diffs.push(bench_ko.sanitize());
                                    player_diffs.push(bench_ko);
                                    opp_diffs.push(discard_diff.sanitize());
                                    player_diffs.push(discard_diff);
                                }
                                PokemonTarget::OpponentBench(idx) => {
                                    let bench_ko =
                                        Diff::PlayerBench(BenchDiff::Knockout(idx as usize));
                                    player_diffs.push(bench_ko.sanitize());
                                    opp_diffs.push(bench_ko);
                                    player_diffs.push(discard_diff.sanitize());
                                    opp_diffs.push(discard_diff);
                                }
                                _ => unreachable!(),
                            };
                            // update agents
                            agents[pid].update(StepResult::Success(player_diffs));
                            agents[pid ^ 1].update(StepResult::Update(opp_diffs));
                            if let Some(res) = self.select_prize(agents, pid, prize_count) {
                                return res;
                            }
                        } else {
                            agents[pid].update(StepResult::Success(player_diffs));
                            agents[pid ^ 1].update(StepResult::Update(opp_diffs));
                        }
                        // TODO: Execute effect
                    } else {
                        return StepResult::Rejected;
                    }
                } else {
                    return StepResult::Rejected;
                }

                return self.handle_end_turn();
            }

            Action::Pass => {
                return self.handle_end_turn();
            }

            Action::Resign => {
                // Player forfeit the game and loses
                return StepResult::End(Some(false));
            }

            Action::Panic => {
                // Game ends abruptly without winner
                return StepResult::End(None);
            }

            // Setup actions shouldn't appear during normal gameplay
            Action::Draw(_) | Action::Prize(_) | Action::PlayStarterPokemon { .. } => {
                return StepResult::Rejected;
            }
        }

        // Check for game over conditions
        if let Some(winner) = self.is_game_over() {
            return StepResult::End(Some(winner == self.state.turn));
        }

        StepResult::Update(diffs)
    }

    fn select_prize(
        &mut self,
        agents: &mut [&mut dyn PlayerAgent; 2],
        pid: usize,
        prize_count: usize,
    ) -> Option<StepResult> {
        let player = &mut self.state.player_state[pid];
        let valid_indexes = player
            .prize_cards
            .iter()
            .enumerate()
            .filter_map(|(idx, card)| card.is_some().then_some(idx as u8))
            .collect::<Vec<u8>>();
        println!("Valid idx: {:?}", valid_indexes);
        let mut prize_count = std::cmp::min(prize_count, valid_indexes.len()) as u8;
        let choices = vec![ChoiceSpec::Prize(prize_count)];
        while prize_count != 0 {
            let decision = agents[pid].decide(&choices);
            match decision {
                Action::Prize(prize_indexes) => {
                    if prize_indexes.len() <= prize_count as usize {
                        let mut indexes_valid = true;
                        for &idx in &prize_indexes {
                            if !valid_indexes.contains(&idx) {
                                indexes_valid = false;
                                break;
                            }
                        }
                        if indexes_valid {
                            let mut cards = Vec::with_capacity(prize_count as usize);
                            prize_count -= prize_indexes.len() as u8;
                            for &idx in &prize_indexes {
                                // Safe to unwrap as we checked valid indexes earlier
                                cards.push(player.prize_cards[idx as usize].take().unwrap());
                            }
                            let prize_diff = Diff::PlayerPrize(prize_indexes);
                            player.hand.extend(cards.clone());
                            let hand_diff = Diff::PlayerHand(CardVecDiff::Added(cards));
                            let opponent_diffs = vec![prize_diff.sanitize(), hand_diff.sanitize()];
                            let player_diffs = vec![prize_diff, hand_diff];
                            // Update agents
                            agents[pid].update(StepResult::Success(player_diffs));
                            agents[pid ^ 1].update(StepResult::Update(opponent_diffs));
                        }
                    }
                }
                Action::Resign => {
                    return Some(StepResult::End(Some(false)));
                }
                Action::Panic => {
                    return Some(StepResult::End(None));
                }
                _ => {} // Keep looping
            }
            agents[pid].update(StepResult::Rejected);
        }
        if player.prize_cards.iter().all(|c| c.is_none())
            || self.state.player_state[pid ^ 1]
                .bench
                .iter()
                .all(|b| b.is_none())
        {
            // No prizes left or opponent bench empty, player wins
            Some(StepResult::End(Some(true)))
        } else {
            None
        }
    }

    /// Handle end of turn: switch player, reset flags, draw card
    fn handle_end_turn(&mut self) -> StepResult {
        let diffs = Vec::new();

        // TODO: Between-turns effects (Poison, Burn, Asleep, Paralyzed checks)

        StepResult::Success(diffs)
    }

    fn get_choices(&self) -> Vec<ChoiceSpec> {
        let pid = self.state.turn as usize;
        let player = &self.state.player_state[pid];

        let mut choices = Vec::new();

        if player.active_pokemon.is_none() && !player.bench.is_empty() {
            // Must pick new active pokemon
            choices.push(ChoiceSpec::SetActiveFromBench {
                bench_indices: player
                    .bench
                    .iter()
                    .enumerate()
                    .filter_map(|(idx, c)| c.is_some().then_some(idx as u8))
                    .collect(),
            });
            return choices;
        }

        choices.extend(self.get_basic_pokemon_choices(player));

        choices.extend(self.get_evolution_choices(player));

        if !player.played_energy {
            choices.extend(self.get_energy_attachment_choices(player));
        }

        choices.extend(self.get_trainer_choices(player));

        if !player.retreated && player.active_pokemon.is_some() {
            choices.extend(self.get_retreat_choice(player));
        }

        if let Some(active_pokemon) = &player.active_pokemon {
            let available_attacks = self.get_available_attacks(active_pokemon);
            if !available_attacks.is_empty() {
                choices.push(ChoiceSpec::Attack { available_attacks });
            }
        }

        choices.push(ChoiceSpec::Pass);

        choices
    }

    fn get_basic_pokemon_choices(&self, player: &PlayerState) -> Option<ChoiceSpec> {
        let basic_pokemon_indices = player.find_basic_pokemon_in_hand();
        let available_bench_slots = player.available_bench_slots();
        if !basic_pokemon_indices.is_empty() && !available_bench_slots.is_empty() {
            Some(ChoiceSpec::PlayBasicPokemon {
                hand_indices: basic_pokemon_indices,
                bench_slots_available: available_bench_slots,
            })
        } else {
            None
        }
    }

    fn get_evolution_choices(&self, player: &PlayerState) -> Option<ChoiceSpec> {
        let mut evolution_choices = HashMap::new();

        for (hand_idx, card) in player.hand.iter().enumerate() {
            if let CardData::Pokemon(pokemon) = &card.data
                && pokemon.stage != PokemonStage::Basic
                && let Some(evolves_from) = &pokemon.evolves_from
            {
                let mut targets = Vec::new();
                // Check active Pokemon
                if let Some(active) = &player.active_pokemon
                    && active.base().name == *evolves_from
                    && !active.evolved
                {
                    targets.push(PokemonTarget::PlayerActive);
                }

                // Check bench Pokemon
                for (bench_idx, bench_pokemon) in player.bench.iter().enumerate() {
                    if let Some(pokemon) = bench_pokemon
                        && pokemon.base().name == *evolves_from
                        && !pokemon.evolved
                    {
                        targets.push(PokemonTarget::PlayerBench(bench_idx as u8));
                    }
                }
                if !targets.is_empty() {
                    evolution_choices.insert(hand_idx as u8, targets);
                }
            }
        }

        if !evolution_choices.is_empty() {
            Some(ChoiceSpec::EvolvePokemon { evolution_choices })
        } else {
            None
        }
    }

    fn get_energy_attachment_choices(&self, player: &PlayerState) -> Option<ChoiceSpec> {
        let energy_indices: Vec<u8> = player
            .hand
            .iter()
            .enumerate()
            .filter_map(|(i, card)| {
                if matches!(card.data, CardData::Energy(_)) {
                    Some(i as u8)
                } else {
                    None
                }
            })
            .collect();

        if !energy_indices.is_empty() {
            let mut valid_targets = Vec::new();

            if player.active_pokemon.is_some() {
                valid_targets.push(PokemonTarget::PlayerActive);
            }

            for (i, card) in player.bench.iter().enumerate() {
                if card.is_some() {
                    valid_targets.push(PokemonTarget::PlayerBench(i as u8));
                }
            }

            if !valid_targets.is_empty() {
                Some(ChoiceSpec::AttachEnergy {
                    hand_indices: energy_indices,
                    valid_targets,
                })
            } else {
                None
            }
        } else {
            None
        }
    }

    fn get_trainer_choices(&self, player: &PlayerState) -> Vec<ChoiceSpec> {
        let mut choices = Vec::new();
        let mut item_indices = Vec::new();
        let mut supporter_indices = Vec::new();
        let mut stadium_indices = Vec::new();
        let mut tool_indices = Vec::new();

        for (i, card) in player.hand.iter().enumerate() {
            if let CardData::Trainer(trainer) = &card.data {
                match trainer.r#type {
                    professor_core::TrainerType::Item => item_indices.push(i as u8),
                    professor_core::TrainerType::Supporter => {
                        if !player.played_supporter {
                            supporter_indices.push(i as u8);
                        }
                    }
                    professor_core::TrainerType::Stadium => {
                        if !player.played_stadium {
                            stadium_indices.push(i as u8);
                        }
                    }
                    professor_core::TrainerType::Tool => tool_indices.push(i as u8),
                }
            }
        }

        if !item_indices.is_empty() {
            choices.push(ChoiceSpec::PlayItem {
                hand_indices: item_indices,
            });
        }

        if !supporter_indices.is_empty() {
            choices.push(ChoiceSpec::PlaySupporter {
                hand_indices: supporter_indices,
            });
        }

        if !stadium_indices.is_empty() {
            choices.push(ChoiceSpec::PlayStadium {
                hand_indices: stadium_indices,
            });
        }

        if !tool_indices.is_empty() {
            let mut valid_targets = Vec::new();

            if player.active_pokemon.is_some() {
                valid_targets.push(PokemonTarget::PlayerActive);
            }

            for (i, bench_pokemon) in player.bench.iter().enumerate() {
                if bench_pokemon.is_some() {
                    valid_targets.push(PokemonTarget::PlayerBench(i as u8));
                }
            }

            if !valid_targets.is_empty() {
                choices.push(ChoiceSpec::AttachTool {
                    hand_indices: tool_indices,
                    valid_targets,
                });
            }
        }

        choices
    }

    fn get_retreat_choice(&self, player: &PlayerState) -> Option<ChoiceSpec> {
        if let Some(active_pokemon) = &player.active_pokemon {
            // Check if Pokemon can retreat (not asleep or paralyzed)
            if !active_pokemon.status_flags.contains(
                professor_core::StatusFlags::Asleep | professor_core::StatusFlags::Paralyzed,
            ) {
                let retreat_cost = active_pokemon.base_typed().retreat_cost;
                let available_energy = active_pokemon.attached_energy.len() as u8;

                if available_energy >= retreat_cost && !player.bench.len() <= 5 {
                    return Some(ChoiceSpec::Retreat {
                        required_energy: retreat_cost,
                        bench_indices: player.available_bench_slots(),
                    });
                }
            }
        }
        None
    }

    fn get_available_attacks(
        &self,
        active_pokemon: &crate::game_state::GPokemon,
    ) -> Vec<AttackChoice> {
        // This is a placeholder - in a full implementation, we'd need to parse attack data
        // from the card data, check energy requirements, etc.
        // For now, we'll return an empty vector since attack parsing is complex
        let mut attack_choices = Vec::new();
        for (i, attack) in active_pokemon.base_typed().attacks.iter().enumerate() {
            let mut e_req = attack.energy_requirement.clone();
            let mut colorless_count = e_req
                .extract_if(0..e_req.len(), |energy| {
                    matches!(energy, EnergyType::Colorless)
                })
                .count();
            for attached_energy in &active_pokemon.attached_energy {
                if e_req.is_empty() && colorless_count == 0 {
                    break;
                }
                match attached_energy.base_typed() {
                    Energy::Basic(e_type) => {
                        if let Some((j, _)) = e_req
                            .iter()
                            .enumerate()
                            .rfind(|(_, energy)| *energy == e_type)
                        {
                            e_req.remove(j);
                        } else if colorless_count > 0 {
                            colorless_count -= 1;
                        }
                    }
                    Energy::Special(_energy) => {
                        continue;
                    }
                }
            }
            if e_req.is_empty() && colorless_count == 0 {
                // Requirement satisfied
                let choice = AttackChoice {
                    attack_index: i as u8,
                    target: vec![PokemonTarget::OpponentActive],
                    energy_cost: 0,
                };
                attack_choices.push(choice);
            }
        }
        attack_choices
    }

    /// Check if the game is over (win condition met) excluding no draw condition
    /// Returns: Some(winner) if game over, otherwise None
    pub fn is_game_over(&self) -> Option<PlayerID> {
        for (player_idx, player_state) in self.state.player_state.iter().enumerate() {
            let opponent_idx = player_idx ^ 1;
            let opponent_state = &self.state.player_state[opponent_idx];
            // Should always be Some()
            let player_id = PlayerID::from_u8(player_idx as u8).unwrap();

            // Win condition 1: All prize cards taken
            if player_state.prize_cards.is_empty() {
                return Some(player_id);
            }

            // Win condition 2: Opponent has no Pokemon in play
            if opponent_state.active_pokemon.is_none() && opponent_state.bench.is_empty() {
                return Some(player_id);
            }
        }
        None
    }

    /// Check if a player can legally play a Pokemon evolution
    pub fn can_evolve_pokemon(
        &self,
        _player: &PlayerState,
        evolution_card: &Card,
        target: &GPokemon,
    ) -> bool {
        if let CardData::Pokemon(evolution_pokemon) = &evolution_card.data {
            if let Some(evolves_from) = &evolution_pokemon.evolves_from {
                // Check if the target Pokemon can be evolved into this card
                target.base().name == *evolves_from && !target.evolved
            } else {
                false
            }
        } else {
            false
        }
    }
}

/// Validate if action is in current choices
fn is_valid_action(choices: &Vec<ChoiceSpec>, action: &Action) -> bool {
    // Panic always valid
    if let Action::Panic = action {
        return true;
    }
    // Basic validation - check if action type matches any choice
    for choice in choices {
        match (action, choice) {
            (
                Action::PlayBasicPokemon {
                    hand_index,
                    bench_index,
                },
                ChoiceSpec::PlayBasicPokemon {
                    hand_indices,
                    bench_slots_available,
                },
            ) => {
                if hand_indices.contains(hand_index) && bench_slots_available.contains(bench_index)
                {
                    return true;
                }
            }
            (
                Action::EvolvePokemon {
                    hand_index,
                    target_pokemon,
                },
                ChoiceSpec::EvolvePokemon { evolution_choices },
            ) => {
                if let Some(targets) = evolution_choices.get(hand_index)
                    && targets.contains(target_pokemon)
                {
                    return true;
                }
            }
            (
                Action::SetActiveFromBench { bench_index },
                ChoiceSpec::SetActiveFromBench { bench_indices },
            ) => {
                if bench_indices.contains(bench_index) {
                    return true;
                }
            }
            (
                Action::AttachEnergy { hand_index, .. },
                ChoiceSpec::AttachEnergy { hand_indices, .. },
            ) => {
                if hand_indices.contains(hand_index) {
                    return true;
                }
            }
            (Action::PlayItem { hand_index }, ChoiceSpec::PlayItem { hand_indices }) => {
                if hand_indices.contains(hand_index) {
                    return true;
                }
            }
            (Action::PlaySupporter { hand_index }, ChoiceSpec::PlaySupporter { hand_indices }) => {
                if hand_indices.contains(hand_index) {
                    return true;
                }
            }
            (Action::PlayStadium { hand_index }, ChoiceSpec::PlayStadium { hand_indices }) => {
                if hand_indices.contains(hand_index) {
                    return true;
                }
            }
            (
                Action::AttachTool { hand_index, .. },
                ChoiceSpec::AttachTool { hand_indices, .. },
            ) => {
                if hand_indices.contains(hand_index) {
                    return true;
                }
            }
            (Action::Retreat { .. }, ChoiceSpec::Retreat { .. }) => {
                return true;
            }
            (Action::Attack { .. }, ChoiceSpec::Attack { .. }) => {
                return true;
            }
            (Action::Pass, ChoiceSpec::Pass) => {
                return true;
            }
            _ => {}
        }
    }
    false
}
