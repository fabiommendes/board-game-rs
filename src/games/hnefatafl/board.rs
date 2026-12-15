use std::fmt::{Debug, Display, Formatter};

use internal_iterator::InternalIterator;

use crate::board::{self, AvailableMovesIterator, Board, BoardDone, BoardSymmetry, Outcome, PlayError, Player};
use crate::symmetry;
use crate::util::coord;
use crate::util::movement::OrthogonalMove;
use crate::util::square_grid::SquareGrid;

use super::cell_info::CellInfo;
use super::piece::Piece;
use super::rules::Rules;
use super::{variant, BoardWithPieces, BoardWithRules, Move};

/// The game ends when the same position happens this number of times.
const MAX_REPETITIONS: usize = 3;

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct TaflBoard<const N: usize> {
    pub(super) pieces: SquareGrid<Option<Piece>, N>,
    pub(super) forbidden_for_pieces: SquareGrid<bool, N>,
    pub(super) forbidden_for_king: SquareGrid<bool, N>,
    pub(super) king_victory: SquareGrid<bool, N>,
    pub(super) cell_info: SquareGrid<Option<CellInfo>, N>,
    pub(super) player: Player,
    pub(super) outcome: Option<Outcome>,
    pub(super) rules: Rules,
    /// Moves since the last capture. No position before a capture can happen again.
    pub(super) history: Vec<Move<N>>,
}

pub type Coord<const N: usize> = coord::Coord<N, N>;

/// Necessary information to revert a move made with [TaflBoard::make_move].
#[derive(Debug, Clone)]
pub struct UndoMove<const N: usize> {
    mv: Move<N>,
    captured: Vec<(Coord<N>, Piece)>,
}

impl<const N: usize> UndoMove<N> {
    /// Pieces captured by the move.
    pub fn captured(&self) -> &[(Coord<N>, Piece)] {
        &self.captured
    }
}

impl TaflBoard<11> {
    /// Alias to copenhagen.
    pub fn new() -> Self {
        variant::copenhagen()
    }
}

impl<const N: usize> TaflBoard<N> {
    pub fn coord(&self, x: usize, y: usize) -> Coord<N> {
        Coord::<N>::from_xy(x, y)
    }

    pub fn size(&self) -> usize {
        N
    }

    /// Keep the rules and the special cells of this board, but start from a different position.
    ///
    /// The position has one line for each row, from top to bottom, using the characters `*`
    /// (attacker), `o` (defender) and `K` (king). All other characters are empty cells.
    pub fn with_position(&self, position: &str, next_player: Player) -> Self {
        let mut board = self.clone();
        board.pieces = variant::parse_pieces(position);
        board.player = next_player;
        board.history.clear();
        board.outcome = board.compute_outcome();
        board
    }

    /// Return true if the king escapes when it reaches the given position
    pub fn is_king_victory(&self, coord: Coord<N>) -> bool {
        self.king_victory[coord]
    }

    /// Return true if the rules allow exit forts and the king is inside of one.
    pub fn is_exit_fort_victory(&self) -> bool {
        self.rules.exit_forts && self.get_king().is_some_and(|king| self.is_in_exit_fort(king))
    }

    /// Moves made since the last capture.
    pub fn moves_since_capture(&self) -> &[Move<N>] {
        &self.history
    }

    /// Move piece, remove the captured pieces and pass the turn.
    ///
    /// This is the fast path used by bots: it does not check if the move is available and does not
    /// update [Board::outcome]. Use [Board::play] for everything else.
    pub fn make_move(&mut self, mv: Move<N>) -> UndoMove<N> {
        self.pieces[mv.end()] = self.pieces[mv.start()].take();
        let captured = self.capture_after_move(mv.end());
        self.player = self.player.other();
        UndoMove { mv, captured }
    }

    /// Revert the last call to [TaflBoard::make_move].
    pub fn undo_move(&mut self, undo: UndoMove<N>) {
        self.pieces[undo.mv.start()] = self.pieces[undo.mv.end()].take();
        for (pos, piece) in undo.captured {
            self.pieces[pos] = Some(piece);
        }
        self.player = self.player.other();
    }

    /// Number of times that the current position already happened, including now.
    pub fn repetitions(&self) -> usize {
        let mut past = self.pieces.clone();
        let mut n_different = 0;
        let mut count = 1;

        // There are no captures in the history, so each move can be reverted by moving back
        for (i, mv) in self.history.iter().rev().enumerate() {
            let (start, end) = (mv.start(), mv.end());
            for (pos, value) in [(start, past[end]), (end, None)] {
                n_different -= (past[pos] != self.pieces[pos]) as usize;
                past[pos] = value;
                n_different += (past[pos] != self.pieces[pos]) as usize;
            }
            let same_player = i % 2 == 1;
            if same_player && n_different == 0 {
                count += 1;
            }
        }
        count
    }

