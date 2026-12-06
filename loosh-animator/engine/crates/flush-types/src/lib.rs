//! Backend-independent domain identifiers and V01 property contracts.
#![forbid(unsafe_code)]
pub mod ids;
pub mod properties;
pub use ids::*;
pub use properties::*;
