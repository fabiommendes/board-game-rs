use crate::{
    math::{xy, Coord, Coords},
    utils::lazy_extend::LazyExtends,
};
use getset::Getters;
use std::{
    collections::HashSet,
    ops::{Index, IndexMut},
};

use super::{
    abstract_board::AbstractBoard,
    Cell::{self, *},
    Side,
};

#[derive(Clone, Debug, PartialEq, Eq, Getters)]
pub struct Board {
    pub(crate) data: Vec<Vec<Cell>>,

    #[getset(get = "pub")]
    forts: Vec<Coords>,

    #[getset(get = "pub")]
    castles: Vec<Coords>,
}

pub struct BoardIter<'a> {
    i: usize,
    j: usize,
    data: &'a Vec<Vec<Cell>>,
}

pub enum Place {
    Regular,
    Fort,
    Castle,
    Edge,
}

enum Binary {
    FIRST_OPTION,
    SECOND_OPTION,
}

/// A Board with pieces of type T and a binary player type of type Player.
pub trait AbstractBoardWithTwoPlayers<T, Side>: AbstractBoard<T>
where
    Side: Into<Binary>,
{
    /// Number pieces of the given type, excluding king.
    fn n_pieces(&self, side: Side) -> usize {
        match side {
            Side::Attacker => self.iter_attacking_pieces().count(),
            Side::Defender => self.iter_defending_pieces(false).count(),
        }
    }

    /// Iterate over all pieces of the given side, returning their positions.
    fn iter_pieces<'a>(&'a self, side: Side, king: bool) -> Box<dyn Iterator<Item = Coords>> {
        match side {
            Side::Attacker => Box::new(self.iter_attacking_pieces()),
            Side::Defender => Box::new(self.iter_defending_pieces(king)),
        }
    }

    /// Number of pieces of the given side adjacent to position.
    fn n_adjacent(&self, pos: Coords, side: Side) -> usize {
        pos.iter_adjacent()
            .filter_map(move |adjacent| self.get(adjacent).filter(|c| side.owns(*c)))
            .count()
    }

    /// Number of pieces of the given side adjacent or diagonal to position.
    fn n_nearby(&self, pos: Coords, side: Side) -> usize {
        pos.iter_nearby()
            .filter_map(move |adjacent| self.get(adjacent).filter(|&c| side.owns(c)))
            .count()
    }
}

impl AbstractBoard<Cell> for Board {
    #[inline]
    fn size(&self) -> usize {
        self.data.len()
    }

    #[inline]
    fn get(&self, coords: Coords) -> Option<Cell> {
        let Coords { x, y } = coords;
        let size = self.size() as Coord;
        if x >= 0 && x < size && y >= 0 && y < size {
            Some(self.data[x as usize][y as usize])
        } else {
            None
        }
    }

    #[inline]
    fn get_mut(&mut self, coords: Coords) -> Option<&mut Cell> {
        let Coords { x, y } = coords;
        let size = self.size() as Coord;
        if x >= 0 && x < size && y >= 0 && y < size {
            self.data.get_mut(x as usize)?.get_mut(y as usize)
        } else {
            None
        }
    }
}

impl Board {
    pub fn new(n: usize) -> Self {
        let m = n as Coord;
        Board {
            data: vec![vec![Empty; n]; n],
            forts: vec![xy(0, 0), xy(0, m - 1), xy(m - 1, 0), xy(m - 1, m - 1)],
            castles: vec![xy(m / 2, m / 2)],
        }
    }

    //
    // ITERATORS
    //

    pub(crate) fn iter_attacking_pieces<'a>(&'a self) -> impl Iterator<Item = Coords> + 'a {
        self.into_iter().filter_map(|(pos, cell)| match cell {
            Attacker => Some(pos),
            _ => None,
        })
    }

    pub(crate) fn iter_defending_pieces<'a>(&'a self, king: bool) -> impl Iterator<Item = Coords> + 'a {
        self.into_iter().filter_map(move |(pos, cell)| match (cell, king) {
            (Defender, _) | (King, true) => Some(pos),
            _ => None,
        })
    }

    //
    // Board regions.
    //

    /// Return all empty cells reachable from the given position.
    pub(crate) fn reachable_from<T: Default + Extend<Coords>>(&self, pos: Coords) -> T {
        let mut result: T = Default::default();
        result.extend(self.iter_up_from(pos).take_while(|&p| self.is_empty(p)));
        result.extend(self.iter_down_from(pos).take_while(|&p| self.is_empty(p)));
        result.extend(self.iter_right_from(pos).take_while(|&p| self.is_empty(p)));
        result.extend(self.iter_left_from(pos).take_while(|&p| self.is_empty(p)));

        result
    }

    pub(crate) fn reachable_from_iter(&self, pos: Coords) -> impl Iterator<Item = Coords> {
        self.reachable_from::<LazyExtends<Coords>>(pos).into_iter()
    }

    pub(crate) fn reachable_from_set(&self, pos: Coords) -> impl Iterator<Item = Coords> {
        self.reachable_from::<HashSet<Coords>>(pos).into_iter()
    }
}
