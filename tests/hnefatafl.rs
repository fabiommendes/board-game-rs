use board_game::games::hnefatafl::*;

#[test]
fn create_regular_board() {
    let board = TaflBoard::<11>::new();

    println!("{}", board.pieces);
    println!("{}", board.forbidden_for_pieces);
    println!("{}", board.forbidden_for_king);
    println!("{}", board.cell_info);
    assert_eq!(true, false);
}
