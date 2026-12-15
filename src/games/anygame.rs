use std::fmt::Display;
use std::ops::ControlFlow;

use super::connect4::Connect4;
use super::hnefatafl::TaflBoard;
use super::onitama::OnitamaBoard;
use super::ttt::TTTBoard;
use crate::ai::minimax::Heuristic;
use crate::ai::solver::SolverHeuristic;
use crate::board::{Alternating, AvailableMovesIterator, Board, BoardDone, Outcome, PlayError, Player};
use crate::heuristic::hnefatafl::TaflHeuristic;
use crate::heuristic::onitama::OnitamaMaterialHeuristic;
use crate::impl_unit_symmetry_board;
use internal_iterator::InternalIterator;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AnyBoard {
    // Arbibrary(Box<dyn Board>), we cannot make Board trait object safe
    Onitama(OnitamaBoard),
    Hnefatafl(TaflBoard<11>),
    TicTacToe(TTTBoard),
    Connect4(Connect4),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AnyMove {
    Onitama(<OnitamaBoard as Board>::Move),
    Hnefatafl(<TaflBoard<11> as Board>::Move),
    TicTacToe(<TTTBoard as Board>::Move),
    Connect4(<Connect4 as Board>::Move),
}

/// Default heuristic for each game. Games without a specific one only consider the final result.
#[derive(Clone, Default, Debug)]
pub struct AnyHeuristic {
    tafl: TaflHeuristic,
}

macro_rules! match_any_board {
    ($which:ident($board:ident) => $e:expr) => {
        match $which {
            AnyBoard::Onitama($board) => $e,
            AnyBoard::Hnefatafl($board) => $e,
            AnyBoard::TicTacToe($board) => $e,
            AnyBoard::Connect4($board) => $e,
        }
    };
}

macro_rules! match_any_move {
    ($which:ident($mv:ident) => $e:expr) => {
        match $which {
            AnyMove::Onitama($mv) => $e,
            AnyMove::Hnefatafl($mv) => $e,
            AnyMove::TicTacToe($mv) => $e,
            AnyMove::Connect4($mv) => $e,
        }
    };
}

macro_rules! match_any_and_move {
    ($self:ident($board:ident, $mv:ident) => $e:expr, _ => $err:expr,) => {
        match ($self, $mv) {
            (AnyBoard::Onitama($board), AnyMove::Onitama($mv)) => $e,
            (AnyBoard::Hnefatafl($board), AnyMove::Hnefatafl($mv)) => $e,
            (AnyBoard::TicTacToe($board), AnyMove::TicTacToe($mv)) => $e,
            (AnyBoard::Connect4($board), AnyMove::Connect4($mv)) => $e,
            _ => $err,
        }
    };
}

impl Board for AnyBoard {
    type Move = AnyMove;

    fn next_player(&self) -> Player {
        match_any_board!(self(board) => board.next_player())
    }

    fn is_available_move(&self, mv: Self::Move) -> Result<bool, BoardDone> {
        match_any_and_move!(
            self(board, mv) => board.is_available_move(mv),
            _ => Ok(false),
        )
    }

    fn play(&mut self, mv: Self::Move) -> Result<(), PlayError> {
        match_any_and_move!(
            self(board, mv) => board.play(mv),
            _ => Err(PlayError::UnavailableMove),
        )
    }

    fn outcome(&self) -> Option<Outcome> {
        match_any_board!(self(board) => board.outcome())
    }

    fn can_lose_after_move() -> bool {
        true
    }

    fn available_moves(&self) -> Result<impl InternalIterator<Item = Self::Move> + Clone, BoardDone> {
        AvailableMovesIterator::new(self)
    }
}

impl<'a> InternalIterator for AvailableMovesIterator<'a, AnyBoard> {
    type Item = AnyMove;

    fn try_for_each<R, F>(self, mut f: F) -> ControlFlow<R>
    where
        F: FnMut(Self::Item) -> ControlFlow<R>,
    {
        match self.board() {
            AnyBoard::Onitama(board) => {
                let func = |mv| f(AnyMove::Onitama(mv));
                match board.available_moves() {
                    Ok(iter) => iter.try_for_each(func),
                    Err(_) => ControlFlow::Continue(()),
                }
            }
            AnyBoard::Hnefatafl(board) => {
                let func = |mv| f(AnyMove::Hnefatafl(mv));
                match board.available_moves() {
                    Ok(iter) => iter.try_for_each(func),
                    Err(_) => ControlFlow::Continue(()),
                }
            }
            AnyBoard::TicTacToe(board) => {
                let func = |mv| f(AnyMove::TicTacToe(mv));
                match board.available_moves() {
                    Ok(iter) => iter.try_for_each(func),
                    Err(_) => ControlFlow::Continue(()),
                }
            }
            AnyBoard::Connect4(board) => {
                let func = |mv| f(AnyMove::Connect4(mv));
                match board.available_moves() {
                    Ok(iter) => iter.try_for_each(func),
                    Err(_) => ControlFlow::Continue(()),
                }
            }
        }
    }
}

impl Display for AnyBoard {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match_any_board!(self(board) => board.fmt(f))
    }
}

impl Display for AnyMove {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match_any_move!(self(mv) => mv.fmt(f))
    }
}

impl Heuristic<AnyBoard> for AnyHeuristic {
    type V = i32;

    fn value(&self, board: &AnyBoard, length: u32) -> Self::V {
        match board {
            AnyBoard::Onitama(board) => OnitamaMaterialHeuristic.value(board, length) as i32,
            AnyBoard::Hnefatafl(board) => self.tafl.value(board, length),
            AnyBoard::TicTacToe(board) => SolverHeuristic.value(board, length).to_i32(),
            AnyBoard::Connect4(board) => SolverHeuristic.value(board, length).to_i32(),
        }
    }

    fn merge(old: Self::V, new: Self::V) -> (Self::V, std::cmp::Ordering) {
        (old.max(new), new.cmp(&old))
    }
}

impl Alternating for AnyBoard {}

impl_unit_symmetry_board!(AnyBoard);
