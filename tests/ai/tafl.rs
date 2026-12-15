use board_game::ai::tafl::{Level, TaflBot};
use board_game::ai::Bot;
use board_game::board::{Board, BoardDone, Outcome, Player};
use board_game::games::hnefatafl::{brandubh, copenhagen, tablut, TaflBoard};
use board_game::util::board_gen::random_board_with_moves;
use board_game::util::tiny::consistent_rng;

fn best_move(board: &TaflBoard<11>, level: Level) -> String {
    let mv = TaflBot::new(level, consistent_rng()).select_move(board).unwrap();
    assert_eq!(board.is_available_move(mv), Ok(true));
    mv.to_string()
}

#[test]
fn king_escapes_when_possible() {
    let mut rows = ["           "; 11];
    rows[0] = "   K   *   ";
    rows[5] = "  *   *  o ";
    let board = copenhagen().with_position(&rows.join("\n"), Player::B);
    for level in Level::ALL {
        assert_eq!(best_move(&board, level), "D11-A11", "{:?}", level);
    }
}

#[test]
fn king_wins_with_an_exit_fort_when_possible() {
    // Attackers block both ways to the corners
    let mut rows = ["           "; 11];
    rows[0] = "     *     ";
    rows[7] = "    ***    ";
    rows[8] = "   *ooo*   ";
    rows[9] = "  *ooKoo*  ";
    rows[10] = "  *o   o*  ";
    let board = copenhagen().with_position(&rows.join("\n"), Player::B);
    for level in Level::ALL {
        let mv = TaflBot::new(level, consistent_rng()).select_move(&board).unwrap();
        let mut after = board.clone();
        after.play(mv).unwrap();
        assert_eq!(after.outcome(), Some(Outcome::WonBy(Player::B)), "{:?} {}", level, mv);
    }
}

#[test]
fn attackers_capture_the_king_when_possible() {
    let mut rows = ["           "; 11];
    rows[2] = "  *        ";
    rows[3] = " *K*       ";
    rows[7] = "  *       o";
    rows[9] = "        *  ";
    let board = copenhagen().with_position(&rows.join("\n"), Player::A);
    for level in Level::ALL {
        assert_eq!(best_move(&board, level), "C4-C7", "{:?}", level);
    }
}

#[test]
fn attackers_block_the_king() {
    // The king goes to A11 in the next move, unless an attacker stops it
    let mut rows = ["           "; 11];
    rows[0] = "   K*      ";
    rows[1] = "   *       ";
    rows[4] = " *        o";
    rows[9] = "        *  ";
    let board = copenhagen().with_position(&rows.join("\n"), Player::A);
    for level in [Level::Medium, Level::Hard, Level::Expert] {
        assert_eq!(best_move(&board, level), "B7-B11", "{:?}", level);
    }
}

#[test]
fn defenders_avoid_the_third_repetition() {
    let mut board = copenhagen();
    let mut bot = TaflBot::new(Level::Medium, consistent_rng());
    let moves = |board: &TaflBoard<11>, notation: [(usize, usize); 2]| {
        let [start, end] = notation.map(|(x, y)| board.coord(x, y));
        board_game::games::hnefatafl::Move::try_new(start, end).unwrap()
    };
    let cycle = [[(3, 0), (3, 1)], [(5, 3), (6, 3)], [(3, 1), (3, 0)], [(6, 3), (5, 3)]];
    for step in cycle.iter().chain(&cycle[..3]) {
        board.play(moves(&board, *step)).unwrap();
    }
    let mv = bot.select_move(&board).unwrap();
    assert_ne!(mv, moves(&board, cycle[3]));
    board.play(moves(&board, cycle[3])).unwrap();
    assert_eq!(board.outcome(), Some(Outcome::WonBy(Player::A)));
    assert_eq!(bot.select_move(&board), Err(BoardDone));
}

#[test]
fn plays_complete_games_in_other_variants() {
    fn check<const N: usize>(start: TaflBoard<N>) {
        let mut rng = consistent_rng();
        for _ in 0..5 {
            let mut board = random_board_with_moves(&start, 2, &mut rng);
            let mut bot = TaflBot::new(Level::Medium, consistent_rng());
            for _ in 0..60 {
                let Ok(mv) = bot.select_move(&board) else { break };
                board.play(mv).unwrap();
            }
        }
    }
    check(brandubh());
    check(tablut());
}
