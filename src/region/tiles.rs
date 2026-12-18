//! A binary split tree. Hosts own the views, focus and pointer gestures.
//! Coordinates and drag deltas are in logical pixels relative to the same surface.

#[cfg(test)]
mod tests;
mod tree;

use std::mem;
use tree::{Node, Split};

pub type Id = u64;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    Left,
    Right,
    Up,
    Down,
}

impl Direction {
    fn horizontal(self) -> bool {
        matches!(self, Self::Left | Self::Right)
    }

    fn opposite(self) -> Self {
        match self {
            Self::Left => Self::Right,
            Self::Right => Self::Left,
            Self::Up => Self::Down,
            Self::Down => Self::Up,
        }
    }

    fn leading(self) -> bool {
        matches!(self, Self::Left | Self::Up)
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Tiles {
    root: Option<Node>,
}

impl Rect {
    fn extent(self, horizontal: bool) -> f32 {
        if horizontal { self.w } else { self.h }
    }

    fn split(self, horizontal: bool, fraction: f32) -> [Self; 2] {
        let size = self.extent(horizontal);
        let first = size * fraction;
        let last = size - first;
        if horizontal {
            [
                Self { w: first, ..self },
                Self {
                    x: self.x + first,
                    w: last,
                    ..self
                },
            ]
        } else {
            [
                Self { h: first, ..self },
                Self {
                    y: self.y + first,
                    h: last,
                    ..self
                },
            ]
        }
    }

    // Gutters are carved out only at internal edges. Split positions, focus
    // and drag distances therefore never depend on the theme's gutter width.
    fn inset(self, outer: Self, gap: f32) -> Self {
        let pad = |x: f32, w: f32, origin: f32, width: f32| {
            let half = 0.5 * gap.clamp(0., (w - 1.).max(0.));
            let start = if x > origin { half } else { 0. };
            let end = if x + w < origin + width - 0.001 {
                half
            } else {
                0.
            };
            (x + start, w - start - end)
        };
        let (x, w) = pad(self.x, self.w, outer.x, outer.w);
        let (y, h) = pad(self.y, self.h, outer.y, outer.h);
        Self { x, y, w, h }
    }

    fn edge(self, side: Direction) -> f32 {
        match side {
            Direction::Left => self.x,
            Direction::Right => self.x + self.w,
            Direction::Up => self.y,
            Direction::Down => self.y + self.h,
        }
    }
}

impl Tiles {
    pub fn is_empty(&self) -> bool {
        self.root.as_ref().is_none_or(Node::is_empty)
    }

    /// Leaves are returned in tree order. No exterior padding is added.
    pub fn layout(&self, bounds: Rect, gap: f32) -> Vec<(Id, Rect)> {
        let mut tiles = Vec::new();
        if let Some(root) = &self.root {
            root.visit(bounds, &mut |id, r| tiles.push((id, r.inset(bounds, gap))));
        }
        tiles
    }

    pub fn ids(&self) -> Vec<Id> {
        let mut ids = Vec::new();
        if let Some(root) = &self.root {
            root.visit(Rect::default(), &mut |id, _| ids.push(id));
        }
        ids
    }

    pub fn contains(&self, id: Id) -> bool {
        self.root.as_ref().is_some_and(|root| root.contains(id))
    }

    /// Leave a noninteractive hole while the region is being resized freely.
    /// Reinserting the same ID without a requested side restores its split.
    pub fn reserve(&mut self, id: Id) {
        let Some(root) = &mut self.root else { return };
        if let Some(path) = root.path(id) {
            *root.at(&path, Rect::default()).0 = Node::Reserved(id);
        }
    }

    /// Move or add a tile beside an anchor. With no anchor, split the largest
    /// remaining tile. Automatic splits follow the longer axis at insertion.
    pub fn insert(&mut self, id: Id, anchor: Option<Id>, side: Option<Direction>, bounds: Rect) {
        if side.is_none()
            && let Some(root) = &mut self.root
            && let Some(path) = root.slot_path(id)
            && let (leaf @ Node::Reserved(_), _) = root.at(&path, bounds)
        {
            *leaf = Node::Tile(id);
            return;
        }
        if anchor == Some(id) && self.contains(id) {
            return;
        }
        self.remove(id);
        let Some(root) = &mut self.root else {
            self.root = Some(Node::Tile(id));
            return;
        };
        let path = anchor.and_then(|key| root.path(key)).or_else(|| {
            let mut largest = None;
            root.visit(bounds, &mut |key, r| {
                if largest.is_none_or(|(_, area)| r.w * r.h > area) {
                    largest = Some((key, r.w * r.h));
                }
            });
            largest.and_then(|(key, _)| root.path(key))
        });
        let Some(path) = path else {
            // Adding a new tile to an entirely floating workspace.
            self.root = Some(Node::Tile(id));
            return;
        };
        let (leaf, r) = root.at(&path, bounds);
        let Node::Tile(existing) = *leaf else { return };
        let mut children = [Node::Tile(existing), Node::Tile(id)];
        if side.is_some_and(Direction::leading) {
            children.swap(0, 1);
        }
        *leaf = Node::Branch(Box::new(Split {
            horizontal: side.map_or(r.w >= r.h, Direction::horizontal),
            fraction: 0.5,
            children,
        }));
    }

    pub fn remove(&mut self, id: Id) {
        let Some(root) = &mut self.root else { return };
        let Some(path) = root.slot_path(id) else {
            return;
        };
        let Some((&index, parent)) = path.split_first() else {
            self.root = None;
            return;
        };
        let (node, _) = root.at(parent, Rect::default());
        if let Node::Branch(s) = node {
            *node = mem::replace(&mut s.children[1 - index], Node::Tile(id));
        }
    }

    pub fn swap(&mut self, a: Id, b: Id) {
        let Some(root) = &mut self.root else { return };
        if let (Some(first), Some(second)) = (root.path(a), root.path(b)) {
            *root.at(&first, Rect::default()).0 = Node::Tile(b);
            *root.at(&second, Rect::default()).0 = Node::Tile(a);
        }
    }

    /// Choose the neighbor sharing the longest stretch of the requested edge.
    pub fn neighbor(&self, id: Id, dir: Direction, bounds: Rect) -> Option<Id> {
        let tiles = self.layout(bounds, 0.);
        let &(_, source) = tiles.iter().find(|(key, _)| *key == id)?;
        let (start, end) = if dir.horizontal() {
            (Direction::Up, Direction::Down)
        } else {
            (Direction::Left, Direction::Right)
        };
        let mut best = None;
        let mut longest = 0.;
        for (other, rect) in tiles {
            let edge = rect.edge(dir.opposite());
            let overlap =
                rect.edge(end).min(source.edge(end)) - rect.edge(start).max(source.edge(start));
            if other != id && (edge - source.edge(dir)).abs() < 0.01 && overlap > longest {
                longest = overlap;
                best = Some(other);
            }
        }
        best
    }

    /// Switch the immediate split axis without resetting either child’s share.
    /// Move an existing leaf to the outside of the complete tree.
    pub fn move_to_edge(&mut self, id: Id, side: Direction) {
        if !self.contains(id) {
            return;
        }
        self.remove(id);
        let leaf = Node::Tile(id);
        let Some(rest) = self.root.take() else {
            self.root = Some(leaf);
            return;
        };
        let children = if side.leading() {
            [leaf, rest]
        } else {
            [rest, leaf]
        };
        self.root = Some(Node::Branch(Box::new(Split {
            horizontal: side.horizontal(),
            fraction: 0.5,
            children,
        })));
    }

    pub fn toggle_split(&mut self, id: Id) {
        if let Some(s) = self.root.as_mut().and_then(|node| node.parent(id)) {
            s.horizontal = !s.horizontal;
        }
    }

    /// Exchange the entire subtrees on either side of the focused divider.
    pub fn swap_split(&mut self, id: Id) {
        if let Some(s) = self.root.as_mut().and_then(|node| node.parent(id)) {
            s.children.swap(0, 1);
        }
    }

    /// Positive deltas move the boundary right or down. The nearest ancestor
    /// bordering this edge owns the resize. Exterior edges have no split.
    pub fn resize(&mut self, id: Id, edge: Direction, delta: f32, bounds: Rect) {
        if !delta.is_finite() || delta == 0. {
            return;
        }
        let Some(root) = &mut self.root else { return };
        let Some((s, area)) = root.boundary(id, edge, bounds) else {
            return;
        };
        let size = area.extent(s.horizontal);
        if !size.is_finite() || size <= 0. {
            return;
        }
        // If a resized window is already below its minimum, allow it to
        // grow again without jumping when the pointer first moves.
        let lower = (s.children[0].minimum(s.horizontal) / size).min(s.fraction);
        let upper = (1. - s.children[1].minimum(s.horizontal) / size).max(s.fraction);
        s.fraction = (s.fraction + delta / size).clamp(lower, upper);
    }

    /// Reset divider positions while keeping the existing arrangement.
    pub fn balance(&mut self) {
        fn reset(node: &mut Node) {
            if let Node::Branch(s) = node {
                s.fraction = 0.5;
                s.children.iter_mut().for_each(reset);
            }
        }
        if let Some(root) = &mut self.root {
            reset(root)
        }
    }

    /// Rebuild the tree in display order with equal area per tile.
    pub fn reflow(&mut self, bounds: Rect) {
        let mut frames = self.layout(bounds, 0.);
        self.root = (!frames.is_empty()).then(|| balanced(&mut frames, bounds, false));
    }

    /// Solve free positions into a gapless partition. Split at the median
    /// center on each long axis, independent of the stacking order.
    pub fn from_frames(mut frames: Vec<(Id, Rect)>, bounds: Rect) -> Self {
        let mut seen = std::collections::HashSet::new();
        frames.retain(|(id, _)| seen.insert(*id));
        Self {
            root: (!frames.is_empty()).then(|| balanced(&mut frames, bounds, true)),
        }
    }
}

fn balanced(frames: &mut [(Id, Rect)], r: Rect, spatial: bool) -> Node {
    if frames.len() == 1 {
        return Node::Tile(frames[0].0);
    }
    let horizontal = r.w >= r.h;
    let n = frames.len().div_ceil(2);
    let fraction = n as f32 / frames.len() as f32;
    if spatial {
        let center = |r: Rect| {
            if horizontal {
                r.x + r.w * 0.5
            } else {
                r.y + r.h * 0.5
            }
        };
        frames.select_nth_unstable_by(n, |a, b| {
            center(a.1).total_cmp(&center(b.1)).then(a.0.cmp(&b.0))
        });
    }
    let (left, right) = frames.split_at_mut(n);
    let [a, b] = r.split(horizontal, fraction);
    Node::Branch(Box::new(Split {
        horizontal,
        fraction,
        children: [balanced(left, a, spatial), balanced(right, b, spatial)],
    }))
}
