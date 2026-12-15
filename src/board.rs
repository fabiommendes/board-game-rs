use std::fmt::{Debug, Display};
use std::hash::Hash;
use std::marker::PhantomData;

use internal_iterator::InternalIterator;
use rand::Rng;

use crate::symmetry::Symmetry;

// TODO consider adding pseudo-legal movegen and a play variant that can reject non-available moves

/// One of the two players.
#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash)]
pub enum Player {
    A,
    B,
}

/// The absolute outcome for a game.
#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash)]
pub enum Outcome {
    WonBy(Player),
    Draw,
}

/// The error returned when a [Board] is done, causing the called function to not work.
#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub struct BoardDone;

/// The error returned when [Board::play] fails.
#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub enum PlayError {
    BoardDone,
    UnavailableMove,
}

/// The main trait of this crate. Represents the state of a game.
///
/// Each game implementation is supposed to provide its own constructors to allow for customizable start positions.
///
/// Implementing [Board] also requires [BoardSymmetry] and [BoardMoves] to be implemented.
///
/// Additionally it can be useful to implement [Hash] for both the board and move types, some utility functions require those extra bounds.
/// Do **not** implement [Copy] for the board, since the type is mutated by some of the functions and this can quickly lead to confusion.
pub trait Board: 'static + Debug + Display + Clone + Eq + Send + Sync + BoardSymmetry<Self> {
    /// The type used to represent moves on this board.
    type Move: Debug + Display + Eq + Copy + Send + Sync;

    /// Return the next player to make a move.
    /// If the board is done this is the player that did not play the last move for consistency.
    fn next_player(&self) -> Player;

    /// Return whether the given move is available.
    fn is_available_move(&self, mv: Self::Move) -> Result<bool, BoardDone>;

    /// Pick a random move from the `available_moves` with a uniform distribution.
    /// Can be overridden for better performance.
    fn random_available_move(&self, rng: &mut impl Rng) -> Result<Self::Move, BoardDone> {
        let count = self.available_moves()?.count();
        let index = rng.gen_range(0..count);
        // we can unwrap since we just picked the index to fall in the range
        //   and we can assume the number of available moves did not change
        Ok(self.available_moves()?.nth(index).unwrap())
    }

    // TODO is play with an invalid move allowed to leave the board in an inconsistent state?
    /// Play the move `mv`, modifying this board.
    fn play(&mut self, mv: Self::Move) -> Result<(), PlayError>;

    /// Clone this board, play `mv` on it and return the new board.
    /// Can be overridden for better performance.
    fn clone_and_play(&self, mv: Self::Move) -> Result<Self, PlayError> {
        let mut next = self.clone();
        next.play(mv)?;
        Ok(next)
    }

    /// The outcome of this board, is `None` when this games is not done yet.
    fn outcome(&self) -> Option<Outcome>;

    /// Whether this games is done.
    fn is_done(&self) -> bool {
        self.outcome().is_some()
    }

    /// Whether the player who plays a move can lose by playing that move.
    /// Symbolically whether `b.won_by() == Some(Winner::Player(b.next_player()))` can ever be true.
    /// This may be pessimistic, returning `true` is always correct.
    fn can_lose_after_move() -> bool;

    /// Returns
    /// * `Err(BoardDone)` if `self.is_done()`
    /// * `Ok(())` otherwise.
    fn check_done(&self) -> Result<(), BoardDone> {
        match self.is_done() {
            true => Err(BoardDone),
            false => Ok(()),
        }
    }

    /// Returns
    /// * `Err(BoardDone)` if `self.is_done()`
    /// * `Err(UnavailableMove)` if `!self.is_available_move(mv)`
    /// * `Ok(())` otherwise.
    fn check_can_play(&self, mv: Self::Move) -> Result<(), PlayError> {
        match self.is_available_move(mv)? {
            true => Ok(()),
            false => Err(PlayError::UnavailableMove),
        }
    }

    /// The same as `self.play(self.random_available_move(rng))`, but needs less error handling.
    /// Can be overridden for better performance by skipping the valid move check.
    fn play_random_available_move(&mut self, rng: &mut impl Rng) -> Result<(), BoardDone> {
        self.play(self.random_available_move(rng)?).unwrap();
        Ok(())
    }

    /// The same as `self.available_moves().map(|mv| self.clone_and_play(mv))`, but needs less error handling.
    /// Can be overridden for better performance by skipping the valid move check.
    fn children(&self) -> Result<impl InternalIterator<Item = (Self::Move, Self)>, BoardDone> {
        let moves = self.available_moves()?;
        Ok(moves.map(move |mv| {
            let next = self.clone_and_play(mv).unwrap();
            (mv, next)
        }))
    }

    /// Return an iterator over available moves, is always nonempty. No guarantees are made about the ordering except
    /// that it stays consistent when the board is not modified.
    /// Panics if this board is done.
    fn available_moves(&self) -> Result<impl InternalIterator<Item = Self::Move> + Clone, BoardDone>;
}

