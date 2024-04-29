use std::{
    fmt::Display,
    ops::{Index, IndexMut},
};

use crate::board::Player;

use super::coord;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SquareGrid<T, const N: usize> {
    inner: [[T; N]; N],
}

pub type Coord<const N: usize> = coord::Coord<N, N>;
pub type SquareGrid2<T> = SquareGrid<T, 2>;
pub type SquareGrid3<T> = SquareGrid<T, 3>;
pub type SquareGrid4<T> = SquareGrid<T, 4>;
pub type SquareGrid5<T> = SquareGrid<T, 5>;
pub type SquareGrid6<T> = SquareGrid<T, 6>;
pub type SquareGrid7<T> = SquareGrid<T, 7>;
pub type SquareGrid8<T> = SquareGrid<T, 8>;
pub type SquareGrid9<T> = SquareGrid<T, 9>;
pub type SquareGrid10<T> = SquareGrid<T, 10>;
pub type SquareGrid11<T> = SquareGrid<T, 11>;
pub type SquareGrid12<T> = SquareGrid<T, 12>;
pub type SquareGrid13<T> = SquareGrid<T, 13>;
pub type SquareGrid14<T> = SquareGrid<T, 14>;
pub type SquareGrid15<T> = SquareGrid<T, 15>;
pub type SquareGrid16<T> = SquareGrid<T, 16>;
pub type SquareGrid17<T> = SquareGrid<T, 17>;
pub type SquareGrid18<T> = SquareGrid<T, 18>;
pub type SquareGrid19<T> = SquareGrid<T, 19>;
pub type SquareGrid20<T> = SquareGrid<T, 20>;

/// A Board with Pieces indexed by an Coord.
impl<T: Copy, const N: usize> SquareGrid<T, N> {
    pub fn new(value: T) -> Self {
        Self { inner: [[value; N]; N] }
    }

    fn inner_linear<'a>(&'a self, offset: isize) -> &'a T {
        unsafe {
            let ptr = (self.inner.as_ptr() as *const T).offset(offset);
            &*ptr
        }
    }
    fn inner_linear_mut<'a>(&'a mut self, offset: isize) -> &'a mut T {
        unsafe {
            let ptr = (self.inner.as_ptr() as *mut T).offset(offset);
            &mut *ptr
        }
    }

    /// Iterate over all pairs of (Coord, Value)
    pub fn items(&self) -> impl Iterator<Item = (Coord<N>, T)> + '_ {
        (0..(N * N)).into_iter().map(move |index| {
            let coord = unsafe { Coord::<N>::from_index(index) };
            (coord, self[coord])
        })
    }

    // /// Iterator from the given position (excluding it) to the end of the board.
    // fn iter_positions_from<'a>(
    //     &'a self,
    //     coords: Coord<N>,
    //     direction: impl Into<Direction>,
    // ) -> impl Iterator<Item = Coord<N>> + 'a;

    // /// Move up from given position
    // fn iter_up_from<'a>(&'a self, pos: Coord<N>) -> impl Iterator<Item = Coord<N>> + 'a {
    //     let size = self.size() as Coord;
    //     (pos.y + 1..(size.max(pos.y + 1)))
    //         .into_iter()
    //         .map(move |y| xy(pos.x, y))
    // }

    // /// Move down from given position
    // fn iter_down_from<'a>(&'a self, pos: Coord<N>) -> impl Iterator<Item = Coord<N>> + 'a {
    //     ((0.min(pos.y - 1))..pos.y).rev().map(move |y| xy(pos.x, y))
    // }

    // /// Move left from given position
    // fn iter_left_from<'a>(&'a self, pos: Self::Index) -> impl Iterator<Item = Self::Index> + 'a {
    //     ((0.min(pos.x - 1))..pos.x).rev().map(move |x| xy(x, pos.y))
    // }

    // /// Move right from given position
    // fn iter_right_from<'a>(&'a self, pos: Self::Index) -> impl Iterator<Item = Self::Index> + 'a {
    //     let size = self.size() as Coord;
    //     (pos.x + 1..(size.max(pos.x + 1)))
    //         .into_iter()
    //         .map(move |x| xy(x, pos.y))
    // }

    // /// Visit all cells starting from given pos and call predicate.
    // ///
    // /// If predicate returns Ok(true), visits all adjacent cells.
    // /// Continue until there is no other cell to visit.
    // ///
    // /// If the predicate function returns Ok(false), the iteration do not propagate.
    // /// If it returns Err(()), it stops iteration immediately.
    // fn visit_connected_region_by_adjacency(
    //     &self,
    //     pos: Coord<N>,
    //     diagonals: bool,
    //     pred: &impl FnMut((Coord<N>, Option<T>), (Coord<N>, T)) -> Result<bool, ()>,
    // ) {
    //     let mut visited = HashSet::new();
    //     let mut queue = vec![pos];

    //     while queue.len() > 0 {
    //         let _: Option<()> = try {
    //             let current = *queue.last()?;
    //             visited.insert(&current);

    //             match pred((current, self[current])) {
    //                 Ok(true) => {
    //                     if diagonals {
    //                         for pos in current.iter_nearby() {
    //                             if !visited.contains(&pos) {
    //                                 queue.push(pos);
    //                             }
    //                         }
    //                     } else {
    //                         for pos in current.iter_adjacent() {
    //                             if !visited.contains(&pos) {
    //                                 queue.push(pos);
    //                             }
    //                         }
    //                     }
    //                 }
    //                 Ok(false) => continue,
    //                 Err(_) => return,
    //             }
    //         };
    //     }
    // }

    fn fmt_with_conf(&self, f: &mut std::fmt::Formatter<'_>, top: bool, right: bool) -> std::fmt::Result
    where
        T: DisplayChar + Copy,
    {
        if top {
            space(N, f)?;
            horizontal_axis(N, f)?;
        }
        space(N, f)?;
        line("┌", "─", "┐", N, f)?;

        // Board pieces
        for k in 0..N {
            let j = N - k - 1;
            if N < 10 {
                write!(f, "{:1}┆", j + 1)?;
            } else if N < 100 {
                write!(f, "{:2}┆", j + 1)?;
            } else {
                write!(f, "{:3}┆", j + 1)?;
            }
            for i in 0..N {
                let coord = Coord::<N>::from_xy(i, j);
                let char = self[coord].display_char();
                write!(f, "{}", char)?;
            }
            if right {
                write!(f, "┆{}\n", j + 1)?;
            } else {
                write!(f, "┆\n")?;
            }
        }

        space(N, f)?;
        line("└", "─", "┘", N, f)?;
        space(N, f)?;
        horizontal_axis(N, f)?;
        Ok(())
    }
}

