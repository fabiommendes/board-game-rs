use std::convert::TryInto;
use std::str::FromStr;

use internal_iterator::InternalIterator;

use board_game::board::{Board, Outcome, PlayError, Player};
use board_game::games::hnefatafl::*;
use board_game::util::board_gen::random_board_with_moves;
use board_game::util::movement;
use board_game::util::tiny::consistent_rng;

use crate::board::board_test_main;

const ATTACKERS: Player = Player::A;
const DEFENDERS: Player = Player::B;

fn mv<const N: usize>(notation: &str) -> Move<N> {
    movement::Move::<Coord<N>>::from_str(notation)
        .unwrap()
        .try_into()
        .unwrap()
}

fn pos<const N: usize>(notation: &str) -> Coord<N> {
    mv::<N>(&format!("{0}-{0}", notation)).start()
}

/// Copenhagen board from its top rows. Missing rows are empty.
fn board(rows: [&str; 11], next_player: Player) -> TaflBoard<11> {
    copenhagen().with_position(&rows.join("\n"), next_player)
}

fn play(board: &TaflBoard<11>, moves: &[&str]) -> TaflBoard<11> {
    let mut board = board.clone();
    for notation in moves {
        board
            .play(mv(notation))
            .unwrap_or_else(|err| panic!("{} failed with {:?}\n{}", notation, err, board));
    }
    board
}

#[test]
fn initial_position() {
    let board = copenhagen();
    let count = |piece| board.pieces().items().filter(|(_, p)| *p == Some(piece)).count();
    assert_eq!(count(Piece::Attacker), 24);
    assert_eq!(count(Piece::Defender), 12);
    assert_eq!(board.get_king(), Some(pos("F6")));
    for notation in ["F2", "F10", "B6", "J6"] {
        assert_eq!(board.pieces()[pos(notation)], Some(Piece::Attacker), "{}", notation);
    }
    assert_eq!(board.next_player(), ATTACKERS);
    assert_eq!(board.outcome(), None);
}

#[test]
fn generic_board_tests() {
    board_test_main(&copenhagen());
    board_test_main(&brandubh());

    let mut rng = consistent_rng();
    for moves in [1, 10, 40] {
        board_test_main(&random_board_with_moves(&brandubh(), moves, &mut rng));
    }
}

/// Each variant must have a valid description
#[test]
fn can_play_all_variants() {
    fn check<const N: usize>(board: TaflBoard<N>) {
        assert_eq!(board.outcome(), None, "{}", board);
        let center = board.coord(N / 2, N / 2);
        assert_eq!(board.get_king(), Some(center), "{}", board);
        for row in 0..N {
            let is_mirrored = (0..N).all(|x| board.pieces()[(x, row)] == board.pieces()[(x, N - 1 - row)]);
            assert!(is_mirrored, "{}", board);
        }
        random_board_with_moves(&board, 5, &mut consistent_rng());
    }
    check(brandubh());
    check(tablut());
    check(copenhagen());
    check(line());
    check(tawlbwrdd());
    check(lewiss());
    check(parlett());
    check(damien_walker());
    check(alea_evangelii());
}

#[test]
fn available_moves_are_complete() {
    let mut rng = consistent_rng();
    for n in [0, 5, 20] {
        let board = random_board_with_moves(&brandubh(), n, &mut rng);
        let generated: Vec<_> = board.available_moves().unwrap().collect();
        for start in Coord::<7>::all() {
            for end in Coord::<7>::all() {
                if let Some(mv) = Move::try_new(start, end) {
                    let is_available = board.is_available_move(mv).unwrap();
                    assert_eq!(is_available, generated.contains(&mv), "{}\n{}", mv, board);
                }
            }
        }
    }
}

#[test]
fn rejects_invalid_moves() {
    let mut board = copenhagen();
    for notation in [
        "F4-F3", // piece of the other player
        "B2-B3", // empty cell
        "D1-D1", // does not move
        "D1-G1", // blocked by other pieces
        "D1-A1", // fort
    ] {
        assert_eq!(
            board.play(mv(notation)),
            Err(PlayError::UnavailableMove),
            "{}",
            notation
        );
    }
    assert_eq!(board, copenhagen());
}

