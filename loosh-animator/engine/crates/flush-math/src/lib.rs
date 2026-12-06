//! f64 affine geometry. No GPU, GUI or document dependencies.
#![forbid(unsafe_code)]
pub mod transform;
pub mod bounds;
pub use flush_types::Vec2;
pub use transform::*;
pub use bounds::*;
