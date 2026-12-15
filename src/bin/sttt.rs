use board_game::ai::mcts::MCTSBot;
use board_game::ai::minimax::MiniMaxBot;
use board_game::games::sttt::STTTBoard;
use board_game::heuristic::sttt::STTTTileHeuristic;
use board_game::util::bot_game::{self};
use rand;

fn main() {
    let heuristic = STTTTileHeuristic::default();
    println!(
        "{:#?}",
        bot_game::run(
            || STTTBoard::default(),
            || MiniMaxBot::new(7, heuristic, rand::thread_rng()),
            // || RandomBot::new(rand::thread_rng()),
            || MCTSBot::new(20, 1.0, rand::thread_rng()),
            100,
            true,
            None,
            |_, _| (),
        )
    );
}
