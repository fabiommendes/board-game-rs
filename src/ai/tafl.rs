//! Alpha-beta bot specialized in the Tafl family of games, with a few difficulty levels.
use std::fmt::{Debug, Formatter};
use std::str::FromStr;

use internal_iterator::InternalIterator;
use rand::seq::SliceRandom;
use rand::Rng;

use crate::ai::Bot;
use crate::board::{Board, BoardDone, Outcome, Player};
use crate::games::hnefatafl::{BoardWithPieces, BoardWithRules, Coord, Move, Piece, TaflBoard, UndoMove};
use crate::heuristic::hnefatafl::{Layout, TaflHeuristic, Terrain};
use crate::util::direction::{Directional, Orthogonal};

/// Score of a victory in the current position. Subtract the number of moves to prefer faster wins.
const WIN: i32 = 1_000_000;
/// Scores with greater magnitude are forced wins or losses.
const FORCED: i32 = WIN - 1_000;
/// Penalty of a repeated position for the player that loses if it repeats again.
const REPETITION: i32 = 2_000;
const INFINITY: i32 = i32::MAX;

/// Size of the largest supported board.
const MAX_CELLS: usize = 19 * 19;
const TABLE_SIZE: usize = 1 << 16;
const MAX_PLY: usize = 64;

/// Difficulty of the bot.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Level {
    Easy,
    Medium,
    Hard,
    Expert,
}

impl Level {
    pub const ALL: [Level; 4] = [Level::Easy, Level::Medium, Level::Hard, Level::Expert];

    pub fn config(self) -> SearchConfig {
        let (max_depth, max_nodes, noise) = match self {
            Level::Easy => (1, 10_000, 300),
            Level::Medium => (2, 20_000, 60),
            Level::Hard => (3, 60_000, 10),
            Level::Expert => (12, 100_000, 4),
        };
        SearchConfig {
            max_depth,
            max_nodes,
            noise,
        }
    }
}

impl FromStr for Level {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_ascii_lowercase().as_str() {
            "easy" => Ok(Level::Easy),
            "medium" => Ok(Level::Medium),
            "hard" => Ok(Level::Hard),
            "expert" => Ok(Level::Expert),
            _ => Err(format!("invalid level: {:?}", s)),
        }
    }
}

/// Limits that control the strength of the bot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SearchConfig {
    pub max_depth: u32,
    /// Stop after visiting this number of positions. Unlike a time limit, it has the same strength
    /// in all devices. The first level of the search always runs to the end.
    pub max_nodes: u64,
    /// Add a random value between `-noise` and `noise` to the score of each position. One defender
    /// is worth 200.
    pub noise: i32,
}

/// Result of the search.
#[derive(Debug, Clone, Copy)]
pub struct SearchResult<const N: usize> {
    pub best_move: Move<N>,
    /// Score from the point of view of the next player.
    pub score: i32,
    /// Depth of the last complete iteration.
    pub depth: u32,
    pub nodes: u64,
}

impl<const N: usize> SearchResult<N> {
    /// Return true if next player wins no matter what the other player does.
    pub fn is_forced_win(&self) -> bool {
        self.score > FORCED
    }
}

pub struct TaflBot<R: Rng> {
    config: SearchConfig,
    heuristic: TaflHeuristic,
    rng: R,
}

impl<R: Rng> Debug for TaflBot<R> {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "TaflBot {{ {:?} }}", self.config)
    }
}

impl<R: Rng> TaflBot<R> {
    pub fn new(level: Level, rng: R) -> Self {
        Self::with_config(level.config(), TaflHeuristic::default(), rng)
    }

    pub fn with_config(config: SearchConfig, heuristic: TaflHeuristic, rng: R) -> Self {
        assert!(config.max_depth > 0, "requires depth>0 to find the best move");
        TaflBot { config, heuristic, rng }
    }

    pub fn search<const N: usize>(&mut self, board: &TaflBoard<N>) -> Result<SearchResult<N>, BoardDone> {
        board.check_done()?;
        Ok(Search::new(board, self).run(&mut self.rng))
    }
}

