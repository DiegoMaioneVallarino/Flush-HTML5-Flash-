//! Backend-neutral drawing plan and an opaque CPU reference renderer for A01.
//! No document ownership, GUI, GPU allocation or animation evaluation.
pub mod plan;
pub mod headless;
pub use plan::{LabScene, RenderPlan, SolidRect, RenderError, MAX_PIXELS, MAX_RECTS};
pub use headless::{render_rgba, write_png, write_rgba_png};
