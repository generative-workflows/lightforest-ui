//! Validated rectangular areas, independent of the controls placed into them.
use std::{
    collections::{BTreeMap, BTreeSet},
    rc::Rc,
};

use gpui::{
    AnyElement,
    AvailableSpace::{Definite, MaxContent},
    Div, canvas, div, point,
    prelude::*,
    px, size,
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Track {
    Pixels(f32),
    Fraction(f32),
    /// Size to the largest child wholly in this track. Rows measure after widths resolve.
    Content,
}

#[derive(Debug, PartialEq, Eq)]
pub enum GridError {
    UnevenRows,
    TrackCount,
    InvalidSize,
    NonRectangular(String),
    Unexpected(String),
    Missing(String),
    Duplicate(String),
}
impl std::fmt::Display for GridError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Invalid grid: {self:?}")
    }
}
impl std::error::Error for GridError {}

#[derive(Clone, Copy, Debug)]
struct Area {
    left: usize,
    top: usize,
    right: usize,
    bottom: usize,
    count: usize,
}

#[derive(Clone, Debug)]
pub struct Template {
    areas: Rc<BTreeMap<String, Area>>,
    columns: Vec<Track>,
    rows: Vec<Track>,
}

impl Template {
    /// Repeat names to span cells. A dot reserves empty space.
    pub fn new(lines: &[&str]) -> Result<Self, GridError> {
        let width = lines.first().map_or(0, |l| l.split_whitespace().count());
        if width == 0 {
            return Err(GridError::UnevenRows);
        }
        let mut areas = BTreeMap::new();
        for (y, line) in lines.iter().enumerate() {
            if line.split_whitespace().count() != width {
                return Err(GridError::UnevenRows);
            }
            for (x, key) in line.split_whitespace().enumerate() {
                if key == "." {
                    continue;
                }
                let a = areas.entry(key.to_owned()).or_insert(Area {
                    left: x,
                    top: y,
                    right: x,
                    bottom: y,
                    count: 0,
                });
                a.left = a.left.min(x);
                a.right = a.right.max(x);
                a.bottom = y;
                a.count += 1;
            }
        }
        for (name, a) in &areas {
            if a.count != (1 + a.right - a.left) * (1 + a.bottom - a.top) {
                return Err(GridError::NonRectangular(name.clone()));
            }
        }
        Ok(Self {
            areas: Rc::new(areas),
            columns: vec![Track::Fraction(1.); width],
            rows: vec![Track::Fraction(1.); lines.len()],
        })
    }

    pub fn tracks(mut self, columns: &[Track], rows: &[Track]) -> Result<Self, GridError> {
        if self.columns.len() != columns.len() || self.rows.len() != rows.len() {
            return Err(GridError::TrackCount);
        }
        for track in columns.iter().chain(rows) {
            let &(Track::Pixels(x) | Track::Fraction(x)) = track else {
                continue;
            };
            if !x.is_finite() || x <= 0. {
                return Err(GridError::InvalidSize);
            }
        }
        self.columns.copy_from_slice(columns);
        self.rows.copy_from_slice(rows);
        Ok(self)
    }
}

fn spans(tracks: &[Track], size: f32, gap: f32) -> Vec<(f32, f32)> {
    let gap = gap.min(size / (tracks.len().saturating_sub(1).max(1) as f32));
    let room = (size - gap * (tracks.len() - 1) as f32).max(0.);
    let (mut fixed, mut weight) = (0., 0.);
    for track in tracks {
        match track {
            Track::Pixels(v) => fixed += v,
            Track::Fraction(v) => weight += v,
            Track::Content => {}
        }
    }
    let mut x = 0.;
    tracks
        .iter()
        .map(|track| {
            let width = match track {
                Track::Pixels(v) => v * (room / fixed).min(1.),
                Track::Fraction(v) => (v / weight) * (room - fixed).max(0.),
                Track::Content => 0.,
            };
            let start = x;
            x += width + gap;
            (start, start + width)
        })
        .collect()
}

fn grow(tracks: &mut [Track], i: usize, value: f32) {
    let previous = if let Track::Pixels(n) = tracks[i] {
        n
    } else {
        0.
    };
    tracks[i] = Track::Pixels(value.max(previous));
}

