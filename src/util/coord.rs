use std::{
    fmt::{Debug, Display, Formatter},
    ops::ControlFlow,
};

use internal_iterator::InternalIterator;

use super::{
    iter::{Tagged, TaggedCtrl},
    movement::IsOrthogonal,
};

/// A valid coordinate in a X by Y rectangular grid.
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct Coord<const X: usize, const Y: usize> {
    pub(super) index: usize,
}

// Type aliases
pub type Coord2 = Coord<2, 2>;
pub type Coord3 = Coord<3, 3>;
pub type Coord4 = Coord<4, 4>;
pub type Coord5 = Coord<5, 5>;
pub type Coord6 = Coord<6, 6>;
pub type Coord7 = Coord<7, 7>;
pub type Coord8 = Coord<8, 8>;
pub type Coord9 = Coord<9, 9>;
pub type Coord10 = Coord<10, 10>;
pub type Coord11 = Coord<11, 11>;
pub type Coord12 = Coord<12, 12>;
pub type Coord13 = Coord<13, 13>;
pub type Coord14 = Coord<14, 14>;
pub type Coord15 = Coord<15, 15>;
pub type Coord16 = Coord<16, 16>;
pub type Coord17 = Coord<17, 17>;
pub type Coord18 = Coord<18, 18>;
pub type Coord19 = Coord<19, 19>;
pub type Coord20 = Coord<20, 20>;

pub type CoordAllIter<C> = std::iter::Map<std::ops::Range<usize>, fn(usize) -> C>;

impl<const X: usize, const Y: usize> Coord<X, Y> {
    pub const CORNERS: [Self; 4] = [
        Coord { index: 0 },
        Coord { index: X - 1 },
        Coord { index: X * (Y - 1) },
        Coord { index: X * Y - 1 },
    ];

    pub const unsafe fn from_index(index: usize) -> Self {
        assert!(index < X * Y);
        Coord { index }
    }

    pub const fn from_xy(x: usize, y: usize) -> Self {
        assert!(x < X);
        assert!(y < Y);
        Coord { index: x + X * y }
    }

    pub fn all() -> CoordAllIter<Self> {
        (0..X * Y).map(|index| unsafe { Self::from_index(index) })
    }

    pub const fn index(self) -> usize {
        self.index
    }

    pub const fn dense_index(self, size: usize) -> usize {
        size as usize * self.y() as usize + self.x() as usize
    }

    pub const fn x(self) -> usize {
        self.index % X
    }

    pub const fn y(self) -> usize {
        self.index / X
    }

    pub const fn manhattan_distance(self, other: Coord<X, Y>) -> usize {
        let dx = self.x().abs_diff(other.x());
        let dy = self.y().abs_diff(other.y());
        dx + dy
    }

    pub const fn diagonal_distance(self, other: Coord<X, Y>) -> usize {
        let dx = self.x().abs_diff(other.x());
        let dy = self.y().abs_diff(other.y());

        // max is not const yet
        if dx >= dy {
            dx
        } else {
            dy
        }
    }

    pub const fn cast<const X2: usize, const Y2: usize>(self) -> Coord<X2, Y2> {
        Coord::<X2, Y2>::from_xy(self.x(), self.y())
    }

    pub const fn valid_for_size(self, size: usize) -> bool {
        self.x() < size && self.y() < size
    }

    /// Iterate over all valid orthogonal positions, excluding self.
    pub fn orthogonal(self) -> impl InternalIterator<Item = Self> {
        Tagged::new(self)
    }

    /// Iterate over all valid orthogonal positions, excluding self.
    ///
    /// For each direction, it iterates until pred(coord) -> false.
    pub fn orthogonal_while(self, pred: impl Fn(Self) -> bool) -> impl InternalIterator<Item = Self> {
        TaggedCtrl::new(self, pred)
    }

    /// Translate coordinate and check if it is within bounds
    pub fn translate_xy(&self, x: isize, y: isize) -> Option<Self> {
        let x = x + self.x() as isize;
        let y = y + self.y() as isize;
        if x >= 0 && (x as usize) < X && y >= 0 && (y as usize) < Y {
            Some(Self::from_xy(x as usize, y as usize))
        } else {
            None
        }
    }
}

impl<const X: usize, const Y: usize> InternalIterator for Tagged<IsOrthogonal, Coord<X, Y>> {
    type Item = Coord<X, Y>;