impl<const N: usize, R: Rng> Bot<TaflBoard<N>> for TaflBot<R> {
    fn select_move(&mut self, board: &TaflBoard<N>) -> Result<Move<N>, BoardDone> {
        Ok(self.search(board)?.best_move)
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Bound {
    Exact,
    Lower,
    Upper,
}

#[derive(Clone, Copy)]
struct Entry<const N: usize> {
    key: u64,
    best_move: Move<N>,
    score: i32,
    depth: u32,
    bound: Bound,
}

/// State of a single search.
struct Search<const N: usize> {
    board: TaflBoard<N>,
    config: SearchConfig,
    heuristic: TaflHeuristic,
    terrain: Terrain<N>,
    seed: u64,
    nodes: u64,
    is_stopped: bool,
    /// Positions before the current one. Starts with the positions that were played in the game.
    path: Vec<u64>,
    table: Vec<Option<Entry<N>>>,
    killers: [[Option<Move<N>>; 2]; MAX_PLY],
    /// Number of cutoffs caused by a move from one position to another.
    history: Vec<u32>,
    keys: Vec<[u64; 3]>,
}

impl<const N: usize> Search<N> {
    fn new<R: Rng>(board: &TaflBoard<N>, bot: &mut TaflBot<R>) -> Self {
        assert!(N * N <= MAX_CELLS);
        let mut search = Search {
            board: board.clone(),
            config: bot.config,
            heuristic: bot.heuristic.clone(),
            terrain: Terrain::new(board),
            seed: bot.rng.gen(),
            nodes: 0,
            is_stopped: false,
            path: vec![],
            table: vec![None; TABLE_SIZE],
            killers: [[None; 2]; MAX_PLY],
            history: vec![0; (N * N) * (N * N)],
            keys: (0..N * N)
                .map(|i| [0, 1, 2].map(|piece| mix(3 * i as u64 + piece + 1)))
                .collect(),
        };
        search.path = search.past_positions(board);
        search
    }

    /// Hash of all previous positions since the last capture.
    fn past_positions(&self, board: &TaflBoard<N>) -> Vec<u64> {
        let mut hash = self.hash(board);
        let mut player = board.next_player();
        let mut pieces = board.pieces().clone();
        let mut past = vec![];
        for mv in board.moves_since_capture().iter().rev() {
            let piece = pieces[mv.end()].take().expect("invalid history");
            pieces[mv.start()] = Some(piece);
            hash ^= self.key(mv.end(), piece) ^ self.key(mv.start(), piece) ^ PLAYER_KEY;
            player = player.other();
            past.push(hash);
        }
        past.reverse();
        past
    }

    fn key(&self, pos: Coord<N>, piece: Piece) -> u64 {
        self.keys[pos.index()][piece as usize]
    }

    fn hash(&self, board: &TaflBoard<N>) -> u64 {
        let start = match board.next_player() {
            Player::A => 0,
            Player::B => PLAYER_KEY,
        };
        board
            .pieces()
            .items()
            .filter_map(|(pos, piece)| piece.map(|piece| self.key(pos, piece)))
            .fold(start, |acc, key| acc ^ key)
    }

    /// Iterative deepening: each iteration improves the order of the moves in the next one.
    fn run<R: Rng>(&mut self, rng: &mut R) -> SearchResult<N> {
        let mut moves: Vec<Move<N>> = self.board.available_moves().unwrap().collect();
        // Choose a random move if many of them have the same score
        moves.shuffle(rng);
        let hash = self.hash(&self.board);

        let mut result = SearchResult {
            best_move: moves[0],
            score: 0,
            depth: 0,
            nodes: 0,
        };
        if moves.len() == 1 {
            return result;
        }
        for depth in 1..=self.config.max_depth.min(MAX_PLY as u32 - 1) {
            let mut alpha = -INFINITY;
            let mut best = None;
            for (i, &mv) in moves.iter().enumerate() {
                let score = self.search_move(mv, hash, alpha, INFINITY, depth, 0, i);
                if self.is_stopped {
                    break;
                }
                if best.is_none() || score > alpha {
                    alpha = score;
                    best = Some(i);
                }
            }
            // The best move of the last iteration comes first, so partial results are also useful
            if let Some(i) = best {
                result.best_move = moves[i];
                result.score = alpha;
                moves[..=i].rotate_right(1);
            }
            result.nodes = self.nodes;
            if self.is_stopped {
                break;
            }
            result.depth = depth;
            if alpha.abs() > FORCED {
                break;
            }
        }
        result
    }

    /// Score of playing the move from the point of view of the current player.
    ///
    /// `index` is the order of the move. Moves in the end of the list are unlikely to be good and
    /// start with a faster and less precise search.
    fn search_move(
        &mut self,
        mv: Move<N>,
        hash: u64,
        alpha: i32,
        beta: i32,
        depth: u32,
        ply: usize,
        index: usize,
    ) -> i32 {
        let player = self.board.next_player();
        let piece = self.board.pieces()[mv.start()].unwrap();
        let undo = self.board.make_move(mv);
        let child = undo
            .captured()
            .iter()
            .fold(hash, |acc, &(pos, piece)| acc ^ self.key(pos, piece))
            ^ self.key(mv.start(), piece)
            ^ self.key(mv.end(), piece)
            ^ PLAYER_KEY;

        self.path.push(hash);
        let score = match self.score_after_move(player, piece, mv, &undo, child, ply) {
            Some(score) => score,
            None => {
                let mut next = |alpha: i32, beta: i32, depth| -self.negamax(child, -beta, -alpha, depth, ply + 1);
                if index == 0 {
                    next(alpha, beta, depth - 1)
                } else {
                    let is_quiet = undo.captured().is_empty();
                    let reduction =
                        (is_quiet && depth >= 3 && index >= 6) as u32 + (is_quiet && depth >= 4 && index >= 24) as u32;
                    let mut score = next(alpha, alpha + 1, depth - 1 - reduction);
                    if score > alpha && reduction > 0 {
                        score = next(alpha, alpha + 1, depth - 1);
                    }
                    if score > alpha && score < beta {
                        score = next(alpha, beta, depth - 1);
                    }
                    score
                }
            }
        };
        self.path.pop();
        self.board.undo_move(undo);
        score
    }

    /// Check if the last move ended the game or repeated a position.
    fn score_after_move(
        &self,
        player: Player,
        piece: Piece,
        mv: Move<N>,
        undo: &UndoMove<N>,
        hash: u64,
        ply: usize,
    ) -> Option<i32> {
        let win = WIN - ply as i32 - 1;
        match player {
            Player::A if undo.captured().iter().any(|(_, piece)| piece.is_king()) => return Some(win),
            Player::B if piece.is_king() && self.board.is_king_victory(mv.end()) => return Some(win),
            Player::B if self.board.is_exit_fort_victory() => return Some(win),
            _ => (),
        }
        // Only positions with the same player can be equal
        let repetitions = self
            .path
            .iter()
            .rev()
            .skip(1)
            .step_by(2)
            .filter(|&&past| past == hash)
            .count();
        if repetitions > 0 {
            let value = if repetitions > 1 { win } else { REPETITION };
            return Some(match self.board.rules().repetition {
                Outcome::Draw => 0,
                Outcome::WonBy(winner) => value * winner.sign::<i32>(player),
            });
        }
        None
    }

    /// Score of the current position from the point of view of the next player.
    fn negamax(&mut self, hash: u64, mut alpha: i32, beta: i32, depth: u32, ply: usize) -> i32 {
        self.nodes += 1;
        if self.nodes >= self.config.max_nodes && (depth > 0 || ply > 1) {
            self.is_stopped = true;
        }
        if self.is_stopped {
            return 0;
        }

        let win = WIN - ply as i32 - 1;
        let player = self.board.next_player();
        let king = self.board.get_king().unwrap();
        if self.can_win_now(player, king) {
            return win;
        }
        // Only attackers complete the encirclement, unless a defender steps inside of it. Finding the
        // second case one move later makes no difference.
        if player == Player::B && self.board.rules().encirclement && Layout::new(&self.board).is_encircled() {
            return ply as i32 - WIN;
        }
        if depth == 0 || ply >= MAX_PLY - 1 {
            return self.evaluate(hash);
        }

        let slot = hash as usize % TABLE_SIZE;
        let entry = self.table[slot].filter(|entry| entry.key == hash);
        if let Some(entry) = entry {
            // Forced results depend on the distance to the root, so they are not reused
            if entry.depth >= depth && entry.score.abs() < FORCED {
                match entry.bound {
                    Bound::Exact => return entry.score,
                    Bound::Lower if entry.score >= beta => return entry.score,
                    Bound::Upper if entry.score <= alpha => return entry.score,
                    _ => (),
                }
            }
        }

        let moves = self.ordered_moves(entry.map(|entry| entry.best_move), ply);
        if moves.is_empty() {
            return -(WIN - ply as i32);
        }

        let start_alpha = alpha;
        let mut best = (-INFINITY, moves[0]);
        for (i, &mv) in moves.iter().enumerate() {
            let score = self.search_move(mv, hash, alpha, beta, depth, ply, i);
            if self.is_stopped {
                return 0;
            }
            if score > best.0 {
                best = (score, mv);
            }
            alpha = alpha.max(score);
            if alpha >= beta {
                self.history[mv.start().index() * N * N + mv.end().index()] += depth * depth;
                let killers = &mut self.killers[ply];
                if killers[0] != Some(mv) {
                    *killers = [Some(mv), killers[0]];
                }
                break;
            }
        }

        let (score, best_move) = best;
        self.table[slot] = Some(Entry {
            key: hash,
            best_move,
            score,
            depth,
            bound: match score {
                _ if score >= beta => Bound::Lower,
                _ if score <= start_alpha => Bound::Upper,
                _ => Bound::Exact,
            },
        });
        score
    }

    /// Heuristic value of the position with noise. The noise is always the same for each position.
    fn evaluate(&self, hash: u64) -> i32 {
        let noise = self.config.noise;
        let offset = match noise {
            0 => 0,
            _ => (mix(hash ^ self.seed) % (2 * noise as u64 + 1)) as i32 - noise,
        };
        let score = self.heuristic.attackers_score(&self.board, &self.terrain) + offset;
        score * self.board.next_player().sign::<i32>(Player::A)
    }

    /// Detect if player captures the king or escapes in the next move.
    fn can_win_now(&self, player: Player, king: Coord<N>) -> bool {
        match player {
            Player::A => Orthogonal::clockwise().any(|dir| {
                let Some(cell) = dir.translate(king, 1) else {
                    return false;
                };
                if self.board.pieces()[cell].is_some() || self.board.is_forbidden_for_pieces(cell) {
                    return false;
                }
                self.board.is_king_captured(king, dir.reverse()) && self.is_reached_by_attacker(cell)
            }),
            Player::B => Layout::new(&self.board).king_distance(&self.terrain, 2) == Some(1),
        }
    }

    fn is_reached_by_attacker(&self, cell: Coord<N>) -> bool {
        Orthogonal::clockwise().any(|dir| {
            (1..N)
                .map_while(|steps| dir.translate(cell, steps))
                .find_map(|pos| self.board.pieces()[pos])
                == Some(Piece::Attacker)
        })
    }

    /// All moves, starting from the ones that are more likely to be good.
    fn ordered_moves(&self, table_move: Option<Move<N>>, ply: usize) -> Vec<Move<N>> {
        let player = self.board.next_player();
        let mut moves = vec![];
        self.board.available_moves_for_player(player).for_each(|mv| {
            let score = if Some(mv) == table_move {
                u32::MAX
            } else if self.is_capture(mv, player) {
                u32::MAX - 1
            } else if self.killers[ply].contains(&Some(mv)) {
                u32::MAX - 2
            } else {
                self.history[mv.start().index() * N * N + mv.end().index()]
            };
            moves.push((score, mv));
        });
        moves.sort_by_key(|&(score, _)| std::cmp::Reverse(score));
        moves.into_iter().map(|(_, mv)| mv).collect()
    }

    /// Detect captures of a single piece. It does not consider the king and shieldwalls.
    fn is_capture(&self, mv: Move<N>, player: Player) -> bool {
        Orthogonal::clockwise().any(|dir| {
            let enemy = dir.translate(mv.end(), 1);
            enemy.map_or(false, |pos| {
                self.board.pieces()[pos].map_or(false, |piece| piece.side() != player && !piece.is_king())
            }) && dir.translate(mv.end(), 2).map_or(false, |support| {
                support != mv.start() && self.board.supports_capture(support, player)
            })
        })
    }
}

const PLAYER_KEY: u64 = 0x9e37_79b9_7f4a_7c15;

/// The finalizer of the splitmix64 random number generator.
fn mix(value: u64) -> u64 {
    let value = value.wrapping_mul(0x9e37_79b9_7f4a_7c15);
    let value = (value ^ (value >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    let value = (value ^ (value >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    value ^ (value >> 31)
}
