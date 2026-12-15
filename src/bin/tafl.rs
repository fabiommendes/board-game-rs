use board_game::ai::simple::RandomBot;
use board_game::games::hnefatafl::copenhagen;
use board_game::util::bot_game;
use rand;

fn main() {
    println!(
        "{:#?}",
        bot_game::run(
            copenhagen,
            || RandomBot::new(rand::thread_rng()),
            || RandomBot::new(rand::thread_rng()),
            10000,
            false,
            None,
            |_, _| (),
        )
    );
}
