//! Authoritative authored project data. No GUI, renderer, playback or history.
#![forbid(unsafe_code)]
pub mod entity;
pub mod project;
pub use entity::*;
pub use project::*;
