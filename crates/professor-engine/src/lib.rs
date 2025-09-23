pub mod game;
pub mod game_state;

#[cfg(feature = "multi-thread")]
pub type SharedRef<T> = std::sync::Arc<T>;
#[cfg(not(feature = "multi-thread"))]
pub type SharedRef<T> = std::rc::Rc<T>;
