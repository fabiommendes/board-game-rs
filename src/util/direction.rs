use std::ops::Neg;

use super::coord::Coord;
use num_traits::Zero;

/// One of the 4 cardinal directions.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Orthogonal {
    Top = 0,
    Right = 2,
    Bottom = 4,
    Left = 6,
}

/// One of the 4 diagonal.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Diagonal {
    RT = 1,
    RB = 3,
    LB = 5,
    LT = 7,
}

/// One of the 8 orthogonal or diagonal directions.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Direction {
    N = 0,
    NE = 1,
    E = 2,
    SE = 3,
    S = 4,
    SW = 5,
    W = 6,
    NW = 7,
}

const REVERSE_DIRECTIONS: [u8; 8] = [4, 5, 6, 7, 0, 1, 2, 3];
const ORTHOGONAL_CLOCKWISE: [u8; 4] = [0, 2, 4, 6];
const DIAGONAL_CLOCKWISE: [u8; 4] = [1, 3, 5, 7];
const DIRECTION_CLOCKWISE: [u8; 8] = [0, 1, 2, 3, 4, 5, 6, 7];

pub trait Directional: Clone + Sync + Sized + Copy {
    const NUM_DIRECTIONS: u8;

    /// Clockwise iterator over all directions in the set
    fn clockwise() -> impl Iterator<Item = Self>;

    /// Return the reverse direction
    fn reverse(&self) -> Self {
        let discriminant = REVERSE_DIRECTIONS[unsafe { *(self as *const Self as *const u8) } as usize];
        unsafe { *(&discriminant as *const u8 as *const Self) }
    }

    /// Convert to generic direction
    fn as_direction(&self) -> Direction {
        unsafe { *(self as *const Self as *const Direction) }
    }

    /// Walk N steps in the current direction and return the new coordinates.
    fn advance_by<N: Zero + Neg<Output = N> + Copy>(&self, steps: N) -> (N, N) {
        match self.as_direction() {
            Direction::N => (N::zero(), steps),
            Direction::NE => (steps, steps),
            Direction::E => (steps, N::zero()),
            Direction::SE => (steps, -steps),
            Direction::S => (N::zero(), -steps),
            Direction::SW => (-steps, -steps),
            Direction::W => (-steps, N::zero()),
            Direction::NW => (-steps, steps),
        }
    }

    /// Move a coordinate by the given number of steps in the current direction
    /// Return None if the result is outside bounds.
    #[inline]
    fn translate<const X: usize, const Y: usize>(&self, coord: Coord<X, Y>, by: usize) -> Option<Coord<X, Y>> {
        let (x, y) = self.advance_by(by as isize);
        coord.translate_xy(x, y)
    }
}

impl Directional for Orthogonal {
    const NUM_DIRECTIONS: u8 = 4;

    fn clockwise() -> impl Iterator<Item = Self> {
        ORTHOGONAL_CLOCKWISE
            .iter()
            .map(|n| unsafe { *(n as *const u8 as *const Self) })
    }

    #[inline]
    fn translate<const X: usize, const Y: usize>(&self, coord: Coord<X, Y>, by: usize) -> Option<Coord<X, Y>> {
        let from_index = |index| unsafe { Coord::<X, Y>::from_index(index) };
        match self {
            Orthogonal::Top => match coord.index() + X * by {
                n if n < X * Y => Some(from_index(n)),
                _ => None,
            },
            Orthogonal::Right => match coord.x() + by {
                n if n < X => Some(from_index(coord.index() + by)),
                _ => None,
            },
            Orthogonal::Bottom => match (coord.index(), X * by) {
                (n, delta) if n >= delta => Some(from_index(n - delta)),
                _ => None,
            },
            Orthogonal::Left => match coord.x() {
                n if n >= by => Some(from_index(coord.index() - by)),
                _ => None,
            },
        }
    }
}

impl Directional for Diagonal {
    const NUM_DIRECTIONS: u8 = 4;

    fn clockwise() -> impl Iterator<Item = Self> {
        DIAGONAL_CLOCKWISE
            .iter()
            .map(|i| unsafe { *(i as *const u8 as *const Self) })
    }
}

impl Directional for Direction {
    const NUM_DIRECTIONS: u8 = 4;

    fn clockwise() -> impl Iterator<Item = Self> {
        DIRECTION_CLOCKWISE
            .iter()
            .map(|i| unsafe { *(i as *const u8 as *const Self) })
    }
}

impl From<Orthogonal> for Direction {
    fn from(value: Orthogonal) -> Self {
        value.as_direction()
    }
}
impl From<Diagonal> for Direction {
    fn from(value: Diagonal) -> Self {
        value.as_direction()
    }
}

#[cfg(test)]
mod test {
    use crate::util::coord::{Coord3, Coord5};

    use super::*;

    #[test]
    fn translate() {
        let pt = Coord3::from_xy(1, 1);
        assert_eq!(Orthogonal::Top.translate(pt, 1), pt.translate_xy(0, 1));
        assert_eq!(Orthogonal::Right.translate(pt, 1), pt.translate_xy(1, 0));
        assert_eq!(Orthogonal::Top.translate(pt, 2), pt.translate_xy(0, 2));
        assert_eq!(Orthogonal::Right.translate(pt, 2), pt.translate_xy(2, 0));

        let pt = Coord5::from_xy(2, 0);
        let xy = |x, y| Coord5::from_xy(x, y);
        assert_eq!(Orthogonal::Left.translate(pt, 2), Some(xy(0, 0)));
        assert_eq!(Orthogonal::Left.translate(pt, 3), None);
        assert_eq!(Orthogonal::Right.translate(pt, 2), Some(xy(4, 0)));
        assert_eq!(Orthogonal::Right.translate(pt, 3), None);
        assert_eq!(Orthogonal::Top.translate(pt, 4), Some(xy(2, 4)));
        assert_eq!(Orthogonal::Top.translate(pt, 5), None);
        assert_eq!(Orthogonal::Bottom.translate(pt, 0), Some(xy(2, 0)));
        assert_eq!(Orthogonal::Bottom.translate(pt, 1), None);
        assert_eq!(Orthogonal::Bottom.translate(xy(0, 2), 2), Some(xy(0, 0)));
        assert_eq!(Orthogonal::Bottom.translate(xy(0, 2), 3), None);

        assert_eq!(Direction::N.translate(pt, 1), pt.translate_xy(0, 1));
        assert_eq!(Direction::E.translate(pt, 1), pt.translate_xy(1, 0));
        assert_eq!(Direction::N.translate(pt, 2), pt.translate_xy(0, 2));
        assert_eq!(Direction::E.translate(pt, 2), pt.translate_xy(2, 0));
    }
}
