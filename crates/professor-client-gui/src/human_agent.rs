use crossbeam_channel::{Receiver, Sender};
use professor_engine::{Action, ChoiceSpec, PlayerAgent, StepResult};

pub struct HumanPlayerAgent {
    step_tx: Sender<StepResult>,
    choices_tx: Sender<Option<Vec<ChoiceSpec>>>,
    decision_rx: Receiver<Action>,
    ctx: egui::Context,
}

impl HumanPlayerAgent {
    pub fn new(
        step_tx: Sender<StepResult>,
        choices_tx: Sender<Option<Vec<ChoiceSpec>>>,
        decision_rx: Receiver<Action>,
        ctx: egui::Context,
    ) -> Self {
        HumanPlayerAgent {
            step_tx,
            choices_tx,
            decision_rx,
            ctx,
        }
    }
}

impl PlayerAgent for HumanPlayerAgent {
    fn decide(&self, choices: &[ChoiceSpec]) -> Action {
        self.choices_tx.send(Some(choices.to_vec())).unwrap();
        let decision = self.decision_rx.recv().unwrap_or(Action::Panic); // UI thread disconnected
        if let Err(_) = self.choices_tx.send(None) {
            return Action::Panic;
        };
        self.ctx.request_repaint();
        decision
    }

    fn update(&mut self, result: StepResult) {
        self.step_tx.send(result).unwrap();
        self.ctx.request_repaint();
    }
}
