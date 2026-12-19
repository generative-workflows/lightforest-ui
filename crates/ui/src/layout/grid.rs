use std::mem;

use gpui::{
    AnyElement, App, Div, IntoElement, ParentElement, Pixels, RenderOnce, StyleRefinement, Styled,
    Window, container_query, div, px,
};

/// How the grid divides its width into equal columns.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Columns {
    /// Keep the column count as the grid resizes. Zero becomes one.
    Fixed(u16),
    /// Fit as many columns as possible, down to one in a narrow container.
    AutoFit { min_width: Pixels },
}

/// Arrange children in row order. Set spacing with GPUI's `.gap(...)`.
/// AutoFit fills its parent by default and needs a bounded width and height.
pub fn grid(columns: Columns) -> Grid {
    let container = div().min_w_0().min_h_0();
    let container = match columns {
        Columns::Fixed(count) => container.grid().grid_cols(count.clamp(1, i16::MAX as u16)),
        Columns::AutoFit { .. } => container.size_full(),
    };
    Grid {
        columns,
        container,
        children: Vec::new(),
    }
}

#[derive(IntoElement)]
pub struct Grid {
    columns: Columns,
    container: Div,
    children: Vec<AnyElement>,
}

impl ParentElement for Grid {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        match self.columns {
            Columns::Fixed(_) => self.container.extend(elements),
            Columns::AutoFit { .. } => self.children.extend(elements),
        }
    }
}

impl Styled for Grid {
    fn style(&mut self) -> &mut StyleRefinement {
        self.container.style()
    }
}

impl Grid {
    /// Finish the grid so GPUI listeners can be attached to its container.
    pub fn into_div(mut self) -> Div {
        match self.columns {
            Columns::Fixed(_) => self.container,
            Columns::AutoFit { min_width } => {
                // Resolve the horizontal gap against the allocated content width,
                // then give both gap settings to the actual grid.
                let gap = mem::take(&mut self.container.style().gap);
                self.container
                    .child(container_query(move |size, window, _| {
                        let spacing = gap
                            .width
                            .unwrap_or_default()
                            .to_pixels(size.width.into(), window.rem_size());
                        let count =
                            fit_columns(size.width, min_width, spacing, self.children.len());
                        let mut inner = div().grid().grid_cols(count).size_full();
                        inner.style().gap = gap;
                        inner.children(self.children)
                    }))
            }
        }
    }
}

impl RenderOnce for Grid {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        self.into_div()
    }
}

fn fit_columns(width: Pixels, min_width: Pixels, gap: Pixels, children: usize) -> u16 {
    let gap = gap.max(px(0.));
    let count = (width + gap) / (min_width.max(px(1.)) + gap);
    // GPUI uses signed 16-bit grid lines. Empty grids still need a valid track.
    let limit = children.clamp(1, i16::MAX as usize) as u16;
    (count.floor() as u16).clamp(1, limit)
}
