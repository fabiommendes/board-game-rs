use std::thread;
use std::time::Duration;

use board_game::ai::simple::RandomBot;
use board_game::ai::Bot;
use board_game::board::Board;
use board_game::games::hnefatafl::copenhagen;
use rand;

fn main() {
    let mut attacker = RandomBot::new(rand::thread_rng());
    let mut defender = RandomBot::new(rand::thread_rng());
    let mut board = copenhagen();

    loop {
        let mv = attacker.select_move(&board);
        let _ = board.play(mv.unwrap());
        print_frame(&board);
        thread::sleep(Duration::from_millis(250));

        if !board.is_done() {
            let mv = defender.select_move(&board).unwrap();
            let _ = board.play(mv);
            thread::sleep(Duration::from_millis(125));
            print_frame(&board);
        } else {
            break;
        }
    }
    println!("{:?} wins!", board.outcome());
}

fn print_frame(board: &impl Board) {
    for _ in 0..20 {
        println!("\n")
    }
    println!("{}", board);
}
