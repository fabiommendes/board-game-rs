use internal_iterator::InternalIterator;

use crate::util::{movement::OrthogonalMove, square_grid::SquareGrid};

use super::{Coord, Piece};

/// Functionality that depends only on a board having SquareGrid<N> of pieces
pub trait BoardWithPieces<const N: usize> {
    fn pieces<'a>(&'a self) -> &'a SquareGrid<Option<Piece>, N>;
    fn pieces_mut<'a>(&'a mut self) -> &'a mut SquareGrid<Option<Piece>, N>;

    /// Return the king position, if on board.
    fn get_king(&self) -> Option<Coord<N>> {
        for (pos, cell) in self.pieces().items() {
            if cell == Some(Piece::King) {
                return Some(pos);
            }
        }
        return None;
    }

    /// Return true if the path from mv.start() (excluding) to mv.end() has only empty cells.
    fn is_clear_path(&self, mv: OrthogonalMove<Coord<N>>) -> bool {
        mv.intermediate_positions().skip(1).all(|x| self.pieces()[x] == None)
    }

    /// Iterate over all positions that can be accessed by orthogonal moves.
    ///
    /// It stops moving if there is a blocking piece, but it does not exclude invalid
    /// destinations (e.g., forts for pieces) because those depend on the specific rule set.
    fn non_blocked_positions(&self, coord: Coord<N>) -> impl InternalIterator<Item = Coord<N>> {
        coord.orthogonal_while(move |coord: Coord<N>| self.pieces()[coord].is_none())
    }
}
