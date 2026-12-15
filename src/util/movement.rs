use std::{
    convert::{TryFrom, TryInto},
    fmt::{Debug, Display},
    marker::PhantomData,
    str::FromStr,
};

use super::direction::{Diagonal, Directional, Orthogonal};

#[derive(Copy, Clone, Eq, PartialEq, Hash)]
pub struct GenericMove<T, Coord> {
    start: Coord,
    end: Coord,
    tag: PhantomData<T>,
}

/// Generic signed integral type used in conversions and the API
pub type Int = i32;
pub type Pair = (Int, Int);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct IsOrthogonal {}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct IsDiagonal {}

/// Represents an arbitrary move from start() to end().
pub type Move<Coord> = GenericMove<(), Coord>;

/// Represents a move from start() to end() restricted to orthogonal directions.
pub type OrthogonalMove<Coord> = GenericMove<IsOrthogonal, Coord>;

/// Represents a move from start() to end() restricted to diagonal directions.
pub type DiagonalMove<Coord> = GenericMove<IsDiagonal, Coord>;

impl<Coord: From<Pair> + Into<Pair> + Copy> OrthogonalMove<Coord> {
    /// New movement starting at pos and going a number of steps in the given direction.
    pub fn new(pos: Coord, steps: Int, direction: Orthogonal) -> Self {
        GenericMove {
            start: pos,
            end: add(direction.advance_by(steps), pos.into()).into(),
            tag: Default::default(),
        }
    }

    /// Try to create a new OrthogonalMove from start and end coordinates
    pub fn try_new(start: Coord, end: Coord) -> Option<Self> {
        Move::<Coord>::new(start, end).try_into().ok()
    }
}

impl<Coord: From<Pair> + Into<Pair> + Copy> DiagonalMove<Coord> {
    /// New movement starting at pos and going a number of steps in the given direction.
    pub fn new(pos: Coord, steps: Int, direction: Diagonal) -> Self {
        GenericMove {
            start: pos,
            end: add(direction.advance_by(steps), pos.into()).into(),
            tag: Default::default(),
        }
    }

    /// Try to create a new DiagonalMove from start and end coordinates
    pub fn try_new(start: Coord, end: Coord) -> Option<Self> {
        Move::<Coord>::new(start, end).try_into().ok()
    }
}

impl<Coord> Move<Coord> {
    /// Arbitrary move between two positions.
    pub fn new(start: Coord, end: Coord) -> Self {
        GenericMove {
            start,
            end,
            tag: Default::default(),
        }
    }
}

impl<T, Coord: Copy> GenericMove<T, Coord> {
    pub fn start(&self) -> Coord {
        self.start
    }

    pub fn end(&self) -> Coord {
        self.end
    }

    /// Move from start() to end()
    pub fn reverse(&self) -> Self {
        GenericMove {
            start: self.end,
            end: self.start,
            tag: Default::default(),
        }
    }
}

impl<T, Coord: Into<Pair> + From<Pair> + Clone> GenericMove<T, Coord> {
    /// Iterate over each position when moving from start() to end() in a straight line.
    pub fn intermediate_positions<'a>(&'a self) -> impl Iterator<Item = Coord> + 'a {
        let (steps, u) = match sub(self.end.clone(), self.start.clone()).into() {
            (0, n) => (i32::abs(n), (0, n.signum())),
            (n, 0) => (i32::abs(n), (n.signum(), 0)),
            (n, m) if n == m => (i32::abs(n), (n.signum(), n.signum())),
            (n, m) if n == -m => (i32::abs(n), (n.signum(), -n.signum())),
            _ => panic!("invalid direction"),
        };
        let (x, y) = self.start.clone().into();

        (0..=steps).map(move |n| (x + u.0 * n, y + u.1 * n).into())
    }

    /// Return true if movement is in an orthogonal direction (or empty).
    pub fn is_orthogonal(&self) -> bool {
        match sub(self.end.clone(), self.start.clone()).into() {
            (0, _) | (_, 0) => true,
            _ => false,
        }
    }

    /// Return true if movement is in a diagonal direction (or empty).
    pub fn is_diagonal(&self) -> bool {
        match sub(self.end.clone(), self.start.clone()).into() {
            (n, m) if n == m || n == -m => true,
            _ => false,
        }
    }
}

