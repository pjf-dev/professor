use crate::actions::{Action, AttackChoice, ChoiceSpec, PokemonTarget};
use crate::agent::PlayerAgent;
use crate::game_state::{GPokemon, PlayerState};
use crate::observation::ObservableGameState;
use crate::step_result::StepResult;
use professor_core::card::{Card, CardData, PokemonStage};
use professor_core::CardDB;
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
    pub fn from_u8(n: u8) -> Option<Self> {
        match n {
            0 => Some(PlayerID::P1),
            1 => Some(PlayerID::P2),
            _ => None,
        }
    }
}

pub struct Game<'a> {
    card_db: &'a CardDB,
    pub player_state: [PlayerState<'a>; 2],
    pub stadium: Option<&'a Card>, // Stadium card in play
    pub turn: PlayerID,            // Indicates p1 turn (false, 0) or p2 turn (true, 1)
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
            started: false,
            ended: false,
        }
    }

    fn step(&self, _action: Action<>) -> StepResult<'a> {
        todo!()
    }

    fn get_choices(&self) -> Vec<ChoiceSpec> {
        let pid = self.turn as usize;
        let player = &self.player_state[pid];

        let mut choices = Vec::new();

        if player.active_pokemon.is_none() && !player.bench.is_empty(){
            // Must pick new active pokemon
            choices.push(ChoiceSpec::SetActiveFromBench {
                bench_indices: (0..player.bench.len() as u8).collect(),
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
            choices.push(ChoiceSpec::Attack {
                available_attacks: self.get_available_attacks(active_pokemon),
            });
        }

        choices.push(ChoiceSpec::EndTurn);

        choices
    }

    fn get_basic_pokemon_choices(&self, player: &PlayerState<'a>) -> Option<ChoiceSpec> {
        let basic_pokemon_indices = player.find_basic_pokemon_in_hand();

        if !basic_pokemon_indices.is_empty() && player.bench.len() < 5 {
            let bench_slots_available = (5 - player.bench.len()) as u8;

            Some(ChoiceSpec::PlayBasicPokemon {
                hand_indices: basic_pokemon_indices,
                bench_slots_available,
            })
        } else {
            None
        }
    }

    fn get_evolution_choices(&self, player: &PlayerState<'a>) -> Option<ChoiceSpec> {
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
            Some(ChoiceSpec::EvolvePokemon {
                hand_indices: evolution_cards,
                valid_targets,
            })
        } else {
            None
        }
    }

    fn get_energy_attachment_choices(&self, player: &PlayerState<'a>) -> Option<ChoiceSpec> {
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

    fn get_trainer_choices(&self, player: &PlayerState<'a>) -> Vec<ChoiceSpec> {
        let mut choices = Vec::new();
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

        choices
    }

    fn get_retreat_choice(&self, player: &PlayerState<'a>) -> Option<ChoiceSpec> {
        if let Some(active_pokemon) = &player.active_pokemon {
            // Check if Pokemon can retreat (not asleep or paralyzed)
            if !active_pokemon
                .status_flags
                .contains(professor_core::card::StatusFlags::Asleep | professor_core::card::StatusFlags::Paralyzed)
            {
                let retreat_cost = active_pokemon.base_pokemon.retreat_cost;
                let available_energy = active_pokemon.attached_energy.len() as u8;

                if available_energy >= retreat_cost && !player.bench.len() <= 5 {
                    return Some(ChoiceSpec::Retreat {
                        required_energy: retreat_cost,
                    });
                }
            }
        }
        None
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

    /// Check if the game is over (win condition met) excluding no draw condition
    /// Returns: Some(winner) if game over, otherwise None
    pub fn is_game_over(&self) -> Option<PlayerID> {
        for (player_idx, player_state) in self.player_state.iter().enumerate() {
            let opponent_idx = player_idx ^ 1;
            let opponent_state = &self.player_state[opponent_idx];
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

    // BEGIN SETUP PHASE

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

    // Choose initial active pokemon
    for (i, agent) in agents.iter_mut().enumerate() {
        let player = &mut game.player_state[i];
        let basic_pokemon_indices = player.find_basic_pokemon_in_hand(); // Never empty due to initial draw check
        loop { // Loop until valid choice is made
            let choice = ChoiceSpec::PlayStarterPokemon {
                hand_indices: basic_pokemon_indices.clone(),
            };
            let action = agent.decide(vec![choice]);
            if let Action::PlayStarterPokemon { hand_index } = action
                && basic_pokemon_indices.contains(&hand_index) {
                // Todo: Faster removal
                let base = player.hand.remove(hand_index as usize);
                let g_pokemon = GPokemon::new(base); // Should always be some() from earlier checks
                player.active_pokemon = g_pokemon;
                break;
            }
        }
    }

    // Update agents with new active Pokemon and bench


    // END SETUP PHASE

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
