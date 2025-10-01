use crate::actions::{Action, AttackChoice, ChoiceSpec, GamePhase, PokemonTarget};
use crate::agent::PlayerAgent;
use crate::game_state::PlayerState;
use crate::observation::ObservableGameState;
use crate::step_result::StepResult;
use professor_core::CardDB;
use professor_core::card::{Card, CardData, PokemonStage};
use rand::Rng;

#[derive(Clone, Copy, Debug)]
pub enum PlayerID {
    P1 = 0,
    P2 = 1,
}
impl PlayerID {
    pub fn from_bool(b: bool) -> Self {
        match b {
            true => PlayerID::P1,
            false => PlayerID::P2,
        }
    }
}

pub struct Game<'a> {
    card_db: &'a CardDB,
    pub player_state: [PlayerState<'a>; 2],
    pub stadium: Option<&'a Card>, // Stadium card in play
    pub turn: PlayerID,            // Indicates p1 turn (false, 0) or p2 turn (true, 1)
    pub phase: GamePhase,          // Current game phase
    pub started: bool, // Indicates if game already started by performing initial actions (shuffle, draw, prize, etc)
    pub ended: bool,
}

impl<'a> Game<'a> {
    pub fn new(card_db: &'a CardDB, p1_deck: [&'a Card; 60], p2_deck: [&'a Card; 60]) -> Self {
        // TODO: Deck validation
        let p1_state = PlayerState::new(p1_deck);
        let p2_state = PlayerState::new(p2_deck);
        Self {
            card_db,
            player_state: [p1_state, p2_state],
            stadium: None,
            turn: PlayerID::P1, // Randomized in start() function
            phase: GamePhase::Setup,
            started: false,
            ended: false,
        }
    }

    fn step(&mut self, _action: Action) -> StepResult {
        todo!()
    }

    fn get_choices(&self) -> Vec<ChoiceSpec> {
        let mut choices = Vec::new();
        let current_player_idx = self.turn as usize;
        let current_player = &self.player_state[current_player_idx];

        match self.phase {
            GamePhase::Setup => {
                self.get_setup_choices(&mut choices, current_player);
            }
            GamePhase::TurnStart => {
                self.get_turn_start_choices(&mut choices, current_player);
            }
            GamePhase::MainPhase => {
                self.get_main_phase_choices(&mut choices, current_player);
            }
            GamePhase::AttackPhase => {
                self.get_attack_choices(&mut choices, current_player);
            }
            GamePhase::TurnEnd => {
                choices.push(ChoiceSpec::EndTurn);
            }
        }

        choices
    }

    fn get_setup_choices(&self, choices: &mut Vec<ChoiceSpec>, player: &PlayerState<'a>) {
        // During setup, player needs to place basic Pokemon
        let basic_pokemon_indices = self.find_basic_pokemon_in_hand(player);

        if !basic_pokemon_indices.is_empty() {
            let can_set_active = player.active_pokemon.is_none();
            let bench_slots_available = (5 - player.bench.len()) as u8;

            choices.push(ChoiceSpec::PlayBasicPokemon {
                hand_indices: basic_pokemon_indices,
                can_set_active,
                bench_slots_available,
            });
        }

        // If setup is complete (has active Pokemon), can proceed
        if player.active_pokemon.is_some() && player.prize_cards.len() == 6 {
            choices.push(ChoiceSpec::EndTurn);
        }
    }

    fn get_turn_start_choices(&self, choices: &mut Vec<ChoiceSpec>, player: &PlayerState<'a>) {
        // Mandatory draw at start of turn
        if !player.deck.is_empty() {
            choices.push(ChoiceSpec::Draw(1));
        }
    }

