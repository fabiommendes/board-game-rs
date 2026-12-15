use std::{convert::TryInto, ops::ControlFlow};

use internal_iterator::InternalIterator;

use crate::{
    board::{Board, Player},
    util::{
        direction::{Directional, Orthogonal},
        movement::{Move, OrthogonalMove},
    },
};

use super::{BoardWithPieces, Coord, Piece, Rules};

/// Extend HasPieces to having a rule that determines forbidden destinations.
pub trait BoardWithRules<const N: usize>: BoardWithPieces<N> + Board + Sized {
    /// A reference to the rules object
    fn rules(&self) -> &'_ Rules<N>;

    /// If true, king cannot move to destination.
    fn is_forbidden_for_king(&self, coord: Coord<N>) -> bool;

    /// If true, regular pieces cannot move to destination.
    fn is_forbidden_for_pieces(&self, coord: Coord<N>) -> bool;

    /// Return true position or a piece at given position supports capturing for the given Player
    fn supports_capture(&self, coord: Coord<N>, player: Player) -> bool;

    /// Check if destination is valid for given move
    ///
    /// It does not check if there are pieces in the way. Use is_available_move() to also check that.
    fn is_valid_destination(&self, mv: OrthogonalMove<Coord<N>>) -> bool {
        match self.pieces()[mv.start()] {
            Some(Piece::Attacker) | Some(Piece::Defender) => !self.is_forbidden_for_pieces(mv.end()),
            Some(Piece::King) => !self.is_forbidden_for_king(mv.end()),
            None => false,
        }
    }

    fn available_destinations_from<'a>(&'a self, coord: Coord<N>) -> Option<impl InternalIterator<Item = Coord<N>>> {
        let piece = self.pieces()[coord]?;
        let is_king = piece == Piece::King;

        Some(self.non_blocked_positions(coord).filter(move |&end| {
            if is_king {
                !self.is_forbidden_for_king(end)
            } else {
                !self.is_forbidden_for_pieces(end)
            }
        }))
    }

    fn available_moves_for_player<'a>(&'a self, player: Player) -> AvailableMoves<'a, Self, N> {
        AvailableMoves { board: self, player }
    }

    /// Capture pieces after moving.
    fn capture_after_move(&mut self, coord: Coord<N>) {
        if let Some(piece) = self.pieces()[coord] {
            if piece == Piece::King && !self.rules().king_is_armed {
                return;
            }

            for direction in Orthogonal::clockwise() {
                let _: Option<_> = try {
                    let vulnerable_pos = direction.translate(coord, 1)?;
                    let vulnerable_piece = self.pieces()[vulnerable_pos]?;
                    if vulnerable_piece.side() == piece.side() {
                        continue;
                    }
                    if vulnerable_piece == Piece::King && self.rules().attackers_to_capture_king != 2 {
                        todo!();
                    }

                    let support_pos = direction.translate(coord, 2)?;
                    if self.supports_capture(support_pos, self.next_player()) {
                        let pieces = self.pieces_mut();
                        pieces[vulnerable_pos] = None;
                    }
                };
            }
        }
    }
}

#[derive(Debug)]
pub struct AvailableMoves<'a, B, const N: usize> {
    player: Player,
    board: &'a B,
}

impl<'a, const N: usize, B: BoardWithRules<N>> InternalIterator for AvailableMoves<'a, B, N> {
    type Item = OrthogonalMove<Coord<N>>;

    fn try_for_each<R, F>(self, mut f: F) -> ControlFlow<R>
    where
        F: FnMut(Self::Item) -> ControlFlow<R>,
    {
        for (start, piece) in self.board.pieces().items() {
            if piece.filter(|piece| piece.side() == self.player).is_some() {
                if let Some(ends) = self.board.available_destinations_from(start) {
                    ends.try_for_each(|end| {
                        let mv = Move::new(start, end).try_into().unwrap();
                        f(mv)
                    })?;
                }
            }
        }
        ControlFlow::Continue(())
    }
}

#[cfg(test)]
mod test {
    use crate::games::hnefatafl::copenhagen;

    use super::*;

    #[test]
    fn available_destinations() {
        let board = copenhagen();
        println!("board: {}", board);
        board
            .available_destinations_from(board.coord(3, 0))
            .unwrap()
            .for_each(|c| {
                println!("{}", c);
            });
        assert_eq!(1, 2);
    }
}
