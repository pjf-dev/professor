use crossbeam_channel::{Receiver, Sender};
use professor_engine::{Action, ChoiceSpec, PlayerAgent, StepResult};
use std::sync::{Arc, Mutex};

pub struct HumanPlayerAgent {
    step_tx: Sender<StepResult>,
    choices: Arc<Mutex<Option<Vec<ChoiceSpec>>>>,
    decision_rx: Receiver<Action>,
}

impl HumanPlayerAgent {
    pub fn new(
        step_tx: Sender<StepResult>,
        choices: Arc<Mutex<Option<Vec<ChoiceSpec>>>>,
        decision_rx: Receiver<Action>,
    ) -> Self {
        HumanPlayerAgent {
            step_tx,
            choices,
            decision_rx,
        }
    }
}

impl PlayerAgent for HumanPlayerAgent {
    fn decide(&self, choices: &[ChoiceSpec]) -> Action {
        let _ = self.choices.lock().unwrap().replace(choices.to_vec()); // todo: not clone choices
        self.decision_rx.recv().unwrap_or(Action::Panic) // UI thread disconnected
    }

    fn update(&mut self, result: StepResult) {
        self.step_tx.send(result).unwrap();
    }
}
