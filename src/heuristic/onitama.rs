use std::cmp::{max, Ordering};

use crate::ai::minimax::Heuristic;
use crate::ai::solver::SolverHeuristic;
use crate::board::Board;
use crate::games::onitama::OnitamaBoard;

#[derive(Debug, Clone, Copy)]
pub struct OnitamaMaterialHeuristic;

impl Heuristic<OnitamaBoard> for OnitamaMaterialHeuristic {
    type V = isize;

    fn value(&self, board: &OnitamaBoard, length: u32) -> Self::V {
        if board.outcome().is_some() {
            return SolverHeuristic.value(board, length).to_i32() as isize;
        }

        let mut value = 0;
        let player = board.next_player();
        for piece in board.grid().items().filter_map(|(_, piece)| piece) {
            if piece.side == player {
                value += 1;
            } else {
                value -= 1;
            }
        }
        value
    }

    fn merge(old: Self::V, new: Self::V) -> (Self::V, Ordering) {
        (max(old, new), new.cmp(&old))
    }
}
