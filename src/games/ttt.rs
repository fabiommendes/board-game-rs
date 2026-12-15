use std::fmt::{Debug, Display, Formatter};
use std::ops::ControlFlow;

use internal_iterator::InternalIterator;

use crate::board::{Alternating, AvailableMovesIterator, Board, BoardDone, Outcome, PlayError, Player};
use crate::impl_unit_symmetry_board;
use crate::util::coord::Coord3;

#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub struct TTTBoard {
    tiles: [Option<Player>; 9],
    next_player: Player,
    outcome: Option<Outcome>,
}

const LINES: &[[(usize, usize); 3]] = &[
    [(0, 0), (0, 1), (0, 2)],
    [(1, 0), (1, 1), (1, 2)],
    [(2, 0), (2, 1), (2, 2)],
    [(0, 0), (1, 0), (2, 0)],
    [(0, 1), (1, 1), (2, 1)],
    [(0, 2), (1, 2), (2, 2)],
    [(0, 0), (1, 1), (2, 2)],
    [(0, 2), (1, 1), (2, 0)],
];

impl Default for TTTBoard {
    fn default() -> Self {
        TTTBoard {
            tiles: Default::default(),
            next_player: Player::A,
            outcome: None,
        }
    }
}

impl TTTBoard {
    pub fn tile(&self, coord: Coord3) -> Option<Player> {
        self.tiles[coord.index() as usize]
    }
}

impl Board for TTTBoard {
    type Move = Coord3;

    fn next_player(&self) -> Player {
        self.next_player
    }

    fn is_available_move(&self, mv: Self::Move) -> Result<bool, BoardDone> {
        self.check_done()?;
        Ok(self.tiles[mv.index() as usize].is_none())
    }

    fn play(&mut self, mv: Self::Move) -> Result<(), PlayError> {
        self.check_can_play(mv)?;

        self.tiles[mv.index() as usize] = Some(self.next_player);

        let won = LINES.iter().any(|line| {
            line.iter().all(|&(lx, ly)| {
                let li = Coord3::from_xy(lx as usize, ly as usize).index() as usize;
                self.tiles[li] == Some(self.next_player)
            })
        });
        let draw = self.tiles.iter().all(|tile| tile.is_some());

        self.outcome = if won {
            Some(Outcome::WonBy(self.next_player))
        } else if draw {
            Some(Outcome::Draw)
        } else {
            None
        };

        self.next_player = self.next_player.other();
        Ok(())
    }

    fn outcome(&self) -> Option<Outcome> {
        self.outcome
    }

    fn can_lose_after_move() -> bool {
        false
    }

    fn available_moves(&self) -> Result<impl InternalIterator<Item = Self::Move> + Clone, BoardDone> {
        AvailableMovesIterator::new(self)
    }
}

impl Alternating for TTTBoard {}

impl_unit_symmetry_board!(TTTBoard);

fn tile_to_char(tile: Option<Player>) -> char {
    match tile {
        Some(Player::A) => 'a',
        Some(Player::B) => 'b',
        None => ' ',
    }
}

impl Display for TTTBoard {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "+---+")?;
        for y in 0..3 {
            write!(f, "|")?;
            for x in 0..3 {
                let coord = Coord3::from_xy(x, y);
                write!(f, "{}", tile_to_char(self.tiles[coord.index() as usize]))?;
            }
            write!(f, "|")?;

            if y == 1 {
                write!(f, "   {}", tile_to_char(Some(self.next_player)))?;
            }

            writeln!(f)?;
        }

        writeln!(f, "+---+")?;
        Ok(())
    }
}

impl<'a> InternalIterator for AvailableMovesIterator<'a, TTTBoard> {
    type Item = <TTTBoard as Board>::Move;

    fn try_for_each<R, F>(self, mut f: F) -> std::ops::ControlFlow<R>
    where
        F: FnMut(Self::Item) -> std::ops::ControlFlow<R>,
    {
        for coord in Coord3::all() {
            if self.board().is_available_move(coord) == Ok(true) {
                f(coord)?;
            }
        }
        ControlFlow::Continue(())
    }
}
