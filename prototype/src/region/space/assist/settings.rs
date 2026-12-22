use std::time::Duration;

/// Floating workspace assistance. Distances are in logical pixels.
/// Override individual fields with struct update syntax and `..Default::default()`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SnapSettings {
    /// Exact alignment radius for a single guide. Zero disables attraction.
    pub alignment_reach: f32,
    /// Additional distance over which the edge catches up with the pointer.
    pub alignment_falloff: f32,
    /// How close existing edges must be to count as a row or canvas neighbor.
    pub layout_tolerance: f32,
    /// Advantage required to switch between two competing landing areas.
    pub switch_margin: f32,
    /// Smallest scale on either axis for an automatic full-gap fit.
    pub min_fit_scale: f32,
    /// Largest scale for full-gap fits and automatic row or column growth.
    pub max_fit_scale: f32,
    /// Maximum ratio between scale factors for automatic fits and for
    /// stretching a row or column to close a gap (at least 1).
    pub aspect_tolerance: f32,
    /// Fraction of the gap's short side within which the centers attract.
    pub gap_reach_fraction: f32,
    pub gap_reach_limit: f32,
    /// Corresponding attraction distance when extending a row or column.
    pub extension_reach_fraction: f32,
    pub extension_reach_limit: f32,
    /// Time over one candidate before a deliberate fit is offered.
    pub hover_delay: Duration,
    /// Travel allowed during a hover before restarting the wait.
    pub hover_slop: f32,
    /// Above this speed in px/s, even a center fit waits for the drag to settle.
    pub pass_through_speed: f32,
    /// Extra aspect flexibility for filling a gap after hovering.
    pub hover_aspect_tolerance: f32,
    /// Pointer distance from a proposed row or column after hovering.
    pub hover_reach: f32,
    /// Added reach for each axis where the neighbor touches the canvas edge.
    pub hover_edge_bonus: f32,
}

impl Default for SnapSettings {
    fn default() -> Self {
        Self {
            alignment_reach: 3.,
            alignment_falloff: 6.,
            layout_tolerance: 5.,
            switch_margin: 8.,
            min_fit_scale: 0.65,
            max_fit_scale: 1.5,
            aspect_tolerance: 1.2,
            gap_reach_fraction: 0.24,
            gap_reach_limit: 56.,
            extension_reach_fraction: 0.30,
            extension_reach_limit: 72.,
            hover_delay: Duration::from_millis(120),
            hover_slop: 8.,
            pass_through_speed: 500.,
            hover_aspect_tolerance: 1.5,
            hover_reach: 24.,
            hover_edge_bonus: 32.,
        }
    }
}
