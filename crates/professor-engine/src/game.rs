use crate::game_state::{GPokemon, PlayerState};
use professor_core::CardDB;
use professor_core::card::{Card, CardData, PokemonStage, StatusFlags};
use rand::Rng;

pub enum StepResult<'a> {
    Init(ObservableGameState<'a>),    // Initial game state
    Mulligan(&'a Vec<Vec<&'a Card>>), // Indicates opponent mulliganed and shows each hand that was mulliganed
    Success(Diff<'a>),                // Diff'd game state
    End(Option<PlayerID>),            // Player who won the game, None indicates draw
    Rejected,                         // TODO: Add reason
}

pub enum Diff<'a> {
    None,
    PlayerHand(CardVecDiff<'a>),
    OpponentHand(i8), // Number of cards added or removed from opponent hand
    PlayerBench(PokemonVecDiff<'a>),
    OpponentBench(PokemonVecDiff<'a>),
    PlayerActive(PokemonDiff),
    OpponentActive(Option<GPokemon<'a>>),
    PlayerDiscard(CardVecDiff<'a>),
    OpponentDiscard(CardVecDiff<'a>),
    Stadium(Option<Card>),
    PlayedEnergy(bool),
    PlayedSupporter(bool),
    PlayedStadium(bool),
    Retreated(bool),
}

pub enum CardVecDiff<'a> {
    Added(Vec<&'a Card>), // Cards added to vec
    Removed(Vec<usize>),  // Indices of cards removed from vec
}

pub enum PokemonVecDiff<'a> {
    Added(Vec<&'a GPokemon<'a>>),
    Removed(Vec<usize>),
    Changed(Vec<(usize, GPokemon<'a>)>),
}

// TODO: More diffs
pub enum PokemonDiff {
    Health(i8),          // Add or sub health
    Status(StatusFlags), // Add or remove status, user must XOR with previous flags
}

pub enum BenchDiff<'a> {
    CardDiff(CardVecDiff<'a>),
    PokemonDiff(),
}

pub enum Action {
    Draw(u8),       // Draw n cards
    Prize(Vec<u8>), // Index of prize cards to take
    Pass,           // End turn
}

#[derive(Clone, Copy, Debug)]
pub enum ChoiceSpec {
    Draw(u8),  // Draw up to n cards
    Prize(u8), // Take n prize cards
    Pass,      // Pass turn
}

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

    fn step(&mut self, action: Action) -> StepResult {
        todo!()
    }

    fn get_choices(&self) -> Vec<ChoiceSpec> {
        todo!()
    }

    fn observe(&'a self, pid: PlayerID) -> ObservableGameState<'a> {
        let pid = pid as usize;
        let opp = pid ^ 1; // 0 -> 1, 1 -> 0
        ObservableGameState {
            player_active: self.player_state[pid].active_pokemon.as_ref(),
            opponent_active: self.player_state[opp].active_pokemon.as_ref(),
            player_bench: &self.player_state[pid].bench,
            opponent_bench: &self.player_state[opp].bench,
            player_hand: &self.player_state[pid].hand,
            opponent_hand_count: self.player_state[opp].hand.len() as u8, // hand len should never exceed 60 in theory
            player_discard: &self.player_state[pid].discard,
            opponent_discard: &self.player_state[opp].discard,
            stadium: self.stadium,
            played_energy: self.player_state[pid].played_energy,
            played_supporter: self.player_state[pid].played_supporter,
            played_stadium: self.player_state[pid].played_stadium,
            retreated: self.player_state[pid].retreated,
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
        if draws < 0 {
            // p1 draws
            let choice = ChoiceSpec::Draw((draws * -1) as u8);
            loop {
                let action = agents[0].decide(vec![choice]);
                match action {
                    Action::Draw(n) => {
                        game.player_state[0].draw(n);
                        break;
                    }
                    _ => {} // continue looping until proper action is taken
                }
            }
        } else {
            // p2 draws
            let choice = ChoiceSpec::Draw(draws as u8);
            loop {
                let action = agents[0].decide(vec![choice]);
                match action {
                    Action::Draw(n) => {
                        game.player_state[1].draw(n);
                        break;
                    }
                    _ => {} // continue looping until proper action is taken
                }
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
        let result = game.step(action);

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

/// Game state that is observable by player agents
pub struct ObservableGameState<'a> {
    pub player_active: Option<&'a GPokemon<'a>>,
    pub opponent_active: Option<&'a GPokemon<'a>>,
    pub player_bench: &'a Vec<GPokemon<'a>>,
    pub opponent_bench: &'a Vec<GPokemon<'a>>,
    pub player_hand: &'a Vec<&'a Card>,
    pub opponent_hand_count: u8, // Can only see num cards opponent has
    pub player_discard: &'a Vec<&'a Card>,
    pub opponent_discard: &'a Vec<&'a Card>,
    pub stadium: Option<&'a Card>,
    pub played_energy: bool,
    pub played_supporter: bool,
    pub played_stadium: bool,
    pub retreated: bool,
}

/// PlayerAgent interface trait for library consumers to implement and pass to Game::new()
/// The implementor is meant to store their own internal version of the game state provided by the update function
pub trait PlayerAgent {
    /// Called by the game engine when it requires the PlayerAgent to make a decision
    fn decide(&self, choices: Vec<ChoiceSpec>) -> Action;
    /// Called by the game engine after each step has completed to update the PlayerAgents's internal state
    fn update(&mut self, result: StepResult);
}
