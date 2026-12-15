use core::panic;
use std::fmt::Display;
use std::ops::ControlFlow;

use super::connect4::Connect4;
use super::hnefatafl::TaflBoard;
use super::onitama::OnitamaBoard;
use super::ttt::TTTBoard;
use crate::ai::minimax::Heuristic;
use crate::board::{AvailableMovesIterator, Board, BoardDone, Outcome, PlayError, Player};
use crate::impl_unit_symmetry_board;
use internal_iterator::InternalIterator;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AnyBoard {
    // Arbibrary(Box<dyn Board>), we cannot make Board trait object safe
    Onitama(OnitamaBoard),
    Hnefetafl(TaflBoard<11>),
    TicTacToe(TTTBoard),
    Connect4(Connect4),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AnyMove {
    Onitama(<OnitamaBoard as Board>::Move),
    Hnefetafl(<TaflBoard<11> as Board>::Move),
    TicTacToe(<TTTBoard as Board>::Move),
    Connect4(<Connect4 as Board>::Move),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct AnyHeuristic<H> {
    inner: H,
}

macro_rules! match_any_board {
    ($which:ident($board:ident) => $e:expr) => {
        match $which {
            AnyBoard::Onitama($board) => $e,
            AnyBoard::Hnefetafl($board) => $e,
            AnyBoard::TicTacToe($board) => $e,
            AnyBoard::Connect4($board) => $e,
        }
    };
}

macro_rules! match_any_move {
    ($which:ident($mv:ident) => $e:expr) => {
        match $which {
            AnyMove::Onitama($mv) => $e,
            AnyMove::Hnefetafl($mv) => $e,
            AnyMove::TicTacToe($mv) => $e,
            AnyMove::Connect4($mv) => $e,
        }
    };
}

macro_rules! match_any_and_move {
    ($self:ident($board:ident, $mv:ident) => $e:expr, _ => $err:expr,) => {
        match ($self, $mv) {
            (AnyBoard::Onitama($board), AnyMove::Onitama($mv)) => $e,
            (AnyBoard::Hnefetafl($board), AnyMove::Hnefetafl($mv)) => $e,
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
        false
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
            AnyBoard::Hnefetafl(board) => {
                let func = |mv| f(AnyMove::Hnefetafl(mv));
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

impl<H> AnyHeuristic<H> {
    pub fn new(inner: H) -> Self {
        Self { inner }
    }
}

impl<H: Heuristic<OnitamaBoard>> Heuristic<AnyBoard> for AnyHeuristic<H> {
    type V = H::V;

    fn value(&self, board: &AnyBoard, depth: u32) -> Self::V {
        match board {
            AnyBoard::Onitama(board) => self.inner.value(board, depth),
            other => panic!("Not an onitama board, got: {:?}", other),
        }
    }

    fn merge(old: Self::V, new: Self::V) -> (Self::V, std::cmp::Ordering) {
        H::merge(old, new)
    }
}

impl_unit_symmetry_board!(AnyBoard);
