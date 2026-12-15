//! Replay real games to check the rules. See `tests/data/README.md`.
#![cfg(feature = "game_hnefatafl")]

use std::collections::BTreeSet;

use board_game::board::{Board, Outcome, Player};
use board_game::games::hnefatafl::{copenhagen, BoardWithPieces, Coord, Move, Piece, TaflBoard};

const GAMES: &str = include_str!("data/copenhagen.csv");

fn parse_coord(text: &str) -> Coord<11> {
    let x = text.as_bytes()[0] - b'a';
    let y: usize = text[1..].parse().unwrap();
    Coord::from_xy(x as usize, y - 1)
}

fn defenders_and_attackers(board: &TaflBoard<11>) -> BTreeSet<usize> {
    let is_soldier = |piece: Option<Piece>| piece.is_some_and(|piece| !piece.is_king());
    let pieces = board.pieces().items();
    pieces
        .filter(|&(_, piece)| is_soldier(piece))
        .map(|(pos, _)| pos.index())
        .collect()
}

/// Play `e5-e2xd2`, checking that it captures only the piece at d2.
fn play_and_check_captures(board: &mut TaflBoard<11>, notation: &str) {
    let mut parts = notation.split('x');
    let (start, end) = parts.next().unwrap().split_once('-').unwrap();
    let (start, end) = (parse_coord(start), parse_coord(end));
    let expected: BTreeSet<_> = parts.map(|pos| parse_coord(pos).index()).collect();

    let mut before = defenders_and_attackers(board);
    board.play(Move::try_new(start, end).unwrap()).unwrap();
    before.remove(&start.index());
    let captured: BTreeSet<_> = before.difference(&defenders_and_attackers(board)).copied().collect();
    assert_eq!(captured, expected);
}

#[test]
fn real_copenhagen_games() {
    let mut finished = [0, 0];
    let mut repetitions = 0;

    for (index, line) in GAMES.lines().enumerate() {
        let (moves, rest) = line.split_once(',').unwrap();
        let winner = match rest.rsplit(',').next().unwrap() {
            "Black" => Some(Player::A),
            "White" => Some(Player::B),
            _ => None,
        };
        // Games lost by time end with the word "timeout"
        let moves: Vec<_> = moves.split(' ').filter(|text| text.contains('-')).collect();

        let mut board = copenhagen();
        for (i, notation) in moves.iter().enumerate() {
            if board.is_done() {
                // Some of these games continued after the third repetition
                assert_eq!(board.repetitions(), 3, "line {}, move {}\n{}", index + 1, i + 1, board);
                break;
            }
            play_and_check_captures(&mut board, notation);
        }

        if board.repetitions() == 3 {
            repetitions += 1;
        } else if let Some(Outcome::WonBy(player)) = board.outcome() {
            assert_eq!(Some(player), winner, "line {}\n{}", index + 1, board);
            finished[player.index() as usize] += 1;
        }
    }

    // The other games ended because a player resigned or lost by time
    assert_eq!((finished, repetitions), ([89, 281], 11));
}