/// Cells retain their IDs and insertion order when the layout changes.
pub struct Grid {
    wide: Template,
    compact: Option<(f32, Template)>,
    gap: f32,
    cells: Vec<(String, AnyElement)>,
}
impl Grid {
    pub fn new(wide: Template) -> Self {
        Self {
            wide,
            compact: None,
            gap: 0.,
            cells: Vec::new(),
        }
    }
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap.max(0.);
        self
    }
    pub fn compact(mut self, below: f32, layout: Template) -> Self {
        self.compact = Some((below, layout));
        self
    }
    pub fn cell(mut self, key: impl Into<String>, content: impl IntoElement) -> Self {
        self.cells.push((key.into(), content.into_any_element()));
        self
    }
    pub fn build(self) -> Result<Div, GridError> {
        let mut names = BTreeSet::new();
        for (key, _) in &self.cells {
            if !names.insert(key.as_str()) {
                return Err(GridError::Duplicate(key.clone()));
            }
        }
        for layout in std::iter::once(&self.wide).chain(self.compact.as_ref().map(|(_, t)| t)) {
            for &name in &names {
                if !layout.areas.contains_key(name) {
                    return Err(GridError::Unexpected(name.to_owned()));
                }
            }
            if layout.areas.len() != names.len()
                && let Some(name) = layout.areas.keys().find(|k| !names.contains(k.as_str()))
            {
                return Err(GridError::Missing(name.clone()));
            }
        }
        Ok(div().size_full().min_w_0().min_h_0().child(
            canvas(
                move |bounds, w, cx| {
                    let width = f32::from(bounds.size.width);
                    let layout = self
                        .compact
                        .filter(|(at, _)| width < *at)
                        .map_or(self.wide, |(_, t)| t);
                    let mut cells = self
                        .cells
                        .into_iter()
                        .map(|(key, child)| {
                            let area = layout.areas[&key];
                            (
                                area,
                                div().id(key).size_full().child(child).into_any_element(),
                            )
                        })
                        .collect::<Vec<_>>();
                    let mut cols = layout.columns.clone();
                    if cols.contains(&Track::Content) {
                        for (a, el) in &mut cells {
                            if a.left == a.right && layout.columns[a.left] == Track::Content {
                                let natural =
                                    el.layout_as_root(size(MaxContent, MaxContent), w, cx);
                                grow(&mut cols, a.left, natural.width.into());
                            }
                        }
                    }
                    let xs = spans(&cols, width, self.gap);
                    let cell_width = |a: &Area| px(xs[a.right].1 - xs[a.left].0);
                    let mut rows = layout.rows.clone();
                    if rows.contains(&Track::Content) {
                        for (a, el) in &mut cells {
                            if a.top == a.bottom && layout.rows[a.top] == Track::Content {
                                let natural = el.layout_as_root(
                                    size(Definite(cell_width(a)), MaxContent),
                                    w,
                                    cx,
                                );
                                grow(&mut rows, a.top, natural.height.into());
                            }
                        }
                    }
                    let ys = spans(&rows, bounds.size.height.into(), self.gap);
                    for (a, el) in &mut cells {
                        let origin = bounds.origin + point(px(xs[a.left].0), px(ys[a.top].0));
                        let space = size(
                            Definite(cell_width(a)),
                            Definite(px(ys[a.bottom].1 - ys[a.top].0)),
                        );
                        el.prepaint_as_root(origin, space, w, cx);
                    }
                    cells
                },
                |_, mut cells, w, cx| {
                    for (_, el) in &mut cells {
                        el.paint(w, cx)
                    }
                },
            )
            .size_full(),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rectangles_and_holes() {
        let map = Template::new(&["a a b", "c . b"]).unwrap();
        assert_eq!(map.areas["b"].bottom, 1);
        assert!(matches!(
            Template::new(&["a a", "a ."]),
            Err(GridError::NonRectangular(_))
        ));
        assert!(Template::new(&["a b", "c"]).is_err());
        assert!(matches!(
            Grid::new(map).cell("a", div()).cell("a", div()).build(),
            Err(GridError::Duplicate(_))
        ));
    }
    #[test]
    fn compact_needs_the_same_cells() {
        let map = Template::new(&["a b"]).unwrap();
        let compact = Template::new(&["a", "c"]).unwrap();
        assert!(matches!(
            Grid::new(map)
                .compact(300., compact)
                .cell("a", div())
                .cell("b", div())
                .build(),
            Err(GridError::Unexpected(_))
        ));
    }
    #[test]
    fn fixed_tracks_leave_space_for_fractions() {
        let tracks = [Track::Pixels(30.), Track::Fraction(1.), Track::Fraction(2.)];
        assert_eq!(
            spans(&tracks, 100., 5.),
            [(0., 30.), (35., 55.), (60., 100.)]
        );
        assert_eq!(spans(&tracks, 10., 5.)[2], (10., 10.));
    }
}
