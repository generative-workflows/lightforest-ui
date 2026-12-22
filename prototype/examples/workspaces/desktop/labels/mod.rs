//! Window-local labels and prompts. The address belongs to the region.
mod editor;
mod overlay;

pub use editor::{Editor, Request, listen};
pub use overlay::LabelMode;
