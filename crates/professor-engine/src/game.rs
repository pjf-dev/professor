use crate::actions::{Action, AttackChoice, ChoiceSpec, PokemonTarget};
use crate::agent::PlayerAgent;
use crate::game_state::{GPokemon, GameState, PlayerState};
use crate::step_result::{ActiveDiff, BenchDiff, Diff, StepResult};
use professor_core::CardDB;
use professor_core::card::{Card, CardData, PokemonStage};
use rand::Rng;

#[derive(Clone, Copy, Debug)]
pub enum PlayerID {
    P1 = 0,
    P2 = 1,
}
impl PlayerID {
    pub fn from_u8(n: u8) -> Option<Self> {
        match n {
            0 => Some(PlayerID::P1),
            1 => Some(PlayerID::P2),
            _ => None,
        }
    }
    /// Invert player ID
    /// P1 -> P2
    /// P2 -> P1
    pub fn invert(&self) -> PlayerID {
        match self {
            PlayerID::P1 => PlayerID::P2,
            PlayerID::P2 => PlayerID::P1,
        }
    }
}

pub struct Game<'a, R: Rng> {
    _card_db: &'a CardDB,
    rng: R,
    agents: [Box<dyn PlayerAgent>; 2],
    state: GameState<'a>,
    choices: Vec<ChoiceSpec>,
}