/// A marker trait for boards which guarantee that [Board::next_player] flips after a move is played.
pub trait Alternating {}

/// Auto trait for [Board]s that also implement [Alternating].
pub trait AltBoard: Board + Alternating {}

impl<B: Board + Alternating> AltBoard for B {}

/// Utility macro to implement [BoardSymmetry] for boards with [UnitSymmetry](crate::symmetry::UnitSymmetry).
#[macro_export]
macro_rules! impl_unit_symmetry_board {
    ($B:ty) => {
        impl $crate::board::BoardSymmetry<$B> for $B {
            type Symmetry = $crate::symmetry::UnitSymmetry;
            type CanonicalKey = ();

            fn map(&self, _: Self::Symmetry) -> Self {
                self.clone()
            }

            fn map_move(
                &self,
                _: Self::Symmetry,
                mv: <$B as $crate::board::Board>::Move,
            ) -> <$B as $crate::board::Board>::Move {
                mv
            }

            fn canonical_key(&self) -> Self::CanonicalKey {}
        }
    };
}

/// A helper trait that describes the ways in which a board is symmetric.
/// For boards without any symmetry, the macro [impl_unit_symmetry_board] can be used to reduce boilerplate.
/// This is a separate trait specifically to allow this trick to work.
pub trait BoardSymmetry<B: Board>: Sized {
    /// The type used to represent symmetries.
    type Symmetry: Symmetry;

    /// The type used by [Self::canonical_key].
    type CanonicalKey: Ord;

    /// Map this board under the given symmetry.
    fn map(&self, sym: Self::Symmetry) -> Self;

    /// Map a move under the given symmetry.
    fn map_move(&self, sym: Self::Symmetry, mv: B::Move) -> B::Move;

    /// Extract **all** of the state from this board that can potentially change when calling [Self::map].
    /// This is used by [Self::canonicalize] to determine which symmetry ends up as the canonical one for the given board.
    fn canonical_key(&self) -> Self::CanonicalKey;

    /// Convert this board to a canonical version,
    /// by mapping it with the symmetry that results in the smallest [Self::canonical_key].
    ///
    /// This implies that the returned board is the same for any symmetry of this board,
    /// which can be useful for deduplication in things like transposition takes.
    ///
    /// Implementations are free to override this function if they can provide a faster one.
    fn canonicalize(&self) -> Self {
        Self::Symmetry::all()
            .iter()
            .map(|&sym| self.map(sym))
            .min_by_key(|cand| cand.canonical_key())
            .unwrap()
    }
}

impl Player {
    pub const BOTH: [Player; 2] = [Player::A, Player::B];

    pub fn other(self) -> Player {
        match self {
            Player::A => Player::B,
            Player::B => Player::A,
        }
    }

    pub fn index(self) -> usize {
        match self {
            Player::A => 0,
            Player::B => 1,
        }
    }

    pub fn to_char(self) -> char {
        match self {
            Player::A => 'A',
            Player::B => 'B',
        }
    }

    pub fn sign<V: num_traits::One + std::ops::Neg<Output = V>>(self, pov: Player) -> V {
        if self == pov {
            V::one()
        } else {
            -V::one()
        }
    }
}

/// A convenient type to use for the iterator returned by [BoardMoves::all_possible_moves].
#[derive(Debug, Clone)]
pub struct AllMovesIterator<B: Board>(PhantomData<B>);

impl<B: Board> Default for AllMovesIterator<B> {
    fn default() -> Self {
        AllMovesIterator(PhantomData)
    }
}

/// A convenient type to use for the iterator returned by [BoardMoves::available_moves].
#[derive(Debug, Clone)]
pub struct AvailableMovesIterator<'a, B: Board> {
    board: &'a B,
}

impl<'a, B: Board> AvailableMovesIterator<'a, B> {
    pub fn new(board: &'a B) -> Result<Self, BoardDone> {
        board.check_done()?;
        Ok(AvailableMovesIterator { board })
    }

    pub fn board(&self) -> &'a B {
        self.board
    }
}

impl From<BoardDone> for PlayError {
    fn from(_: BoardDone) -> Self {
        PlayError::BoardDone
    }
}
