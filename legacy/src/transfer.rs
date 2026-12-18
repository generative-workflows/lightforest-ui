//! Attach typed drag and drop to ordinary GPUI surfaces. Use a stable ID on
//! the source. The receiving application decides what to do with the value.
//!
//! ```
//! use lightforest_ui::prelude::*;
//!
//! fn shelf(id: u64, show: impl Fn(u64, &mut App) + 'static) -> Div {
//!     let source = DragSource::new(id, "Sunrise");
//!     let target = DropTarget::new(move |asset: &u64, _, cx| show(*asset, cx));
//!     row().size_full()
//!         .child(source.attach(div().id("file").child(label("Sunrise"))))
//!         .child(target.attach(div().flex_1().h_full().child(label("Preview"))))
//! }
//! ```

mod indicator;
mod scroll;
mod source;
mod target;

pub use indicator::DropIndicator;
pub use source::DragSource;
pub use target::{DropLocation, DropTarget};
