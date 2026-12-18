//! The split tree owns divider ratios, including vacant slots left by detached tiles.
use std::mem;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RegionId(pub u64);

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
pub struct Tree {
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

impl Tree {
    pub fn split(first: RegionId, side: Direction, second: RegionId) -> Self {
        let root = if first == second {
            Node::Tile(first)
        } else {
            Node::bisect(Node::Tile(first), side, second)
        };
        Self { root: Some(root) }
    }

    /// Leaves are returned in tree order. No exterior padding is added.
    pub fn layout(&self, bounds: Rect, gap: f32) -> Vec<(RegionId, Rect)> {
        let mut tiles = Vec::new();
        if let Some(root) = &self.root {
            root.visit(bounds, &mut |id, r| tiles.push((id, r.inset(bounds, gap))));
        }
        tiles
    }

    pub fn ids(&self) -> Vec<RegionId> {
        let mut ids = Vec::new();
        if let Some(root) = &self.root {
            root.visit(Rect::default(), &mut |id, _| ids.push(id));
        }
        ids
    }

    pub fn contains(&self, id: RegionId) -> bool {
        self.root.as_ref().is_some_and(|root| root.contains(id))
    }

    /// Leave a noninteractive hole while the region is being resized freely.
    /// Reinserting the same ID without a requested side restores its split.
    pub fn reserve(&mut self, id: RegionId) {
        let Some(root) = &mut self.root else { return };
        if let Some(path) = root.path(id) {
            *root.at(&path, Rect::default()).0 = Node::Reserved(id);
        }
    }

    /// Move or add a tile beside an anchor. With no anchor, split the largest
    /// remaining tile. Automatic splits follow the longer axis at insertion.
    pub fn insert(
        &mut self,
        id: RegionId,
        anchor: Option<RegionId>,
        side: Option<Direction>,
        bounds: Rect,
    ) {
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
        let side = side.unwrap_or(if r.w >= r.h {
            Direction::Right
        } else {
            Direction::Down
        });
        *leaf = Node::bisect(Node::Tile(existing), side, id);
    }

