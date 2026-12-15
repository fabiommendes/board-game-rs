//! Matches between Tafl bots, used to calibrate the difficulty levels and the heuristic.
use std::fmt::Debug;
use std::time::Instant;

use board_game::ai::simple::RandomBot;
use board_game::ai::tafl::{Level, SearchConfig, TaflBot};
use board_game::ai::Bot;
use board_game::board::{Board, BoardDone, Player};
use board_game::games::hnefatafl::{copenhagen, TaflBoard};
use board_game::games::max_length::MaxMovesBoard;
use board_game::heuristic::hnefatafl::TaflHeuristic;
use board_game::util::board_gen::random_board_with_moves;
use board_game::util::bot_game::{self, Replay};
use board_game::wdl::WDL;
use clap::Parser;
use rand::rngs::SmallRng;
use rand::{thread_rng, SeedableRng};

/// Run matches between Hnefatafl bots, playing with both sides.
///
/// Each bot is "random", one of the levels (easy, medium, hard, expert) or a list of settings, such
/// as "depth=3,nodes=50000,noise=10,open_edge=-4".
#[derive(Parser, Debug)]
struct Args {
    /// Run a match for each pair of consecutive bots
    #[arg(required = true, num_args = 2..)]
    bots: Vec<String>,

    /// Number of initial positions. There are two games for each one.
    #[arg(short, long, default_value_t = 50)]
    games: u32,

    /// Number of random moves before the start of each game
    #[arg(short, long, default_value_t = 2)]
    opening: u32,

    /// The game is a draw after this number of moves
    #[arg(short, long, default_value_t = 300)]
    max_moves: u64,

    /// Parallel games
    #[arg(short, long)]
    cores: Option<usize>,
}

#[derive(Debug)]
enum ArenaBot {
    Random(RandomBot<SmallRng>),
    Tafl(TaflBot<SmallRng>),
}

impl ArenaBot {
    fn parse(description: &str) -> Result<Self, String> {
        let rng = SmallRng::from_rng(thread_rng()).unwrap();
        if description == "random" {
            return Ok(Self::Random(RandomBot::new(rng)));
        }
        if let Ok(level) = description.parse::<Level>() {
            return Ok(Self::Tafl(TaflBot::new(level, rng)));
        }

        let mut config = SearchConfig {
            max_depth: 3,
            max_nodes: u64::MAX,
            noise: 4,
        };
        let mut heuristic = TaflHeuristic::default();
        for item in description.split(',') {
            let (name, value) = item.split_once('=').ok_or(format!("invalid bot: {:?}", item))?;
            let value: i32 = value.parse().map_err(|_| format!("invalid value: {:?}", item))?;
            match name {
                "depth" => config.max_depth = value as u32,
                "nodes" => config.max_nodes = value as u64,
                "noise" => config.noise = value,
                "attacker" => heuristic.attacker = value,
                "defender" => heuristic.defender = value,
                "king1" => heuristic.king_distance[0] = value,
                "king2" => heuristic.king_distance[1] = value,
                "king3" => heuristic.king_distance[2] = value,
                "king4" => heuristic.king_distance[3] = value,
                "king_blocked" => heuristic.king_blocked = value,
                "king_neighbor" => heuristic.king_neighbor = value,
                "open_edge" => heuristic.open_edge = value,
                "space" => heuristic.space = value,
                "corner_guard" => heuristic.corner_guard = value,
                _ => return Err(format!("unknown setting: {:?}", name)),
            }
        }
        Ok(Self::Tafl(TaflBot::with_config(config, heuristic, rng)))
    }
}

type ArenaBoard = MaxMovesBoard<TaflBoard<11>>;

impl Bot<ArenaBoard> for ArenaBot {
    fn select_move(&mut self, board: &ArenaBoard) -> Result<<ArenaBoard as Board>::Move, BoardDone> {
        match self {
            Self::Random(bot) => bot.select_move(board.inner()),
            Self::Tafl(bot) => bot.select_move(board.inner()),
        }
    }
}

fn main() {
    let args = Args::parse();
    for description in &args.bots {
        if let Err(msg) = ArenaBot::parse(description) {
            eprintln!("{}", msg);
            std::process::exit(1);
        }
    }

    for pair in args.bots.windows(2) {
        let (left, right) = (&pair[0], &pair[1]);
        let start_time = Instant::now();
        let result = bot_game::run(
            || {
                let board = random_board_with_moves(&copenhagen(), args.opening, &mut thread_rng());
                MaxMovesBoard::new(board, args.max_moves)
            },
            || ArenaBot::parse(left).unwrap(),
            || ArenaBot::parse(right).unwrap(),
            args.games,
            true,
            args.cores,
            |_, _| (),
        );

        println!("{} vs {} ({:.0?})", left, right, start_time.elapsed());
        println!("  total:        {}", format_wdl(&result.replays, |_| true));
        println!(
            "  as attackers: {}",
            format_wdl(&result.replays, |r| r.player_l == Player::A)
        );
        println!(
            "  as defenders: {}",
            format_wdl(&result.replays, |r| r.player_l == Player::B)
        );
        println!(
            "  moves/game: {:.0}, time/move: {:.1} ms vs {:.1} ms",
            result.average_game_length,
            1000.0 * result.time_l,
            1000.0 * result.time_r
        );
    }
}

/// Results of the left bot in the selected games.
fn format_wdl(replays: &[Replay<ArenaBoard>], filter: impl Fn(&Replay<ArenaBoard>) -> bool) -> String {
    use board_game::pov::NonPov;

    let wdl: WDL<u32> = replays
        .iter()
        .filter(|replay| filter(replay))
        .map(|replay| replay.outcome.pov(replay.player_l).to_wdl())
        .sum();
    let total = (wdl.win + wdl.draw + wdl.loss) as f32;
    let score = 100.0 * (wdl.win as f32 + 0.5 * wdl.draw as f32) / total;
    format!("{:3.0}% (+{} ={} -{})", score, wdl.win, wdl.draw, wdl.loss)
}
