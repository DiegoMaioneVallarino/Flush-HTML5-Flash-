//! Stable resource metadata and reference validation, independent of file I/O.
#![forbid(unsafe_code)]
pub mod registry;
pub use registry::*;

pub mod palette;
