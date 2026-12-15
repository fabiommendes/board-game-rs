use board_game::games::onitama::OnitamaBoard;
use board_game::util::board_gen::random_board_with_moves;
use board_game::util::tiny::consistent_rng;

use crate::board::board_test_main;

#[test]
fn onitama_empty() {
    board_test_main(&OnitamaBoard::new_with_rng(consistent_rng()))
}

#[test]
fn onitama_few() {
    let mut rng = consistent_rng();
    let start = OnitamaBoard::new_with_rng(&mut rng);
    for moves in [1, 4, 7] {
        board_test_main(&random_board_with_moves(&start, moves, &mut rng))
    }
}
