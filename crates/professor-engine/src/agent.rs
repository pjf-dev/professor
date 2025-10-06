use crate::actions::{Action, ChoiceSpec};
use crate::step_result::StepResult;

/// PlayerAgent interface trait for library consumers to implement and pass to Game::new()
/// The implementor is meant to store their own internal version of the game state provided by the update function
pub trait PlayerAgent {
    /// Called by the game engine when it requires the PlayerAgent to make a decision
    fn decide(&self, choices: &Vec<ChoiceSpec>) -> Action;
    /// Called by the game engine after each step has completed to update the PlayerAgents's internal state
    fn update(&mut self, result: StepResult);
}