    fn try_for_each<R, F>(self, mut f: F) -> std::ops::ControlFlow<R>
    where
        F: FnMut(Self::Item) -> std::ops::ControlFlow<R>,
    {
        let new = |i| Coord { index: i };
        let coord = self.inner;

        // Vertical items
        let mut index = coord.index;
        for _ in 0..(Y - 1) {
            index = (index + X) % (X * Y);
            f(new(index))?;
        }

        // Horizontal items
        let mut x = coord.x();
        let offset = coord.index - x;
        for _ in (Y - 1)..(X + Y - 2) {
            x = (x + 1) % X;
            f(new(x + offset))?;
        }

        ControlFlow::Continue(())
    }
}

impl<const X: usize, const Y: usize, P: Fn(Coord<X, Y>) -> bool> InternalIterator
    for TaggedCtrl<IsOrthogonal, Coord<X, Y>, P>
{
    type Item = Coord<X, Y>;

    fn try_for_each<R, F>(self, mut f: F) -> std::ops::ControlFlow<R>
    where
        F: FnMut(Self::Item) -> std::ops::ControlFlow<R>,
    {
        let new = |i| Coord { index: i };
        let (x, y): (usize, usize) = self.inner.into();
        let index = self.inner.index;
        let pred = &self.func;

        // Fill vertical items
        for idx in 1..(Y - y).max(1) {
            let coord = new(index + idx * X);
            if !pred(coord) {
                break;
            }
            f(coord)?;
        }
        for idx in 0..y {
            let coord = new(index - X - idx * X);
            if !pred(coord) {
                break;
            }
            f(coord)?;
        }

        // Fill horizontal items
        for idx in 1..(X - x).max(1) {
            let coord = new(index + idx);
            if !pred(coord) {
                break;
            }
            f(coord)?;
        }
        for idx in 0..x {
            let coord = new(index - idx - 1);
            if !pred(coord) {
                break;
            }
            f(coord)?;
        }
        ControlFlow::Continue(())
    }
}

impl<const X: usize, const Y: usize> Debug for Coord<X, Y> {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "Coord::from_xy({}, {})", self.x(), self.y())
    }
}

impl<const X: usize, const Y: usize> Display for Coord<X, Y> {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "({}, {})", self.x(), self.y())
    }
}

impl<const X: usize, const Y: usize> From<Coord<X, Y>> for (usize, usize) {
    fn from(value: Coord<X, Y>) -> Self {
        (value.x(), value.y())
    }
}

impl<const X: usize, const Y: usize> From<Coord<X, Y>> for (i32, i32) {
    fn from(value: Coord<X, Y>) -> Self {
        (value.x() as i32, value.y() as i32)
    }
}

impl<const X: usize, const Y: usize> From<(usize, usize)> for Coord<X, Y> {
    fn from(value: (usize, usize)) -> Self {
        Coord::from_xy(value.0 as usize, value.1 as usize)
    }
}

impl<const X: usize, const Y: usize> From<(i32, i32)> for Coord<X, Y> {
    fn from(value: (i32, i32)) -> Self {
        Coord::from_xy(value.0 as usize, value.1 as usize)
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn orthogonal_iterator() {
        let xy = Coord4::from_xy;
        let center = Coord4::from_xy(1, 1);
        let result: HashSet<Coord4> = center.orthogonal().collect();
        let expect: HashSet<Coord4> = vec![xy(1, 0), xy(1, 2), xy(1, 3), xy(0, 1), xy(2, 1), xy(3, 1)]
            .into_iter()
            .collect();
        assert_eq!(result, expect);
    }

    #[test]
    fn orthogonal_while_iterator() {
        let xy = Coord4::from_xy;
        let center = Coord4::from_xy(1, 1);
        let result: HashSet<Coord4> = center.orthogonal_while(|_| true).collect();
        let expect: HashSet<Coord4> = vec![xy(1, 0), xy(1, 2), xy(1, 3), xy(0, 1), xy(2, 1), xy(3, 1)]
            .into_iter()
            .collect();
        assert_eq!(result, expect);

        let result: HashSet<Coord4> = center.orthogonal_while(|coord| coord != xy(1, 2)).collect();
        let expect: HashSet<Coord4> = vec![xy(1, 0), xy(0, 1), xy(2, 1), xy(3, 1)].into_iter().collect();
        assert_eq!(result, expect);
    }

    #[test]
    fn translate() {
        let xy = Coord3::from_xy;
        let pt = xy(1, 1);
        assert_eq!(pt.translate_xy(1, 1), Some(xy(2, 2)));
        assert_eq!(pt.translate_xy(-1, 1), Some(xy(0, 2)));
        assert_eq!(pt.translate_xy(2, 1), None);
        assert_eq!(pt.translate_xy(0, -2), None);
    }
}
