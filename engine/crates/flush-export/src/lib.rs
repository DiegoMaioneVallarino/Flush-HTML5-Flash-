//! Reference sequence output: affine rectangles and bounded vector paths, normal alpha composition.
#![forbid(unsafe_code)]
pub mod sequence;
pub use sequence::*;

pub mod svg;

pub mod vector;
pub use vector::PathRow;
