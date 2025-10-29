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
        if self.choices_tx.send(Some(choices.to_vec())).is_err() {
            return Action::Panic;
        }
        let decision = self.decision_rx.recv(); // UI thread disconnected
        if self.choices_tx.send(None).is_err() {
            return Action::Panic;
        };
        match decision {
            Ok(decision) => {
                self.ctx.request_repaint();
                decision
            }
            Err(_) => Action::Panic,
        }
    }

    fn update(&mut self, result: StepResult) {
        if self.step_tx.send(result).is_ok() {
            self.ctx.request_repaint();
        }
    }
}
