use crossbeam_channel::{Receiver, Sender};
use professor_engine::{Action, ChoiceSpec, PlayerAgent, StepResult};

pub struct HumanPlayerAgent {
    step_tx: Sender<StepResult>,
    choices_tx: Sender<Vec<ChoiceSpec>>,
    decision_rx: Receiver<Action>,
}

impl HumanPlayerAgent {
    pub fn new(
        step_tx: Sender<StepResult>,
        choices_tx: Sender<Vec<ChoiceSpec>>,
        decision_rx: Receiver<Action>,
    ) -> Self {
        HumanPlayerAgent {
            step_tx,
            choices_tx,
            decision_rx,
        }
    }
}

impl PlayerAgent for HumanPlayerAgent {
    fn decide(&self, choices: &[ChoiceSpec]) -> Action {
        self.choices_tx.send(choices.to_vec()).unwrap();
        self.decision_rx.recv().unwrap_or(Action::Panic) // UI thread disconnected
    }

    fn update(&mut self, result: StepResult) {
        self.step_tx.send(result).unwrap();
    }
}