    fn get_main_phase_choices(&self, choices: &mut Vec<ChoiceSpec>, player: &PlayerState<'a>) {
        // 1. Play basic Pokemon from hand
        self.add_basic_pokemon_choices(choices, player);

        // 2. Evolve Pokemon (not on turn they entered play)
        self.add_evolution_choices(choices, player);

        // 3. Attach energy (once per turn)
        if !player.played_energy {
            self.add_energy_attachment_choices(choices, player);
        }

        // 4. Play trainer cards
        self.add_trainer_choices(choices, player);

        // 5. Retreat active Pokemon
        if !player.retreated && player.active_pokemon.is_some() {
            self.add_retreat_choices(choices, player);
        }

        // 6. Set active Pokemon from bench if no active
        if player.active_pokemon.is_none() && !player.bench.is_empty() {
            let bench_indices: Vec<u8> = (0..player.bench.len() as u8).collect();
            choices.push(ChoiceSpec::SetActiveFromBench { bench_indices });
        }

        // 7. Proceed to attack phase
        if player.active_pokemon.is_some() {
            choices.push(ChoiceSpec::Attack {
                available_attacks: Vec::new(),
            }); // Placeholder
        }

        // 8. End turn without attacking
        choices.push(ChoiceSpec::EndTurn);
    }

    fn get_attack_choices(&self, choices: &mut Vec<ChoiceSpec>, player: &PlayerState<'a>) {
        if let Some(active_pokemon) = &player.active_pokemon {
            let available_attacks = self.get_available_attacks(active_pokemon);
            if !available_attacks.is_empty() {
                choices.push(ChoiceSpec::Attack { available_attacks });
            }
        }
        // Can always choose not to attack
        choices.push(ChoiceSpec::EndTurn);
    }

    fn find_basic_pokemon_in_hand(&self, player: &PlayerState<'a>) -> Vec<u8> {
        player
            .hand
            .iter()
            .enumerate()
            .filter_map(|(i, card)| {
                if let CardData::Pokemon(pokemon) = &card.data {
                    if pokemon.stage == PokemonStage::Basic {
                        return Some(i as u8);
                    }
                }
                None
            })
            .collect()
    }

    fn add_basic_pokemon_choices(&self, choices: &mut Vec<ChoiceSpec>, player: &PlayerState<'a>) {
        let basic_pokemon_indices = self.find_basic_pokemon_in_hand(player);

        if !basic_pokemon_indices.is_empty() && player.bench.len() < 5 {
            let can_set_active = player.active_pokemon.is_none();
            let bench_slots_available = (5 - player.bench.len()) as u8;

            choices.push(ChoiceSpec::PlayBasicPokemon {
                hand_indices: basic_pokemon_indices,
                can_set_active,
                bench_slots_available,
            });
        }
    }

    fn add_evolution_choices(&self, choices: &mut Vec<ChoiceSpec>, player: &PlayerState<'a>) {
        let mut evolution_cards = Vec::new();
        let mut valid_targets = Vec::new();

        for (hand_idx, card) in player.hand.iter().enumerate() {
            if let CardData::Pokemon(pokemon) = &card.data {
                if pokemon.stage != PokemonStage::Basic {
                    if let Some(evolves_from) = &pokemon.evolves_from {
                        // Check active Pokemon
                        if let Some(active) = &player.active_pokemon {
                            if active.base.name == *evolves_from && !active.evolved {
                                evolution_cards.push(hand_idx as u8);
                                valid_targets.push(PokemonTarget::Active);
                            }
                        }

                        // Check bench Pokemon
                        for (bench_idx, bench_pokemon) in player.bench.iter().enumerate() {
                            if bench_pokemon.base.name == *evolves_from && !bench_pokemon.evolved {
                                if !evolution_cards.contains(&(hand_idx as u8)) {
                                    evolution_cards.push(hand_idx as u8);
                                }
                                valid_targets.push(PokemonTarget::Bench(bench_idx as u8));
                            }
                        }
                    }
                }
            }
        }

        if !evolution_cards.is_empty() {
            choices.push(ChoiceSpec::EvolvePokemon {
                hand_indices: evolution_cards,
                valid_targets,
            });
        }
    }

    fn add_energy_attachment_choices(
        &self,
        choices: &mut Vec<ChoiceSpec>,
        player: &PlayerState<'a>,
    ) {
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
                valid_targets.push(PokemonTarget::Active);
            }