#[test]
fn pieces_pass_over_the_castle_but_only_the_king_stops_there() {
    let rows = [
        "           ",
        "           ",
        "           ",
        "           ",
        "           ",
        "o   K     *",
        "           ",
        "           ",
        "           ",
        "           ",
        "           ",
    ];
    let start = board(rows, ATTACKERS);
    assert_eq!(start.is_available_move(mv("K6-F6")), Ok(false));
    assert_eq!(start.is_available_move(mv("K6-G6")), Ok(true));

    let start = board(rows, DEFENDERS);
    assert_eq!(start.is_available_move(mv("E6-F6")), Ok(true));
    assert_eq!(start.is_available_move(mv("E6-J6")), Ok(true));
}

#[test]
fn captures_between_two_pieces_only_when_moving() {
    let rows = [
        "           ",
        "           ",
        "    K      ",
        "           ",
        "           ",
        "           ",
        "           ",
        "           ",
        "  *o   *   ",
        "    o      ",
        "           ",
    ];
    let after = play(&board(rows, ATTACKERS), &["H3-E3"]);
    assert_eq!(after.pieces()[pos("D3")], None);
    assert_eq!(after.pieces()[pos("E2")], Some(Piece::Defender));

    // It is safe to move to a position between two enemies
    let rows = [
        "           ",
        "           ",
        "    K      ",
        "           ",
        "           ",
        "           ",
        "           ",
        "           ",
        "  * *      ",
        "           ",
        "   o       ",
    ];
    let after = play(&board(rows, DEFENDERS), &["D1-D3"]);
    assert_eq!(after.pieces()[pos("D3")], Some(Piece::Defender));
}

/// Forts replace one of the pieces in a capture. Test all of them, since each corner is an edge case.
#[test]
fn captures_against_forts() {
    let rows = [
        " o       o ",
        "o  *   *  o",
        "           ",
        "*    K    *",
        "           ",
        "           ",
        "           ",
        "*         *",
        "           ",
        "o  *   *  o",
        " o       o ",
    ];
    let start = board(rows, ATTACKERS);
    for (notation, captured) in [
        ("D10-D11", None),
        ("A8-A9", Some("A10")),
        ("K8-K9", Some("K10")),
        ("A4-A3", Some("A2")),
        ("K4-K3", Some("K2")),
    ] {
        let after = play(&start, &[notation]);
        if let Some(captured) = captured {
            assert_eq!(after.pieces()[pos(captured)], None, "{}", notation);
        }
    }
}

/// The empty castle captures both sides, but it protects the defenders while the king is there.
#[test]
fn captures_against_the_castle() {
    let empty_castle = [
        "           ",
        "  K        ",
        "           ",
        "           ",
        "     o     ",
        "           ",
        "           ",
        "           ",
        "           ",
        "           ",
        "     *     ",
    ];
    let mut rows = empty_castle;
    rows[3] = "*          ";
    let after = play(&board(rows, ATTACKERS), &["A8-F8"]);
    assert_eq!(after.pieces()[pos("F7")], None);

    rows[1] = "           ";
    rows[5] = "     K     ";
    let after = play(&board(rows, ATTACKERS), &["A8-F8"]);
    assert_eq!(after.pieces()[pos("F7")], Some(Piece::Defender));
}

#[test]
fn king_helps_to_capture() {
    let rows = [
        "           ",
        "           ",
        "           ",
        "           ",
        "           ",
        "           ",
        "           ",
        "  o*     K ",
        "           ",
        "       *   ",
        "           ",
    ];
    let after = play(&board(rows, DEFENDERS), &["J4-E4"]);
    assert_eq!(after.pieces()[pos("D4")], None);
}

#[test]
fn king_is_captured_by_four_attackers() {
    let rows = [
        "           ",
        "           ",
        "  *        ",
        " *K       *",
        "           ",
        "           ",
        "  *        ",
        "           ",
        "           ",
        "           ",
        " o         ",
    ];
    let start = board(rows, ATTACKERS);

    let after_three = play(&start, &["C5-C7"]);
    assert_eq!(after_three.outcome(), None, "three attackers are not enough");

    let after_four = play(&after_three, &["B1-C1", "K8-D8"]);
    assert_eq!(after_four.outcome(), Some(Outcome::WonBy(ATTACKERS)));
    assert_eq!(after_four.get_king(), None);
    assert_eq!(after_four.clone().play(mv("C1-C2")), Err(PlayError::BoardDone));
}

