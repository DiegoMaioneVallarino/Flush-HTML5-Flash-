//! Authored tracks and deterministic sampling, independent of document and UI.
#![forbid(unsafe_code)]
pub mod time;
pub mod tracks;
pub mod evaluate;
pub mod exposure;
pub use time::*;
pub use tracks::*;
pub use evaluate::*;
pub use exposure::*;
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum AnimationError { InvalidTime, OutOfRange, InvalidValue, DuplicateTime, DuplicateIdentity, MissingKey, BudgetExceeded }