impl<'a, R: Rng> Game<'a, R> {
    pub fn new(
        card_db: &'a CardDB,
        p1: ([&'a Card; 60], Box<dyn PlayerAgent>),
        p2: ([&'a Card; 60], Box<dyn PlayerAgent>),
        rng: R,
    ) -> Self {
        // TODO: Deck validation
        let p1_state = PlayerState::new(p1.0);
        let p2_state = PlayerState::new(p2.0);
        Self {
            _card_db: card_db,
            rng,
            agents: [p1.1, p2.1],
            state: GameState::new(p1_state, p2_state),
            choices: Vec::new(),
        }
    }

    /// ## Start game loop:
    ///   - Setup
    ///   - Get legal moves for current player
    ///   - Ask agent to decide move
    ///   - Call step function with agents choice <-- most important stuff is here
    ///   - Update agent w/ step result
    ///   - Repeat until game over
    pub fn run(mut self) -> Option<PlayerID> {
        self.setup();

        // Start game loop
        loop {
            // This is literally the whole game loop
            // Get choices -> Agent decides -> Call step function -> Update agent w/ result -> Repeat
            self.choices = self.get_choices(); // Save for later checking
            let turn = self.state.turn;
            let pid = turn as usize;
            let opp = pid ^ 1;
            let action = self.agents[pid].decide(&self.choices);
            let result = self.step(action);
            match result {
                StepResult::Init(_) | StepResult::Mulligan(_) // Should never be reported by game::step
                | StepResult::Update(_) => {} // Only used for reporting to opponent agent
                StepResult::Success(diff) => {
                    let sanitized = diff.iter().map(|diff| diff.sanitize()).collect();
                    self.agents[pid].update(StepResult::Success(diff));
                    self.agents[opp].update(StepResult::Update(sanitized));
                }
                StepResult::End(winner) => {
                    self.agents[pid].update(result);
                    // need to flip since StepResult is in perspective of current player
                    self.agents[opp].update(StepResult::End(winner.map(|winner| !winner)));
                    return winner.map(|winner| if winner { turn } else { turn.invert() });
                },
                StepResult::Rejected => self.agents[pid].update(result), // Only update player agent whose action got rejected
            }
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
    fn setup(&mut self) -> bool {
        if self.state.started {
            return false; // Maybe throw an error instead
        }
        // "Flip coin" deciding first player
        self.state.turn = if self.rng.random::<bool>() {
            PlayerID::P1
        } else {
            PlayerID::P2
        };
        // Initially shuffle and draw cards for both players, noting mulligans
        let p1_mulligans = self.state.player_state[0].init_draw_and_check(&mut self.rng);
        let p2_mulligans = self.state.player_state[1].init_draw_and_check(&mut self.rng);

        // determine draws, negative indicates p1 draws, positive indicates p2 draws
        let draws: isize = p1_mulligans.len() as isize - p2_mulligans.len() as isize;

        // Display mulliganed hands to both players
        if p1_mulligans.len() > 0 {
            self.agents[0].update(StepResult::Mulligan(&p1_mulligans));
            self.agents[1].update(StepResult::Mulligan(&p1_mulligans));
        }
        if p2_mulligans.len() > 0 {
            self.agents[1].update(StepResult::Mulligan(&p2_mulligans));
            self.agents[0].update(StepResult::Mulligan(&p2_mulligans));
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
            let choice = vec![ChoiceSpec::Draw(draws)];
            loop {
                let action = self.agents[pid].decide(&choice);
                match action {
                    Action::Draw(n) => {
                        self.state.player_state[pid].draw(n);
                        break;
                    }
                    _ => {} // continue looping until proper action is taken
                }
            }
        }

        // Update both agents with initial state
        let p1_obs = self.state.observe(PlayerID::P1);
        self.agents[0].update(StepResult::Init(p1_obs));
        let p2_obs = self.state.observe(PlayerID::P2);
        self.agents[1].update(StepResult::Init(p2_obs));

        // Choose initial active & benched pokemon
        for (i, agent) in self.agents.iter_mut().enumerate() {
            let player = &mut self.state.player_state[i];
            let mut basic_pokemon_indices = player.find_basic_pokemon_in_hand(); // Never empty due to initial draw check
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
                    // Remove chosen card from basic pokemon indexes to reuse later in initial benched choice
                    basic_pokemon_indices
                        .remove(basic_pokemon_indices.binary_search(&hand_index).unwrap());
                    let g_pokemon = GPokemon::new(base); // Should always be some() from earlier checks
                    player.active_pokemon = g_pokemon;
                    // update player with new active, opponent updated later
                    agent.update(StepResult::Success(vec![Diff::PlayerActive(
                        ActiveDiff::Added(base),
                    )]));
                    break;
                }
            }
            // choose benched (if available)
            let mut choices: Option<Vec<ChoiceSpec>> = None;
            while basic_pokemon_indices.len() > 0 && player.bench.len() < 5 {
                if choices.is_none() {
                    choices = Some(vec![
                        ChoiceSpec::PlayBasicPokemon {
                            hand_indices: basic_pokemon_indices.clone(),
                            bench_slots_available: (5 - player.bench.len()) as u8,
                        },
                        ChoiceSpec::Pass, // can choose to not bench any
                    ]);
                }
                let action = agent.decide(&choices.as_ref().unwrap()); // Safe unwrap since we always set choices if none
                match action {
                    Action::Pass => break, // do nothing and continue to next part of setup
                    Action::PlayBasicPokemon { hand_index } => {
                        let base = player.hand.remove(hand_index as usize);
                        basic_pokemon_indices
                            .remove(basic_pokemon_indices.binary_search(&hand_index).unwrap());
                        let g_pokemon = GPokemon::new(base).unwrap();
                        // Update player with new bench, opponent updated later
                        player.bench.push(g_pokemon);
                        agent.update(StepResult::Success(vec![Diff::PlayerActive(
                            ActiveDiff::Added(base),
                        )]));
                        choices = None;
                    }
                    _ => continue, // Continue looping
                }
            }
        }

        // Update agents with opponents active Pokemon and bench
        for (i, agent) in self.agents.iter_mut().enumerate() {
            let opponent = &self.state.player_state[i ^ 1];
            let active_diff = ActiveDiff::Added(opponent.active_pokemon.as_ref().unwrap().base);
            let bench_diff =
                BenchDiff::Added(opponent.bench.iter().map(|card| card.base).collect());
            agent.update(StepResult::Update(vec![
                Diff::OpponentActive(active_diff),
                Diff::OpponentBench(bench_diff),
            ]));
        }

        self.state.started = true;
        true
    }

    fn step(&self, _action: Action) -> StepResult<'a> {
        todo!()
    }

    fn get_choices(&self) -> Vec<ChoiceSpec> {
        let pid = self.state.turn as usize;
        let player = &self.state.player_state[pid];

        let mut choices = Vec::new();

        if player.active_pokemon.is_none() && !player.bench.is_empty() {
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
            if !active_pokemon.status_flags.contains(
                professor_core::card::StatusFlags::Asleep
                    | professor_core::card::StatusFlags::Paralyzed,
            ) {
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
}
