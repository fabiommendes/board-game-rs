use std::cmp::{max, Ordering};

use crate::ai::minimax::Heuristic;
use crate::ai::solver::SolverHeuristic;
use crate::board::{Board, Player};
use crate::games::hnefatafl::{BoardWithPieces, BoardWithRules, Coord, Piece, TaflBoard};
use crate::util::direction::{Directional, Orthogonal};

/// Weights of the features that describe a position. Positive values are good for the attackers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaflHeuristic {
    pub attacker: i32,
    pub defender: i32,
    /// Penalty when the king needs 1, 2, 3 or more moves to escape if no other piece moves.
    pub king_distance: [i32; 4],
    /// The king has no path to escape, unless other pieces move.
    pub king_blocked: i32,
    /// Attacker (or other hostile cell) beside the king.
    pub king_neighbor: i32,
    /// Each cell in the edge that the king reaches walking around the attackers.
    pub open_edge: i32,
    /// Each cell that the king reaches walking around the attackers, including the edges.
    pub space: i32,
    /// Attacker in the diagonals that isolate each corner.
    pub corner_guard: i32,
}

impl Default for TaflHeuristic {
    fn default() -> Self {
        TaflHeuristic {
            attacker: 100,
            defender: -150,
            king_distance: [-1500, -400, -150, -50],
            king_blocked: 0,
            king_neighbor: 20,
            open_edge: -30,
            space: -20,
            corner_guard: 100,
        }
    }
}

impl TaflHeuristic {
    /// Only counts pieces.
    pub fn material() -> Self {
        TaflHeuristic {
            attacker: 100,
            defender: -200,
            king_distance: [0; 4],
            king_blocked: 0,
            king_neighbor: 0,
            open_edge: 0,
            space: 0,
            corner_guard: 0,
        }
    }

    /// Score of a game that is not finished, from the point of view of the attackers.
    pub fn attackers_score<const N: usize>(&self, board: &TaflBoard<N>, terrain: &Terrain<N>) -> i32 {
        let layout = Layout::new(board);
        let count = |rows: &Rows<N>| rows.iter().map(|row| row.count_ones() as i32).sum::<i32>();
        let guards: i32 = (0..N)
            .map(|y| (layout.attackers[y] & terrain.corner_guards[y]).count_ones() as i32)
            .sum();

        let mut score = self.attacker * count(&layout.attackers)
            + self.defender * count(&layout.defenders)
            + self.corner_guard * guards;
        let Some(king) = layout.king else { return score };

        if self.king_neighbor != 0 {
            let hostile = Orthogonal::clockwise()
                .filter_map(|dir| dir.translate(king, 1))
                .filter(|&pos| board.supports_capture(pos, Player::A))
                .count();
            score += self.king_neighbor * hostile as i32;
        }
        if self.king_distance != [0; 4] || self.king_blocked != 0 {
            score += match layout.king_distance(terrain, self.king_distance.len()) {
                Some(distance) => self.king_distance[distance.max(1) - 1],
                None => self.king_blocked,
            };
        }
        if self.open_edge != 0 || self.space != 0 {
            let space = layout.king_space();
            let edge: i32 = (0..N).map(|y| (space[y] & edge_row::<N>(y)).count_ones() as i32).sum();
            score += self.space * count(&space) + self.open_edge * edge;
        }
        score
    }
}

/// Set of cells. Each number has the cells of a row and each bit is a column.
type Rows<const N: usize> = [u32; N];

/// Cells with a special meaning for the heuristic. It is the same during all the game.
#[derive(Debug, Clone)]
pub struct Terrain<const N: usize> {
    king_victory: Rows<N>,
    forbidden_for_king: Rows<N>,
    /// Diagonals that isolate the corners.
    corner_guards: Rows<N>,
}

impl<const N: usize> Terrain<N> {
    pub fn new(board: &TaflBoard<N>) -> Self {
        Terrain {
            king_victory: rows_where(|pos| board.is_king_victory(pos)),
            forbidden_for_king: rows_where(|pos| board.is_forbidden_for_king(pos)),
            corner_guards: rows_where(|pos: Coord<N>| {
                let (x, y) = (pos.x(), pos.y());
                x.min(N - 1 - x) + y.min(N - 1 - y) == 2
            }),
        }
    }
}

/// Position of the pieces stored as bits, to analyze many cells at the same time.
#[derive(Debug, Clone)]
pub struct Layout<const N: usize> {
    attackers: Rows<N>,
    /// Does not include the king
    defenders: Rows<N>,
    king: Option<Coord<N>>,
}

impl<const N: usize> Layout<N> {
    pub fn new(board: &TaflBoard<N>) -> Self {
        assert!(N < u32::BITS as usize);
        let mut layout = Layout {
            attackers: [0; N],
            defenders: [0; N],
            king: None,
        };
        for (pos, piece) in board.pieces().items() {
            match piece {
                Some(Piece::Attacker) => layout.attackers[pos.y()] |= 1 << pos.x(),
                Some(Piece::Defender) => layout.defenders[pos.y()] |= 1 << pos.x(),
                Some(Piece::King) => layout.king = Some(pos),
                None => (),
            }
        }
        layout
    }

