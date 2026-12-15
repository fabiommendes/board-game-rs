// use std::cmp::{max, Ordering};

// use crate::ai::minimax::Heuristic;
// use crate::ai::solver::SolverHeuristic;
// use crate::board::Board;
// use crate::games::hnefatafl::TaflBoard;
// use crate::util::bitboard::BitBoard8;

// #[derive(Debug)]
// pub struct HnefataflHeuristic {
//     pub tile_factor: i32,
//     pub surface_factor: i32,
// }

// impl HnefataflHeuristic {
//     pub fn new(tile_factor: i32, surface_factor: i32) -> Self {
//         HnefataflHeuristic {
//             tile_factor,
//             surface_factor,
//         }
//     }

//     pub fn greedy() -> Self {
//         HnefataflHeuristic {
//             tile_factor: 1,
//             surface_factor: 0,
//         }
//     }
// }

// impl Default for HnefataflHeuristic {
//     fn default() -> Self {
//         HnefataflHeuristic {
//             tile_factor: 100,
//             surface_factor: 10,
//         }
//     }
// }

// impl HnefataflHeuristic {
//     fn player_score(&self, board: &TaflBoard, tiles: BitBoard8) -> i32 {
//         let tile_count = tiles.count() as i32;
//         let surface_area = (tiles.adjacent() & board.free_tiles()).count() as i32;

//         self.tile_factor * tile_count + self.surface_factor * surface_area
//     }
// }

// impl Heuristic<TaflBoard> for HnefataflHeuristic {
//     type V = i32;

//     fn value(&self, board: &TaflBoard, length: u32) -> Self::V {
//         if board.is_done() {
//             // return near-max values for wins/draws/losses
//             SolverHeuristic.value(board, length).to_i32()
//         } else {
//             let (next, other) = board.tiles_pov();
//             self.player_score(board, next) - self.player_score(board, other)
//         }
//     }

//     fn merge(old: Self::V, new: Self::V) -> (Self::V, Ordering) {
//         (max(old, new), new.cmp(&old))
//     }
// }
