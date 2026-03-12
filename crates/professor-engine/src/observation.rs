use crate::game_state::GPokemon;
use crate::{ActiveDiff, BenchDiff, CardVecDiff, Diff, GCard, PokemonDiff};
use professor_core::types::SharedCard;

/// Game state that is observable by player agents
#[derive(Debug)]
pub struct ObservedGameState {
    pub player_active: Option<GPokemon>,
    pub opponent_active: Option<GPokemon>,
    pub player_bench: Vec<Option<GPokemon>>,
    pub opponent_bench: Vec<Option<GPokemon>>,
    pub player_hand: Vec<SharedCard>,
    pub opponent_hand_count: u8, // Can only see num cards opponent has
    pub player_discard: Vec<SharedCard>,
    pub opponent_discard: Vec<SharedCard>,
    pub player_prize: Vec<bool>,
    pub opponent_prize: Vec<bool>,
    pub stadium: Option<SharedCard>,
    pub played_energy: bool,
    pub played_supporter: bool,
    pub played_stadium: bool,
    pub retreated: bool,
}
impl Default for ObservedGameState {
    fn default() -> ObservedGameState {
        Self {
            player_bench: vec![None; 5],
            opponent_bench: vec![None; 5],
            player_prize: vec![false; 6],
            opponent_prize: vec![false; 6],
            // Default
            player_active: None,
            opponent_active: None,
            player_hand: vec![],
            opponent_hand_count: 0,
            player_discard: vec![],
            opponent_discard: vec![],
            stadium: None,
            played_energy: false,
            played_supporter: false,
            played_stadium: false,
            retreated: false,
        }
    }
}

impl ObservedGameState {
    pub fn apply_diff(&mut self, diff: Diff) {
        match diff {
            Diff::None => {}
            Diff::PlayerHand(hand_diff) => apply_card_vec_diff(hand_diff, &mut self.player_hand),
            Diff::OpponentHand(n) => {
                self.opponent_hand_count = (self.opponent_hand_count as i8 + n) as u8;
            }
            Diff::PlayerBench(bench_diff) => apply_bench_diff(bench_diff, &mut self.player_bench),
            Diff::OpponentBench(bench_diff) => {
                apply_bench_diff(bench_diff, &mut self.opponent_bench)
            }
            Diff::PlayerActive(active_diff) => {
                apply_active_diff(active_diff, &mut self.player_active)
            }
            Diff::OpponentActive(active_diff) => {
                apply_active_diff(active_diff, &mut self.opponent_active)
            }
            Diff::PlayerDiscard(discard_diff) => {
                apply_card_vec_diff(discard_diff, &mut self.player_discard)
            }
            Diff::OpponentDiscard(discard_diff) => {
                apply_card_vec_diff(discard_diff, &mut self.opponent_discard)
            }
            Diff::Stadium(stadium_diff) => self.stadium = stadium_diff,
            Diff::PlayerPrize(prizes_taken) => {
                apply_prize_diff(prizes_taken, &mut self.player_prize)
            }
            Diff::OpponentPrize(prizes_taken) => {
                apply_prize_diff(prizes_taken, &mut self.opponent_prize)
            }
        }
    }
}

fn apply_prize_diff(prizes_taken: Vec<u8>, prize_vec: &mut [bool]) {
    for idx in prizes_taken {
        let idx = idx as usize;
        if idx < prize_vec.len() {
            prize_vec[idx] = true;
        }
    }
}

fn apply_card_vec_diff(diff: CardVecDiff, card_vec: &mut Vec<SharedCard>) {
    match diff {
        CardVecDiff::Added(cards) => card_vec.extend(cards),
        CardVecDiff::Removed(mut card_idxes) => {
            card_idxes.sort_unstable();
            for idx in card_idxes.into_iter().rev() {
                // not the best performance, possibly optimize later
                card_vec.remove(idx);
            }
        }
    }
}

fn apply_bench_diff(diff: BenchDiff, bench: &mut [Option<GPokemon>]) {
    match diff {
        BenchDiff::Added(idx, pokemon) => {
            bench[idx] = Some(pokemon);
        }
        BenchDiff::Removed(idx) => {
            bench[idx] = None;
        }
        BenchDiff::Changed(idx, pokemon_diff) => {
            let pokemon = bench.get_mut(idx).and_then(|p| p.as_mut()).unwrap();
            for diff in pokemon_diff {
                apply_pokemon_diff(diff, pokemon);
            }
        }
        BenchDiff::Knockout(idx) => {
            bench[idx] = None;
        }
    }
}

fn apply_active_diff(diff: ActiveDiff, active: &mut Option<GPokemon>) {
    match diff {
        ActiveDiff::Added(pokemon) => {
            let _ = active.replace(pokemon);
        }
        ActiveDiff::Retreated => {
            let _ = active.take();
        }
        ActiveDiff::Changed(changes) => {
            if let Some(active) = active {
                for diff in changes {
                    apply_pokemon_diff(diff, active);
                }
            }
        }
        ActiveDiff::Knockout => {
            active.take();
        }
    }
}

fn apply_pokemon_diff(diff: PokemonDiff, pokemon: &mut GPokemon) {
    match diff {
        PokemonDiff::Health(i) => {
            let new_hp = pokemon.current_hp as i16 + i;
            if new_hp < 0 {
                pokemon.current_hp = 0;
            } else if new_hp > pokemon.base_typed().base_hp as i16 {
                pokemon.current_hp = pokemon.base_typed().base_hp;
            } else {
                pokemon.current_hp = new_hp as u16;
            }
        }
        PokemonDiff::Status(status_flags) => pokemon.status_flags ^= status_flags,
        PokemonDiff::EnergyAttached(energy) => pokemon.attached_energy.push(energy),
        PokemonDiff::EnergyDetached(energy_idxes) => {
            for idx in energy_idxes {
                pokemon.attached_energy.remove(idx);
            }
        }
        PokemonDiff::ToolAttached(tool) => pokemon.attached_tool = Some(tool),
        PokemonDiff::Evolved(new_pokemon) => {
            let _ = std::mem::replace(pokemon, new_pokemon);
        }
    }
}
