use std::fmt::{Debug, Display, Formatter};

use internal_iterator::InternalIterator;

use crate::board::{self, AvailableMovesIterator, Board, BoardDone, BoardSymmetry, Outcome, PlayError, Player};
use crate::symmetry;
use crate::util::coord::{self};
use crate::util::movement::OrthogonalMove;
use crate::util::square_grid::SquareGrid;

use super::cell_info::CellInfo;
use super::piece::Piece;
use super::rules::Rules;
use super::{variant, BoardWithPieces, BoardWithRules, Move};

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct TaflBoard<const N: usize> {
    pub(super) pieces: SquareGrid<Option<Piece>, N>,
    pub(super) forbidden_for_pieces: SquareGrid<bool, N>,
    pub(super) forbidden_for_king: SquareGrid<bool, N>,
    pub(super) king_victory: SquareGrid<bool, N>,
    pub(super) cell_info: SquareGrid<Option<CellInfo>, N>,
    pub(super) player: Player,
    pub(super) outcome: Option<Outcome>,
    pub(super) rules: Rules<N>,
}

pub type Coord<const N: usize> = coord::Coord<N, N>;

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
    fn is_forbidden_for_king(&self, coord: Coord<N>) -> bool {
        self.forbidden_for_king[coord]
    }

    fn is_forbidden_for_pieces(&self, coord: Coord<N>) -> bool {
        self.forbidden_for_pieces[coord]
    }

    fn rules(&self) -> &'_ Rules<N> {
        &self.rules
    }

    fn supports_capture(&self, coord: Coord<N>, player: Player) -> bool {
        if self.pieces[coord].filter(|piece| piece.side() == player).is_some() {
            return true;
        }
        match self.cell_info[coord] {
            Some(CellInfo::Fort) => true,
            Some(CellInfo::Castle) => match self.rules.castle_capture {
                super::SpecialCapture::Never => false,
                super::SpecialCapture::Always => true,
                super::SpecialCapture::WhenEmpty => self.pieces[coord] == None,
            },
            _ => false,
        }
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
        self.pieces[mv.end()] = self.pieces[mv.start()];
        self.pieces[mv.start()] = None;
        self.capture_after_move(mv.end());
        self.player = self.player.other();
        Ok(())
    }

    fn outcome(&self) -> Option<Outcome> {
        match self.get_king() {
            None => Some(Outcome::WonBy(Player::A)),
            Some(pos) => {
                if self.king_victory[pos] {
                    Some(Outcome::WonBy(Player::B))
                } else {
                    None
                }
            }
        }
    }

    fn can_lose_after_move() -> bool {
        false
    }
}

impl<const N: usize> BoardSymmetry<TaflBoard<N>> for TaflBoard<N> {
    type Symmetry = symmetry::D4Symmetry;
    type CanonicalKey = (u8, u8);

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

    fn canonical_key(&self) -> Self::CanonicalKey {
        todo!()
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