#[test]
fn king_beside_castle_is_captured_by_three_attackers() {
    let rows = [
        "           ",
        "           ",
        "     *     ",
        "    *K    *",
        "           ",
        "           ",
        "           ",
        "           ",
        "           ",
        "           ",
        "o          ",
    ];
    // Same shape, but one cell away from the castle
    let after = play(&board(rows, ATTACKERS), &["K8-G8"]);
    assert_eq!(after.outcome(), None);

    let rows = [
        "           ",
        "           ",
        "           ",
        "     *     ",
        "    *K    *",
        "           ",
        "           ",
        "           ",
        "           ",
        "           ",
        "o          ",
    ];
    let after = play(&board(rows, ATTACKERS), &["K7-G7"]);
    assert_eq!(after.outcome(), Some(Outcome::WonBy(ATTACKERS)));
}

#[test]
fn king_is_safe_at_the_edge() {
    let rows = [
        "   *K     *",
        "    *      ",
        "           ",
        "           ",
        "           ",
        "           ",
        "           ",
        "           ",
        "           ",
        "o          ",
        "           ",
    ];
    let after = play(&board(rows, ATTACKERS), &["K11-F11"]);
    assert_eq!(after.get_king(), Some(pos("E11")));
}

/// Other variants use the king capture with two attackers.
#[test]
fn custodial_capture_of_the_king() {
    let position = [
        "       ", //
        " K *   ", "       ", "*      ", "       ", "       ", "     o ",
    ];
    let mut board = brandubh().with_position(&position.join("\n"), ATTACKERS);
    for notation in ["A4-A6", "F1-F2", "D6-C6"] {
        board.play(mv(notation)).unwrap();
    }
    assert_eq!(board.outcome(), Some(Outcome::WonBy(ATTACKERS)));
}

#[test]
fn king_wins_at_the_corner_but_not_at_the_edge() {
    let rows = [
        "           ",
        "   K       ",
        "           ",
        "           ",
        "           ",
        "           ",
        "           ",
        "           ",
        "           ",
        "           ",
        "      *    ",
    ];
    let at_edge = play(&board(rows, DEFENDERS), &["D10-D11"]);
    assert_eq!(at_edge.outcome(), None);

    let at_corner = play(&at_edge, &["G1-G2", "D11-A11"]);
    assert_eq!(at_corner.outcome(), Some(Outcome::WonBy(DEFENDERS)));
}

#[test]
fn shieldwall_captures_the_row_except_the_king() {
    let rows = [
        "           ",
        "           ",
        "           ",
        "           ",
        "           ",
        "    o      ",
        "           ",
        "           ",
        "           ",
        "   ***     ",
        "  *oKo    *",
    ];
    let after = play(&board(rows, ATTACKERS), &["K1-G1"]);
    assert_eq!(after.pieces()[pos("D1")], None);
    assert_eq!(after.pieces()[pos("E1")], Some(Piece::King));
    assert_eq!(after.pieces()[pos("F1")], None);

    // It is not closed if one of the pieces has no enemy in front of it
    let mut rows = rows;
    rows[9] = "   * *     ";
    let after = play(&board(rows, ATTACKERS), &["K1-G1"]);
    assert_eq!(after.pieces()[pos("D1")], Some(Piece::Defender));
}

#[test]
fn shieldwall_against_fort() {
    let rows = [
        "           ",
        "o*         ",
        "o*         ",
        "           ",
        "*    K     ",
        "           ",
        "           ",
        "           ",
        "           ",
        "           ",
        "           ",
    ];
    let after = play(&board(rows, ATTACKERS), &["A7-A8"]);
    assert_eq!(after.pieces()[pos("A9")], None);
    assert_eq!(after.pieces()[pos("A10")], None);
}

#[test]
fn attackers_win_after_encircling_all_defenders() {
    let closed = [
        "           ",
        "           ",
        "    ***    ",
        "   *   *   ",
        "  *  o  *  ",
        "  *  K  *  ",
        "  *     *  ",
        "   *   *   ",
        "    **     ",
        "           ",
        "      *    ",
    ];
    let start = board(closed, ATTACKERS);
    assert_eq!(start.outcome(), None);
    assert_eq!(play(&start, &["G1-G3"]).outcome(), Some(Outcome::WonBy(ATTACKERS)));

    // A single defender outside is enough to avoid the defeat
    let mut rows = closed;
    rows[0] = "     o     ";
    assert_eq!(play(&board(rows, ATTACKERS), &["G1-G3"]).outcome(), None);
}