impl<T: Copy, const N: usize> Index<Coord<N>> for SquareGrid<T, N> {
    type Output = T;

    fn index(&self, index: Coord<N>) -> &Self::Output {
        // Equivalent to: &self.inner[index.y()][index.x()]
        self.inner_linear(index.index() as isize)
    }
}

impl<T: Copy, const N: usize> Index<(usize, usize)> for SquareGrid<T, N> {
    type Output = T;

    fn index(&self, index: (usize, usize)) -> &Self::Output {
        // Equivalent to: self.index(Coord::<N>::from_xy(index.0, index.1))
        &self.inner[index.1][index.0]
    }
}

impl<T: Copy, const N: usize> IndexMut<Coord<N>> for SquareGrid<T, N> {
    fn index_mut(&mut self, index: Coord<N>) -> &mut Self::Output {
        // Equivalent to: self.inner.index_mut(index.y()).index_mut(index.x())
        self.inner_linear_mut(index.index() as isize)
    }
}

impl<T: Copy, const N: usize> IndexMut<(usize, usize)> for SquareGrid<T, N> {
    fn index_mut(&mut self, index: (usize, usize)) -> &mut Self::Output {
        // Equivalent to:self.index_mut(Coord::<N>::from_xy(index.0, index.1))
        self.inner.index_mut(index.1).index_mut(index.0)
    }
}

pub trait DisplayChar {
    fn display_char(&self) -> char;
}

impl DisplayChar for Player {
    fn display_char(&self) -> char {
        match self {
            Player::A => 'a',
            Player::B => 'b',
        }
    }
}

impl<T: DisplayChar + Copy, const N: usize> Display for SquareGrid<T, N> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.fmt_with_conf(f, N >= 10, N >= 10)
    }
}

fn horizontal_axis(n: usize, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    write!(f, " ")?;
    for col in 0..n {
        let letter = (('a' as u8) + (col as u8)) as char;
        write!(f, "{}", letter)?;
    }
    write!(f, "\n")
}

fn line(start: &str, middle: &str, end: &str, n: usize, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    write!(f, "{}", start)?;
    for _ in 0..n {
        write!(f, "{}", middle)?;
    }
    write!(f, "{}", end)?;
    write!(f, "\n")
}

fn space(size: usize, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    if size < 10 {
        write!(f, " ")
    } else if size < 100 {
        write!(f, "  ")
    } else {
        write!(f, "   ")
    }
}

impl DisplayChar for u8 {
    fn display_char(&self) -> char {
        self.to_string().chars().nth(0).unwrap_or(' ')
    }
}

impl DisplayChar for bool {
    fn display_char(&self) -> char {
        match self {
            true => 'X',
            false => '_',
        }
    }
}

impl<T: DisplayChar> DisplayChar for Option<T> {
    fn display_char(&self) -> char {
        match self {
            Some(c) => c.display_char(),
            None => ' ',
        }
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_indexing() {
        let mut grid = SquareGrid::<u8, 2>::new(0);
        grid[(0, 0)] = 1;
        grid[(1, 1)] = 2;

        grid[(0, 1)] = 3;
        grid[(1, 0)] = 4;

        println!("{}", grid);
        assert_eq!(
            format!("{}", grid),
            "    ab\n   ┌──┐\n02 ┆32┆ 02\n01 ┆14┆ 01\n   └──┘\n    ab\n"
        );
    }
}