            for i in 0..player.bench.len() {
                valid_targets.push(PokemonTarget::Bench(i as u8));
            }

            if !valid_targets.is_empty() {
                choices.push(ChoiceSpec::AttachEnergy {
                    hand_indices: energy_indices,
                    valid_targets,
                });
            }
        }
    }

    fn add_trainer_choices(&self, choices: &mut Vec<ChoiceSpec>, player: &PlayerState<'a>) {
        let mut item_indices = Vec::new();
        let mut supporter_indices = Vec::new();
        let mut stadium_indices = Vec::new();
        let mut tool_indices = Vec::new();

        for (i, card) in player.hand.iter().enumerate() {
            if let CardData::Trainer(trainer) = &card.data {
                match trainer.r#type {
                    professor_core::card::TrainerType::Item => item_indices.push(i as u8),
                    professor_core::card::TrainerType::Supporter => {
                        if !player.played_supporter {
                            supporter_indices.push(i as u8);
                        }
                    }
                    professor_core::card::TrainerType::Stadium => {
                        if !player.played_stadium {
                            stadium_indices.push(i as u8);
                        }
                    }
                    professor_core::card::TrainerType::Tool => tool_indices.push(i as u8),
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

            if let Some(active) = &player.active_pokemon {
                if active.attached_tool.is_none() {
                    valid_targets.push(PokemonTarget::Active);
                }
            }

            for (i, bench_pokemon) in player.bench.iter().enumerate() {
                if bench_pokemon.attached_tool.is_none() {
                    valid_targets.push(PokemonTarget::Bench(i as u8));
                }
            }

            if !valid_targets.is_empty() {
                choices.push(ChoiceSpec::AttachTool {
                    hand_indices: tool_indices,
                    valid_targets,
                });
            }
        }
    }

    fn add_retreat_choices(&self, choices: &mut Vec<ChoiceSpec>, player: &PlayerState<'a>) {
        if let Some(active_pokemon) = &player.active_pokemon {
            // Check if Pokemon can retreat (not asleep or paralyzed)
            if !active_pokemon
                .status_flags
                .contains(professor_core::card::StatusFlags::Asleep)
                && !active_pokemon
                    .status_flags
                    .contains(professor_core::card::StatusFlags::Paralyzed)
            {
                let retreat_cost = active_pokemon.base_pokemon.retreat_cost;
                let available_energy = active_pokemon.attached_energy.len() as u8;

                if available_energy >= retreat_cost && !player.bench.is_empty() {
                    choices.push(ChoiceSpec::Retreat {
                        required_energy: retreat_cost,
                    });
                }
            }
        }
    }

    fn get_available_attacks(
        &self,
        _active_pokemon: &crate::game_state::GPokemon<'a>,
    ) -> Vec<AttackChoice> {
        // This is a placeholder - in a full implementation, we'd need to parse attack data
        // from the card data, check energy requirements, etc.
        // For now, we'll return an empty vector since attack parsing is complex
        Vec::new()
    }

    // Helper methods for game state validation and checks

    /// Check if the game is over (win condition met)
    pub fn is_game_over(&self) -> Option<PlayerID> {
        for (player_idx, player_state) in self.player_state.iter().enumerate() {
            let opponent_idx = player_idx ^ 1;
            let opponent_state = &self.player_state[opponent_idx];

            // Win condition 1: All prize cards taken
            if player_state.prize_cards.is_empty() {
                return Some(if player_idx == 0 {
                    PlayerID::P1
                } else {
                    PlayerID::P2
                });
            }

            // Win condition 2: Opponent has no Pokemon in play
            if opponent_state.active_pokemon.is_none() && opponent_state.bench.is_empty() {
                return Some(if player_idx == 0 {
                    PlayerID::P1
                } else {
                    PlayerID::P2
                });
            }

            // Win condition 3: Opponent cannot draw at start of turn (deck is empty)
            if self.phase == GamePhase::TurnStart
                && self.turn as usize == opponent_idx
                && opponent_state.deck.is_empty()
            {
                return Some(if player_idx == 0 {
                    PlayerID::P1
                } else {
                    PlayerID::P2
                });
            }
        }
        None
    }

    /// Check if a player can legally play a Pokemon evolution
    pub fn can_evolve_pokemon(
        &self,
        _player: &PlayerState<'a>,
        evolution_card: &Card,
        target: &crate::game_state::GPokemon<'a>,
    ) -> bool {
        if let CardData::Pokemon(evolution_pokemon) = &evolution_card.data {
            if let Some(evolves_from) = &evolution_pokemon.evolves_from {
                // Check if the target Pokemon can be evolved into this card
                target.base.name == *evolves_from && !target.evolved
            } else {
                false
            }
        } else {
            false
        }
    }

    /// Check if a player has sufficient energy to pay for a retreat
    pub fn can_pay_retreat_cost(&self, pokemon: &crate::game_state::GPokemon<'a>) -> bool {
        pokemon.attached_energy.len() >= pokemon.base_pokemon.retreat_cost as usize
    }

    /// Get the current player's state
    pub fn current_player(&self) -> &PlayerState<'a> {
        &self.player_state[self.turn as usize]
    }

    /// Get the opponent's state
    pub fn opponent(&self) -> &PlayerState<'a> {
        &self.player_state[(self.turn as usize) ^ 1]
    }

    /// Transition to the next game phase
    pub fn advance_phase(&mut self) {
        match self.phase {
            GamePhase::Setup => {
                if self.current_player().active_pokemon.is_some() {
                    self.phase = GamePhase::TurnStart;
                }
            }
            GamePhase::TurnStart => {
                self.phase = GamePhase::MainPhase;
            }
            GamePhase::MainPhase => {
                self.phase = GamePhase::AttackPhase;
            }
            GamePhase::AttackPhase | GamePhase::TurnEnd => {
                self.phase = GamePhase::TurnStart;
                self.switch_turn();
                self.reset_turn_flags();
            }
        }
    }

    /// Switch to the other player's turn
    pub fn switch_turn(&mut self) {
        self.turn = match self.turn {
            PlayerID::P1 => PlayerID::P2,
            PlayerID::P2 => PlayerID::P1,
        };
    }

    /// Reset per-turn flags for the current player
    pub fn reset_turn_flags(&mut self) {
        let current_player = &mut self.player_state[self.turn as usize];
        current_player.played_energy = false;
        current_player.played_supporter = false;
        current_player.played_stadium = false;
        current_player.retreated = false;

        // Reset evolution flags for all Pokemon
        if let Some(active) = &mut current_player.active_pokemon {
            active.evolved = false;
        }
        for pokemon in &mut current_player.bench {
            pokemon.evolved = false;
        }
    }

    /// Check if the setup phase is complete for both players
    pub fn is_setup_complete(&self) -> bool {
        self.player_state[0].active_pokemon.is_some()
            && self.player_state[1].active_pokemon.is_some()
            && self.player_state[0].prize_cards.len() == 6
            && self.player_state[1].prize_cards.len() == 6
    }

    fn observe(&'a self, pid: PlayerID) -> ObservableGameState<'a> {
        let pid = pid as usize;
        let opp = pid ^ 1; // 0 -> 1, 1 -> 0
        let player_state = &self.player_state[pid];
        let opponent_state = &self.player_state[opp];
        ObservableGameState {
            player_active: player_state.active_pokemon.as_ref(),
            opponent_active: opponent_state.active_pokemon.as_ref(),
            player_bench: &player_state.bench,
            opponent_bench: &opponent_state.bench,
            player_hand: &player_state.hand,
            opponent_hand_count: opponent_state.hand.len() as u8, // hand len should never exceed 60 in theory
            player_discard: &player_state.discard,
            opponent_discard: &opponent_state.discard,
            stadium: self.stadium,
            played_energy: player_state.played_energy,
            played_supporter: player_state.played_supporter,
            played_stadium: player_state.played_stadium,
            retreated: player_state.retreated,
        }
    }
}

