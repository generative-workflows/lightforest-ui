//! Common names for composing a native view. Import specialized controls from
//! their own modules, or use GPUI elements directly alongside kit children.
//!
//! Start with [Theme::app] and [Theme::panel] for application styling.
//! [Theme::row] and [Theme::column] include spacing. The free [row()] and
//! [column()] functions join children edge to edge. The one-argument [button]
//! takes a visible caption. Use [Theme::action] to pass a separate stable key
//! and customize the resulting GPUI element.
//!
//! ```
//! use lightforest_ui::prelude::*;
//!
//! fn volume() -> Div {
//!     column().child(label("Volume")).child(
//!         row().child(button("Lower")).child(button("Raise"))
//!     )
//! }
//!
//! fn settings(cx: &App) -> Result<Div, GridError> {
//!     let ui = Theme::app(cx);
//!     ui.grid(&["controls meter"])?
//!         .cell("controls", ui.panel().child(ui.title("Mixer")).child(volume()))
//!         .cell("meter", ui.panel().child(ui.progress(0.7)))
//!         .build()
//! }
//! ```

pub use crate::{
    defaults::{Button, button},
    forms::ChoiceStyle,
    gesture::Phase,
    layout::{Anchor, Grid, GridError, Template, Track, column, row},
    region::{DockArea, DockLayout, View, region, workspace},
    theme::{TextStyle, Theme, label},
    transfer::{DragSource, DropIndicator, DropLocation, DropTarget},
};
pub use gpui::{App, Div, Entity, Window, div, prelude::*, px, rgb};