impl<Coord: Into<Pair> + Copy> OrthogonalMove<Coord> {
    pub fn orientation(&self) -> Orthogonal {
        match sub(self.end, self.start).into() {
            (0, y) if y > 0 => Orthogonal::Top,
            (0, y) if y < 0 => Orthogonal::Bottom,
            (x, 0) if x > 0 => Orthogonal::Right,
            (x, 0) if x < 0 => Orthogonal::Left,
            _ => panic!("invalid direction"),
        }
    }
}

impl<Coord: Copy> From<OrthogonalMove<Coord>> for Move<Coord> {
    fn from(value: OrthogonalMove<Coord>) -> Self {
        Self::new(value.start(), value.end())
    }
}

impl<Coord: Copy> From<DiagonalMove<Coord>> for Move<Coord> {
    fn from(value: DiagonalMove<Coord>) -> Self {
        Self::new(value.start(), value.end())
    }
}

impl<Coord: Into<Pair> + Copy> TryFrom<Move<Coord>> for OrthogonalMove<Coord> {
    type Error = ();

    fn try_from(value: Move<Coord>) -> Result<Self, Self::Error> {
        match sub(value.end(), value.start()) {
            (0, _) | (_, 0) => Ok(GenericMove {
                start: value.start(),
                end: value.end(),
                tag: Default::default(),
            }),
            _ => Err(()),
        }
    }
}

impl<Coord: Into<Pair> + Copy> TryFrom<Move<Coord>> for DiagonalMove<Coord> {
    type Error = ();

    fn try_from(value: Move<Coord>) -> Result<Self, Self::Error> {
        match sub(value.end(), value.start()) {
            (n, m) if n == m || n == -m => Ok(GenericMove {
                start: value.start(),
                end: value.end(),
                tag: Default::default(),
            }),
            _ => Err(()),
        }
    }
}

impl<T, Coord: Into<Pair> + Copy> Display for GenericMove<T, Coord> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for (separator, coord) in [("", self.start), ("-", self.end)] {
            match coord.into() {
                (x @ 0..=25, y) if y >= 0 => write!(f, "{}{}{}", separator, (b'A' + x as u8) as char, y + 1)?,
                _ => return write!(f, "{}<invalid>", separator),
            }
        }
        Ok(())
    }
}

/// Parse the same notation produced by [Display], e.g. `D1-D4`.
///
/// This only checks the syntax: `Coord::from` may panic if the coordinates do not fit in the board.
impl<Coord: From<Pair>> FromStr for Move<Coord> {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (start, end) = s.trim().split_once('-').ok_or(())?;
        Ok(Move::new(parse_coord(start)?.into(), parse_coord(end)?.into()))
    }
}

fn parse_coord(s: &str) -> Result<Pair, ()> {
    let mut chars = s.chars();
    let column = chars.next().ok_or(())?.to_ascii_uppercase();
    let row = chars.as_str();
    if !column.is_ascii_uppercase() || !row.bytes().all(|b| b.is_ascii_digit()) {
        return Err(());
    }
    match row.parse::<Int>() {
        Ok(row) if (1..=256).contains(&row) => Ok((column as Int - 'A' as Int, row - 1)),
        _ => Err(()),
    }
}

impl<T, Coord: From<Pair> + Into<Pair> + Copy> Debug for GenericMove<T, Coord> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Move::from_str(\"{}\")", self)
        // f.debug_struct("Move")
        //     .field("start", &self.start)
        //     .field("end", &self.end)
        //     .finish()
    }
}

fn sub(coord1: impl Into<Pair>, coord2: impl Into<Pair>) -> (Int, Int) {
    let (x1, y1) = coord1.into();
    let (x2, y2) = coord2.into();
    (x1 - x2, y1 - y2)
}

fn add(coord1: impl Into<Pair>, coord2: impl Into<Pair>) -> (Int, Int) {
    let (x1, y1) = coord1.into();
    let (x2, y2) = coord2.into();
    (x1 + x2, y1 + y2)
}