    fn compute_outcome(&self) -> Option<Outcome> {
        let Some(king) = self.get_king() else {
            return Some(Outcome::WonBy(Player::A));
        };
        if self.king_victory[king] || self.is_exit_fort_victory() {
            Some(Outcome::WonBy(Player::B))
        } else if self.rules.encirclement && self.is_encircled() {
            Some(Outcome::WonBy(Player::A))
        } else if !self.has_available_move(self.player) {
            Some(Outcome::WonBy(self.player.other()))
        } else if self.repetitions() >= MAX_REPETITIONS {
            Some(self.rules.repetition)
        } else {
            None
        }
    }
}

impl<const N: usize> BoardWithPieces<N> for TaflBoard<N> {
    fn pieces<'a>(&'a self) -> &'a SquareGrid<Option<Piece>, N> {
        &self.pieces
    }

    fn pieces_mut<'a>(&'a mut self) -> &'a mut SquareGrid<Option<Piece>, N> {
        &mut self.pieces
    }
}

impl<const N: usize> BoardWithRules<N> for TaflBoard<N> {
    fn cell_info(&self, coord: Coord<N>) -> Option<CellInfo> {
        self.cell_info[coord]
    }

    fn is_forbidden_for_king(&self, coord: Coord<N>) -> bool {
        self.forbidden_for_king[coord]
    }

    fn is_forbidden_for_pieces(&self, coord: Coord<N>) -> bool {
        self.forbidden_for_pieces[coord]
    }

    fn rules(&self) -> &'_ Rules {
        &self.rules
    }
}

impl<const N: usize> Board for TaflBoard<N> {
    type Move = OrthogonalMove<Coord<N>>;

    fn next_player(&self) -> Player {
        self.player
    }

    fn available_moves(&self) -> Result<impl InternalIterator<Item = Self::Move> + Clone, BoardDone> {
        AvailableMovesIterator::new(self)
    }

    fn is_available_move(&self, mv: Self::Move) -> Result<bool, BoardDone> {
        self.check_done()?;
        if mv.start() == mv.end() {
            return Ok(false);
        }
        Ok(self.pieces[mv.start()]
            .filter(|piece| piece.side() == self.player)
            .is_some()
            && self.is_clear_path(mv)
            && self.is_valid_destination(mv))
    }

    fn play(&mut self, mv: Self::Move) -> Result<(), PlayError> {
        self.check_can_play(mv)?;

        let undo = self.make_move(mv);
        if undo.captured.is_empty() {
            self.history.push(mv);
        } else {
            self.history.clear();
        }
        self.outcome = self.compute_outcome();
        Ok(())
    }

    fn outcome(&self) -> Option<Outcome> {
        self.outcome
    }

    fn can_lose_after_move() -> bool {
        // Defenders lose after repeating a position or after closing the encirclement themselves
        true
    }
}

impl<const N: usize> board::Alternating for TaflBoard<N> {}

impl<const N: usize> BoardSymmetry<TaflBoard<N>> for TaflBoard<N> {
    type Symmetry = symmetry::D4Symmetry;
    type CanonicalKey = (Vec<u8>, Vec<(usize, usize)>);

    fn map(&self, sym: Self::Symmetry) -> Self {
        Self {
            pieces: sym.map_square_grid(&self.pieces),
            forbidden_for_pieces: sym.map_square_grid(&self.forbidden_for_pieces),
            forbidden_for_king: sym.map_square_grid(&self.forbidden_for_king),
            king_victory: sym.map_square_grid(&self.king_victory),
            cell_info: sym.map_square_grid(&self.cell_info),
            player: self.player,
            outcome: self.outcome,
            rules: self.rules.clone(),
            history: self.history.iter().map(|&mv| self.map_move(sym, mv)).collect(),
        }
    }

    fn map_move(
        &self,
        sym: Self::Symmetry,
        mv: <TaflBoard<N> as board::Board>::Move,
    ) -> <TaflBoard<N> as board::Board>::Move {
        let start = sym.map_coord(mv.start(), N);
        let end = sym.map_coord(mv.end(), N);
        Move::try_new(start, end).unwrap()
    }

    /// The special cells are part of the key because some variants are not symmetric.
    fn canonical_key(&self) -> Self::CanonicalKey {
        let cells = Coord::<N>::all().flat_map(|pos| {
            let piece = self.pieces[pos].map_or(0, |piece| 1 + piece as u8);
            let info = self.cell_info[pos].map_or(0, |info| 1 + info as u8);
            [piece, info]
        });
        let history = self.history.iter().map(|mv| (mv.start().index(), mv.end().index()));
        (cells.collect(), history.collect())
    }
}

impl<'a, const N: usize> InternalIterator for AvailableMovesIterator<'a, TaflBoard<N>> {
    type Item = OrthogonalMove<Coord<N>>;

    fn try_for_each<R, F>(self, f: F) -> std::ops::ControlFlow<R>
    where
        F: FnMut(Self::Item) -> std::ops::ControlFlow<R>,
    {
        let iter = self.board().available_moves_for_player(self.board().next_player());
        iter.try_for_each(f)
    }
}

impl<const N: usize> Display for TaflBoard<N> {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        Display::fmt(&self.pieces, f)
    }
}