    pub fn remove(&mut self, id: RegionId) {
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

    pub fn swap(&mut self, a: RegionId, b: RegionId) {
        let Some(root) = &mut self.root else { return };
        if let (Some(first), Some(second)) = (root.path(a), root.path(b)) {
            *root.at(&first, Rect::default()).0 = Node::Tile(b);
            *root.at(&second, Rect::default()).0 = Node::Tile(a);
        }
    }

    /// Choose the neighbor sharing the longest stretch of the requested edge.
    pub fn neighbor(&self, id: RegionId, dir: Direction, bounds: Rect) -> Option<RegionId> {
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

    /// Move an existing leaf to the outside of the complete tree.
    pub fn move_to_edge(&mut self, id: RegionId, side: Direction) {
        if !self.contains(id) {
            return;
        }
        self.remove(id);
        let Some(rest) = self.root.take() else {
            self.root = Some(Node::Tile(id));
            return;
        };
        self.root = Some(Node::bisect(rest, side, id));
    }

    pub fn toggle_split(&mut self, id: RegionId) {
        if let Some(s) = self.root.as_mut().and_then(|node| node.parent(id)) {
            s.horizontal = !s.horizontal;
        }
    }

    /// Exchange the entire subtrees on either side of the focused divider.
    pub fn swap_split(&mut self, id: RegionId) {
        if let Some(s) = self.root.as_mut().and_then(|node| node.parent(id)) {
            s.children.swap(0, 1);
        }
    }

    /// Positive deltas move the boundary right or down. The nearest ancestor
    /// bordering this edge owns the resize. Exterior edges have no split.
    pub fn resize(&mut self, id: RegionId, edge: Direction, delta: f32, bounds: Rect) {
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
    pub fn from_frames(mut frames: Vec<(RegionId, Rect)>, bounds: Rect) -> Self {
        Self {
            root: (!frames.is_empty()).then(|| balanced(&mut frames, bounds, true)),
        }
    }
}

fn balanced(frames: &mut [(RegionId, Rect)], r: Rect, spatial: bool) -> Node {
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

#[derive(Clone, Debug, PartialEq)]
enum Node {
    Tile(RegionId),
    // Retain the split proportions while its region floats above the canvas.
    Reserved(RegionId),
    Branch(Box<Split>),
}

#[derive(Clone, Debug, PartialEq)]
struct Split {
    horizontal: bool,
    fraction: f32,
    children: [Node; 2],
}

impl Node {
    fn bisect(existing: Node, side: Direction, id: RegionId) -> Self {
        let mut children = [existing, Self::Tile(id)];
        if side.leading() {
            children.swap(0, 1);
        }
        Self::Branch(Box::new(Split {
            horizontal: side.horizontal(),
            fraction: 0.5,
            children,
        }))
    }

    fn visit(&self, bounds: Rect, emit: &mut impl FnMut(RegionId, Rect)) {
        match self {
            Self::Tile(id) => emit(*id, bounds),
            Self::Reserved(_) => {}
            Self::Branch(s) => {
                let [a, b] = bounds.split(s.horizontal, s.fraction);
                s.children[0].visit(a, emit);
                s.children[1].visit(b, emit);
            }
        }
    }

    fn path(&self, id: RegionId) -> Option<Vec<usize>> {
        self.find(|node| matches!(node, Self::Tile(key) if *key == id))
    }

    fn slot_path(&self, id: RegionId) -> Option<Vec<usize>> {
        self.find(|node| matches!(node, Self::Tile(key) | Self::Reserved(key) if *key == id))
    }

    fn find(&self, matches: impl Fn(&Self) -> bool + Copy) -> Option<Vec<usize>> {
        match self {
            Self::Tile(_) | Self::Reserved(_) => matches(self).then(Vec::new),
            Self::Branch(s) => s.children.iter().enumerate().find_map(|(index, child)| {
                let mut path = child.find(matches)?;
                path.push(index);
                Some(path)
            }),
        }
    }

    // Path indices are ordered from the leaf toward the root.
    fn at(&mut self, path: &[usize], mut bounds: Rect) -> (&mut Self, Rect) {
        let mut node = self;
        for &i in path.iter().rev() {
            let Self::Branch(s) = node else { break };
            bounds = bounds.split(s.horizontal, s.fraction)[i];
            node = &mut s.children[i];
        }
        (node, bounds)
    }

    fn minimum(&self, horizontal: bool) -> f32 {
        match self {
            Self::Reserved(_) => 1.,
            Self::Tile(_) => {
                if horizontal {
                    120.
                } else {
                    80.
                }
            }
            Self::Branch(s) => {
                let a = s.children[0].minimum(horizontal);
                let b = s.children[1].minimum(horizontal);
                if s.horizontal == horizontal {
                    // Preserve the relative sizes of the children within this split.
                    (a / s.fraction).max(b / (1. - s.fraction))
                } else {
                    a.max(b)
                }
            }
        }
    }

    fn parent(&mut self, id: RegionId) -> Option<&mut Split> {
        let path = self.path(id)?;
        let (node, _) = self.at(path.get(1..)?, Rect::default());
        match node {
            Node::Branch(s) => Some(s),
            Node::Tile(_) | Node::Reserved(_) => None,
        }
    }

    fn boundary(
        &mut self,
        id: RegionId,
        edge: Direction,
        bounds: Rect,
    ) -> Option<(&mut Split, Rect)> {
        let path = self.path(id)?;
        let mut current = &*self;
        let mut boundary = None;
        for (depth, &slot) in path.iter().enumerate().rev() {
            let Node::Branch(s) = current else {
                return None;
            };
            if s.horizontal == edge.horizontal() && slot == usize::from(edge.leading()) {
                boundary = Some(depth + 1);
            }
            current = &s.children[slot];
        }
        let depth = boundary?;
        let (Node::Branch(s), area) = self.at(&path[depth..], bounds) else {
            return None;
        };
        Some((s, area))
    }

    fn contains(&self, id: RegionId) -> bool {
        match self {
            Self::Tile(key) => *key == id,
            Self::Reserved(_) => false,
            Self::Branch(s) => s.children.iter().any(|child| child.contains(id)),
        }
    }
}
