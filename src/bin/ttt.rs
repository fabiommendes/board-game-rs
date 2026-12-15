use board_game::ai::simple::RandomBot;
use board_game::games::ttt::TTTBoard;
use board_game::util::bot_game::{self};
use rand;

fn main() {
    println!(
        "{:#?}",
        bot_game::run(
            || TTTBoard::default(),
            || RandomBot::new(rand::thread_rng()),
            || RandomBot::new(rand::thread_rng()),
            1000,
            true,
            None,
            |_, _| (),
        )
    );
}
