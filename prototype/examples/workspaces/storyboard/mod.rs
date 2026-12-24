//! Stage and Timing are example views of one edit.
mod edit;
mod views;

#[cfg(all(test, feature = "capture"))]
pub mod checks;

pub use views::parts;
