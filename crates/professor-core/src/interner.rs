use indexmap::IndexSet;
use std::hash::Hash;

pub type InternId = u32;

#[derive(Debug)]
pub struct Interner<T: Eq + Hash> {
    interns: IndexSet<T>,
}

impl<T: Eq + Hash> Interner<T> {
    pub fn new() -> Self {
        Self {
            interns: IndexSet::new(),
        }
    }
    pub fn intern(&mut self, item: T) -> u32 {
        match self.interns.get_index_of(&item) {
            Some(index) => index as u32,
            None => {
                self.interns.insert(item);
                self.interns.len() as u32 - 1
            }
        }
    }
    pub fn into_vec(self) -> Vec<T> {
        self.interns.into_iter().collect()
    }
}
