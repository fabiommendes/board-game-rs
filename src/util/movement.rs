use std::{
    convert::{TryFrom, TryInto},
    fmt::{Debug, Display, Error},
    marker::PhantomData,
    str::FromStr,
};

use super::direction::{Diagonal, Directional, Orthogonal};

#[derive(Copy, Clone, Eq, PartialEq)]
pub struct GenericMove<T, Coord> {
    start: Coord,
    end: Coord,
    tag: PhantomData<T>,
}

/// Generic signed integral type used in conversions and the API
pub type Int = i32;
pub type Pair = (Int, Int);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct IsOrthogonal {}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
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
        let (x0, y0) = self.start.into();
        let (x1, y1) = self.end.into();

        if x0 >= 0 && x0 < 26 && y0 >= 0 && y0 <= 255 {
            let x0 = ('A' as u8 + x0 as u8) as char;
            let y0 = y0 + 1;
            let xf = ('A' as u8 + x1 as u8) as char;
            let yf = y1 + 1;
            write!(f, "{}{}-{}{}", x0, y0, xf, yf)
        } else {
            Err(Error)
        }
    }
}

impl<Coord: From<Pair>> FromStr for Move<Coord> {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut chars = s.chars();
        let mv: Option<_> = try {
            // First coordinate and the '-'
            let x0 = parse_letter_coord(chars.next()?)?;
            let mut y0 = parse_int_coord(chars.next()?)?;

            let dash = s.chars().next()?;
            if dash.is_digit(10) {
                y0 = 10 * y0 + parse_int_coord(dash)?;
                chars.next().filter(|&c| c != '-')?;
            }

            // Second coordinate
            let x1 = parse_letter_coord(chars.next()?)?;
            let mut y1 = parse_int_coord(chars.next()?)?;
            match chars.next() {
                Some(c) => {
                    if chars.next().is_some() {
                        return Err(());
                    }
                    y1 = 10 * y1 + parse_int_coord(c)?
                }
                None => (),
            };

            Move::new((x0, y0).into(), (x1, y1).into())
        };
        return mv.ok_or(());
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

fn parse_int_coord(chr: char) -> Option<i32> {
    match chr as i32 - '0' as i32 {
        n if n >= 0 && n <= 9 => Some(n),
        _ => None,
    }
}

fn parse_letter_coord(chr: char) -> Option<i32> {
    match chr.to_ascii_lowercase() as i32 - 'a' as i32 as i32 {
        n if n >= 0 && n <= 23 => Some(n),
        _ => None,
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
