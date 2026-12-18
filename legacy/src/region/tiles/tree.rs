use super::{Direction, Id, Rect};

#[derive(Clone, Debug, PartialEq)]
pub enum Node {
    Tile(Id),
    // Retain the split proportions while its region floats above the canvas.
    Reserved(Id),
    Branch(Box<Split>),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Split {
    pub horizontal: bool,
    pub fraction: f32,
    pub children: [Node; 2],
}

impl Node {
    pub fn visit(&self, bounds: Rect, emit: &mut impl FnMut(Id, Rect)) {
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

    pub fn path(&self, id: Id) -> Option<Vec<usize>> {
        self.find(|node| matches!(node, Self::Tile(key) if *key == id))
    }

    pub fn slot_path(&self, id: Id) -> Option<Vec<usize>> {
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
    pub fn at(&mut self, path: &[usize], mut bounds: Rect) -> (&mut Self, Rect) {
        let mut node = self;
        for &i in path.iter().rev() {
            let Self::Branch(s) = node else { break };
            bounds = bounds.split(s.horizontal, s.fraction)[i];
            node = &mut s.children[i];
        }
        (node, bounds)
    }

    pub fn minimum(&self, horizontal: bool) -> f32 {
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

    pub fn parent(&mut self, id: Id) -> Option<&mut Split> {
        let path = self.path(id)?;
        let (node, _) = self.at(path.get(1..)?, Rect::default());
        match node {
            Node::Branch(s) => Some(s),
            Node::Tile(_) | Node::Reserved(_) => None,
        }
    }

    pub fn boundary(
        &mut self,
        id: Id,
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

    pub fn is_empty(&self) -> bool {
        match self {
            Self::Tile(_) => false,
            Self::Reserved(_) => true,
            Self::Branch(s) => s.children.iter().all(Self::is_empty),
        }
    }

    pub fn contains(&self, id: Id) -> bool {
        match self {
            Self::Tile(key) => *key == id,
            Self::Reserved(_) => false,
            Self::Branch(s) => s.children.iter().any(|child| child.contains(id)),
        }
    }
}