    /// Number of moves the king needs to escape, considering that no other piece moves.
    ///
    /// Return `limit` if it needs at least that number of moves and `None` if it is not possible.
    pub fn king_distance(&self, terrain: &Terrain<N>, limit: usize) -> Option<usize> {
        let mut visited = self.king_rows();
        let mut frontier = visited;
        let empty: Rows<N> = std::array::from_fn(|y| full_row::<N>() & !(self.attackers[y] | self.defenders[y]));

        for distance in 0..limit {
            if (0..N).any(|y| frontier[y] & terrain.king_victory[y] != 0) {
                return Some(distance);
            }
            let mut reached: Rows<N> = std::array::from_fn(|y| fill_row(frontier[y], empty[y]));
            let mut slide = 0;
            for y in 0..N {
                slide = (slide | frontier[y]) & empty[y];
                reached[y] |= slide;
            }
            slide = 0;
            for y in (0..N).rev() {
                slide = (slide | frontier[y]) & empty[y];
                reached[y] |= slide;
            }

            for y in 0..N {
                frontier[y] = reached[y] & !visited[y] & !terrain.forbidden_for_king[y];
                visited[y] |= frontier[y];
            }
            if frontier == [0; N] {
                return None;
            }
        }
        Some(limit)
    }

    /// Return true if attackers separate all defenders from the edge of the board.
    ///
    /// Equivalent to [BoardWithRules::is_encircled], but faster.
    pub fn is_encircled(&self) -> bool {
        let start: Rows<N> = std::array::from_fn(edge_row::<N>);
        let outside = self.walk_around_attackers(start);
        let king = self.king_rows();
        (0..N).all(|y| outside[y] & (self.defenders[y] | king[y]) == 0)
    }

    /// Cells connected to the king by any path without attackers.
    fn king_space(&self) -> Rows<N> {
        self.walk_around_attackers(self.king_rows())
    }

    fn king_rows(&self) -> Rows<N> {
        let mut rows = [0; N];
        if let Some(king) = self.king {
            rows[king.y()] = 1 << king.x();
        }
        rows
    }

    /// Cells connected to any of the given cells by paths without attackers.
    fn walk_around_attackers(&self, start: Rows<N>) -> Rows<N> {
        let open: Rows<N> = std::array::from_fn(|y| full_row::<N>() & !self.attackers[y]);
        let mut region: Rows<N> = std::array::from_fn(|y| start[y] & open[y]);
        loop {
            let before = region;
            for y in 0..N {
                let below = if y > 0 { region[y - 1] } else { 0 };
                region[y] = fill_row(region[y] | (below & open[y]), open[y]);
            }
            for y in (0..N - 1).rev() {
                region[y] = fill_row(region[y] | (region[y + 1] & open[y]), open[y]);
            }
            if region == before {
                return region;
            }
        }
    }
}

fn rows_where<const N: usize>(predicate: impl Fn(Coord<N>) -> bool) -> Rows<N> {
    let mut rows = [0; N];
    for pos in Coord::<N>::all().filter(|&pos| predicate(pos)) {
        rows[pos.y()] |= 1 << pos.x();
    }
    rows
}

fn full_row<const N: usize>() -> u32 {
    (1 << N) - 1
}

/// Cells of the row that are in the edge of the board.
fn edge_row<const N: usize>(y: usize) -> u32 {
    if y == 0 || y == N - 1 {
        full_row::<N>()
    } else {
        1 | 1 << (N - 1)
    }
}

/// Extend the cells of `start` to both sides while they are in `open`.
#[inline]
fn fill_row(start: u32, open: u32) -> u32 {
    let (mut left, mut right) = (start, start);
    let (mut open_left, mut open_right) = (open, open);
    // Each step doubles the distance
    for shift in [1, 2, 4, 8, 16] {
        left |= open_left & (left << shift);
        open_left &= open_left << shift;
        right |= open_right & (right >> shift);
        open_right &= open_right >> shift;
    }
    left | right
}

impl<const N: usize> Heuristic<TaflBoard<N>> for TaflHeuristic {
    type V = i32;

    fn value(&self, board: &TaflBoard<N>, length: u32) -> Self::V {
        if board.is_done() {
            // return near-max values for wins/draws/losses
            SolverHeuristic.value(board, length).to_i32()
        } else {
            self.attackers_score(board, &Terrain::new(board)) * board.next_player().sign::<i32>(Player::A)
        }
    }

    fn merge(old: Self::V, new: Self::V) -> (Self::V, Ordering) {
        (max(old, new), new.cmp(&old))
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::games::hnefatafl::{brandubh, copenhagen};
    use crate::util::board_gen::random_board_with_moves;
    use crate::util::tiny::consistent_rng;

    fn distance(rows: [&str; 7]) -> Option<usize> {
        let board = brandubh().with_position(&rows.join("\n"), Player::A);
        Layout::new(&board).king_distance(&Terrain::new(&board), 4)
    }

    #[test]
    fn king_distance_to_corner() {
        let mut rows = ["       "; 7];
        rows[0] = "  K    ";
        assert_eq!(distance(rows), Some(1));
        rows[0] = " *K*   ";
        assert_eq!(distance(rows), Some(2), "goes to the opposite side");
        rows[1] = "  *    ";
        assert_eq!(distance(rows), None);
    }

    #[test]
    fn fill_stops_at_closed_cells() {
        assert_eq!(fill_row(0b000_1000, 0b101_1110), 0b001_1110);
        assert_eq!(fill_row(1, u32::MAX), u32::MAX);
    }

    #[test]
    fn layout_agrees_with_rules() {
        let mut rng = consistent_rng();
        for n in 0..200 {
            let board = random_board_with_moves(&copenhagen(), n % 100, &mut rng);
            assert_eq!(Layout::new(&board).is_encircled(), board.is_encircled(), "{}", board);
        }
        let rows = [
            "       ", "  ***  ", " *  o* ", " * K * ", " *   * ", "  ***  ", "       ",
        ];
        let board = brandubh().with_position(&rows.join("\n"), Player::A);
        assert!(board.is_encircled() && Layout::new(&board).is_encircled());
    }
}
