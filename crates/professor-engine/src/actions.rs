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