/// Outcome of a Copenhagen game with the king in the bottom rows, and an attacker far from it.
fn outcome_of_fort(bottom: &[&str]) -> Option<Outcome> {
    let mut rows = ["           "; 11];
    rows[0] = "     *     ";
    rows[11 - bottom.len()..].copy_from_slice(bottom);
    board(rows, ATTACKERS).outcome()
}

#[test]
fn king_wins_in_exit_fort() {
    let win = Some(Outcome::WonBy(DEFENDERS));
    assert_eq!(
        outcome_of_fort(&["    o      ", "   o Ko    "]),
        None,
        "the wall has a gap"
    );
    assert_eq!(outcome_of_fort(&["    oo     ", "   o Ko    "]), win);
    assert_eq!(
        outcome_of_fort(&["    **     ", "   *oo*    ", "  *o Ko*   "]),
        win,
        "besieged"
    );
    assert_eq!(outcome_of_fort(&["    oo     ", "   o  o    ", "   o Ko    "]), win);
}

#[test]
fn exit_fort_must_be_unbreakable() {
    assert_eq!(
        outcome_of_fort(&["    o      ", "   oKo     "]),
        None,
        "king cannot move"
    );
    assert_eq!(
        outcome_of_fort(&["    ooo    ", "   o K*o   "]),
        None,
        "attacker inside"
    );
    assert_eq!(
        outcome_of_fort(&["     o     ", "    o o    ", "   oK  o   "]),
        None,
        "the top of the fort can be captured from the sides"
    );
    assert_eq!(
        outcome_of_fort(&["    ooo    ", "    o o    ", "   oK  o   "]),
        Some(Outcome::WonBy(DEFENDERS)),
        "defenders protect the top from both sides"
    );
}

#[test]
fn king_closes_the_exit_fort() {
    let mut rows = ["           "; 11];
    rows[0] = "     *     ";
    rows[8] = "     K     ";
    rows[9] = "    o o    ";
    rows[10] = "   o   o   ";
    let open = board(rows, DEFENDERS);
    assert_eq!(open.outcome(), None);
    assert_eq!(play(&open, &["F3-F1"]).outcome(), None);

    rows[8] = "     o     ";
    rows[9] = "    oKo    ";
    rows[10] = "   o   o   ";
    let next_to_edge = board(rows, DEFENDERS);
    assert_eq!(next_to_edge.outcome(), None);
    rows[8] = "    ooo    ";
    let next_to_edge = board(rows, DEFENDERS);
    assert_eq!(next_to_edge.outcome(), None, "the king must touch the edge");
    assert_eq!(
        play(&next_to_edge, &["F2-F1"]).outcome(),
        Some(Outcome::WonBy(DEFENDERS))
    );
}

#[test]
fn defenders_lose_after_third_repetition() {
    let cycle = ["D1-D2", "F4-G4", "D2-D1", "G4-F4"];
    let second = play(&copenhagen(), &cycle);
    assert_eq!(second.repetitions(), 2);
    assert_eq!(second.outcome(), None);

    let third = play(&second, &cycle);
    assert_eq!(third.repetitions(), 3);
    assert_eq!(third.outcome(), Some(Outcome::WonBy(ATTACKERS)));
}

#[test]
fn player_without_moves_loses() {
    let rows = [
        "           ",
        "           ",
        "           ",
        "           ",
        "           ",
        "           ",
        "           ",
        "    K      ",
        "           ",
        " o         ",
        "  *o       ",
    ];
    // The only attacker is stuck after the king goes to C2
    let mut rows = rows;
    rows[7] = "  K        ";
    let after = play(&board(rows, DEFENDERS), &["C4-C2"]);
    assert_eq!(after.outcome(), None, "can still move to B1\n{}", after);

    rows[10] = " o*o       ";
    rows[9] = "           ";
    let after = play(&board(rows, DEFENDERS), &["C4-C2"]);
    assert_eq!(after.outcome(), Some(Outcome::WonBy(DEFENDERS)), "{}", after);
}

#[test]
fn undo_restores_the_board() {
    let mut rng = consistent_rng();
    for n in [0, 10, 30, 60] {
        let start = random_board_with_moves(&copenhagen(), n, &mut rng);
        let mut board = start.clone();
        start.available_moves().unwrap().for_each(|mv| {
            let undo = board.make_move(mv);
            board.undo_move(undo);
            assert_eq!(board, start, "after {}", mv);
        });
    }
}
