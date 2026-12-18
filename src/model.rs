//! Static triangle models. A host can share a renderer and uploaded geometry
//! across views. Each mounted viewport owns its own frame and input state.
//! File access, decoding and application actions belong to the caller.
//!
//! ```
//! use lightforest_ui::{model::{Model, ModelView}, prelude::*};
//!
//! fn preview(model: &Model, view: ModelView,
//!            change: impl Fn(ModelView, Phase, &mut App) + 'static) -> impl IntoElement {
//!     view.viewport("preview", model, change)
//! }
//! ```
mod axes;
mod camera;
mod frame;
mod gpu;
mod mesh;
mod viewport;

pub use camera::{Axis, Camera, ModelView};
pub use gpu::{Model, Renderer};
pub use mesh::{Material, MeshPart, Vertex};
