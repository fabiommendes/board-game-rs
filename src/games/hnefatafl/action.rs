use crate::{
    board::Player,
    util::{direction, direction_set::DirectionSet, movement},
};

use super::Coord;

pub type Move<const N: usize> = movement::OrthogonalMove<Coord<N>>;
pub type Direction = direction::Orthogonal;

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Action<const N: usize> {
    SimpleMove(Move<N>),
    MoveAndCapture(Move<N>, DirectionSet, Player),
    MoveAndEscape(Move<N>),
    MoveAndCaptureKing(Move<N>, Direction),
}

impl<const N: usize> Action<N> {
    pub fn new(mv: Move<N>) -> Self {
        Self::SimpleMove(mv)
    }

    pub fn movement(&self) -> Move<N> {
        match self {
            Self::SimpleMove(mv) => *mv,
            Self::MoveAndCapture(mv, _, _) => *mv,
            Self::MoveAndCaptureKing(mv, _) => *mv,
            Self::MoveAndEscape(mv) => *mv,
        }
    }

    pub fn with_capture_at(&mut self, direction: Direction, kind: Player) {
        match self {
            Self::SimpleMove(mv) => {
                *self = Self::MoveAndCapture(*mv, DirectionSet::single(direction), kind);
            }
            Self::MoveAndCapture(_, captures, kind_) => {
                assert_eq!(*kind_, kind, "Different player kinds");
                (*captures).insert(direction);
            }
            _ => {}
        }
    }

    pub fn with_king_capture_at(&mut self, direction: Direction) {
        *self = Self::MoveAndCaptureKing(self.movement(), direction);
    }

    pub fn escape(&mut self) {
        *self = Self::MoveAndEscape(self.movement());
    }
}