/// # Initialize and start the game loop
/// ## Initialize game by:
///   - Flip coin to decide who goes first
///   - Shuffle decks
///   - Draw 7 cards (each player)
///   - Check for basic Pokemon, if none, reshuffle and note down for mulligan rule
/// ## Then start game loop:
///   - Get legal moves for current player
///   - Ask agent to decide move
///   - Call step function with agents choice <-- most important stuff is here
///   - Update agent w/ step result
///   - Repeat until game over
pub fn run<'a, P1A: PlayerAgent, P2A: PlayerAgent, R: Rng>(
    card_db: &'a CardDB,
    p1: ([&'a Card; 60], P1A),
    p2: ([&'a Card; 60], P2A),
    mut rng: &mut R,
) -> Option<PlayerID> {
    let mut game = Game::new(card_db, p1.0, p2.0);
    let mut agents: [Box<dyn PlayerAgent>; 2] = [Box::from(p1.1), Box::from(p2.1)];

    // "Flip coin" deciding first player
    game.turn = PlayerID::from_bool(rng.random::<bool>());
    // Initially shuffle and draw cards for both players, noting mulligans
    let p1_mulligans = init_draw_and_check(&mut game.player_state[0], &mut rng);
    let p2_mulligans = init_draw_and_check(&mut game.player_state[1], &mut rng);

    // determine draws, negative indicates p1 draws, positive indicates p2 draws
    let draws: isize = p1_mulligans.len() as isize - p2_mulligans.len() as isize;

    // Display mulliganed hands to both players
    if p1_mulligans.len() > 0 {
        agents[0].update(StepResult::Mulligan(&p1_mulligans));
        agents[1].update(StepResult::Mulligan(&p1_mulligans));
    }
    if p2_mulligans.len() > 0 {
        agents[1].update(StepResult::Mulligan(&p2_mulligans));
        agents[0].update(StepResult::Mulligan(&p2_mulligans));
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
        loop {
            let choice = ChoiceSpec::Draw(draws);
            let action = agents[pid].decide(vec![choice]);
            match action {
                Action::Draw(n) => {
                    game.player_state[pid].draw(n);
                    break;
                }
                _ => {} // continue looping until proper action is taken
            }
        }
    }

    // Update both agents with initial state
    let p1_obs = game.observe(PlayerID::P1);
    agents[0].update(StepResult::Init(p1_obs));
    let p2_obs = game.observe(PlayerID::P2);
    agents[1].update(StepResult::Init(p2_obs));

    // Start game loop
    while !game.ended {
        // This is literally the whole game loop
        // Get choices -> Agent decides -> Call step function -> Update agent w/ result -> Repeat
        let choices = game.get_choices();
        let pid = game.turn as usize;
        let action = agents[pid].decide(choices);
        let _result = game.step(action);

        // todo: update agents w/ result -- need to sanitize results depending on player
    }

    todo!()
}

fn init_draw_and_check<'a>(
    pstate: &mut PlayerState<'a>,
    rng: &mut impl rand::Rng,
) -> Vec<Vec<&'a Card>> {
    let mut mulligans: Vec<Vec<&'a Card>> = Vec::new();
    loop {
        pstate.shuffle(rng);
        // Draw 7 cards
        pstate.draw(7);
        // Check if hand has basic Pokemon
        if pstate
            .hand
            .iter()
            .find(|&card| {
                if let CardData::Pokemon(pokemon) = &card.data {
                    pokemon.stage == PokemonStage::Basic
                } else {
                    false
                }
            })
            .is_some()
        {
            // No mulligan in hand
            break;
        } else {
            let mulligan = pstate.hand.clone();
            // Move cards back to deck for reshuffle
            pstate.deck.extend(pstate.hand.drain(0..7));
            mulligans.push(mulligan);
        }
    }
    mulligans
}
