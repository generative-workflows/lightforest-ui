//! A GPUI surface for a single layout. Region entities belong to the caller.
mod gesture;
mod handles;
#[cfg(test)]
mod properties;
mod surface;

pub use surface::{RegionDroppedOutside, Space, SpaceElement, space};
