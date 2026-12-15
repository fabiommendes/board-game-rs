use board_game::ai::minimax::Heuristic;
use board_game::ai::{
    mcts::MCTSBot, minimax::MiniMaxBot, simple::RandomBot, simple::RolloutBot, solver::SolverBot, Bot,
};
use board_game::board::{Board, Outcome};
use board_game::games::anygame::AnyBoard;
use board_game::games::connect4::Connect4;
use board_game::games::hnefatafl::{copenhagen, TaflBoard};
use board_game::games::onitama::OnitamaBoard;
use board_game::games::ttt::TTTBoard;
use board_game::heuristic::onitama::OnitamaMaterialHeuristic;
use board_game::util::bot_game;
use clap::{Parser, Subcommand, ValueEnum};
use rand::rngs::ThreadRng;
use rand::thread_rng;
use std::fmt::{Debug, Display};
use std::thread;
use std::time::Duration;

#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Debug, ValueEnum)]
enum Game {
    /// Onitama, a game about martial arts
    Onitama,
    /// Classic Hnefatafl, sometimes known as the Viking chess
    Hnefatafl,
    /// Tic-tac-toe
    TicTacToe,
    /// Connect 4
    Connect4,
}

#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Debug, ValueEnum, Hash)]
enum BotT {
    /// Choose a valid move randomly
    Random,
    /// Simulate mini-games with random moves
    Solver,
    /// Simulate mini-games with random moves
    Rollout,
}

impl Display for BotT {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Random => write!(f, "random"),
            Self::Solver => write!(f, "solver"),
            Self::Rollout => write!(f, "rollout"),
        }
    }
}

/// Simple program to greet a person
#[derive(Parser, Debug)]
#[command(name = "BoardGame-rs")]
#[command(version = "1.0")]
#[command(about = "Test board games in this crate", long_about = None)]
struct Args {
    /// Depth of search in the solver bot
    #[arg(short, long, default_value_t = 2)]
    solver_depth: u32,

    /// Depth of search in the solver bot
    #[arg(short, long, default_value_t = 10)]
    rollouts: u32,

    /// Parallel threads in benchmark mode
    #[arg(short, long)]
    cores: Option<usize>,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Debug, Subcommand)]
enum Commands {
    /// Animate a match between two bots
    Animate {
        /// Game you want to animate
        game: Game,

        /// Pause between frames (ms)
        #[arg(short, long, default_value_t = 250)]
        pause: usize,

        /// First bot
        #[arg(short, long, default_value_t = BotT::Random)]
        a: BotT,

        /// Second bot
        #[arg(short, long, default_value_t = BotT::Random)]
        b: BotT,
    },

    /// Benchmark several matches between bots
    Bench {
        /// Game you want to test
        game: Game,

        /// Number of games for each benchmark
        #[arg(short, long, default_value_t = 512)]
        num_games: usize,

        /// Should it play each game a second time swapping bots
        #[arg(short, long, default_value_t = false)]
        swap: bool,

        /// Bots to include in the match
        #[arg(short, long)]
        bots: Vec<BotT>,

        /// Should it match a bot against itself
        #[arg(short, long, default_value_t = false)]
        itself: bool,
    },
}

impl Game {
    fn board(&self) -> AnyBoard {
        match self {
            Self::Onitama => AnyBoard::Onitama(OnitamaBoard::new()),
            Self::Hnefatafl => AnyBoard::Hnefetafl(TaflBoard::new()),
            Self::TicTacToe => AnyBoard::TicTacToe(TTTBoard::default()),
            Self::Connect4 => AnyBoard::Connect4(Connect4::default()),
        }
    }
}

impl Args {
    fn bot(&self, kind: BotT) -> Box<dyn Bot<AnyBoard>> {
        match kind {
            BotT::Random => Box::new(RandomBot::new(thread_rng())),
            BotT::Solver => Box::new(SolverBot::new(self.solver_depth, thread_rng())),
            BotT::Rollout => Box::new(RolloutBot::new(self.rollouts, thread_rng())),
        }
    }

    fn run_match(&self, game: Game, bot1: BotT, bot2: BotT, num_games: u32, swap: bool) {
        let solver_bot = || solver_bot(self.solver_depth);
        let rollout_bot = || rollout_bot(self.rollouts);

        macro_rules! run {
            ($new:expr, $bot1:expr, $bot2:expr) => {{
                let cores = self.cores;
                let outcome = bot_game::run($new, $bot1, $bot2, num_games, swap, cores, |_, _| ());
                println!("{:?}", outcome);
            }};
        };
        macro_rules! match_bot {
            ($new:expr) => {{
                match (bot1, bot2) {
                    (BotT::Random, BotT::Random) => run!($new, random_bot(), random_bot()),
                    (BotT::Solver, BotT::Solver) => run!($new, solver_bot(), solver_bot()),
                    (BotT::Rollout, BotT::Rollout) => run!($new, rollout_bot(), rollout_bot()),
                    (BotT::Random, BotT::Solver) => run!($new, random_bot(), solver_bot()),
                    (BotT::Solver, BotT::Random) => run!($new, solver_bot(), random_bot()),
                    (BotT::Rollout, BotT::Random) => run!($new, rollout_bot(), random_bot()),
                    (BotT::Rollout, BotT::Solver) => run!($new, rollout_bot(), solver_bot()),
                    (BotT::Random, BotT::Rollout) => run!($new, random_bot(), rollout_bot()),
                    (BotT::Solver, BotT::Rollout) => run!($new, solver_bot(), rollout_bot()),
                }
            }};
        }

        println!("Running bench: {:?} ({} vs {})", game, bot1, bot2);
        match game {
            Game::Onitama => match_bot!(OnitamaBoard::new),
            Game::Hnefatafl => match_bot!(copenhagen),
            Game::TicTacToe => match_bot!(TTTBoard::default),
            Game::Connect4 => match_bot!(Connect4::default),
        };
    }
}
fn main() {
    let args: Args = Args::parse();

    match &args.command {
        Commands::Animate { game, pause, a, b } => {
            let outcome = animate(game.board(), args.bot(*a), args.bot(*b), *pause);
            println!("Result: {:?}", outcome);
        }
        Commands::Bench {
            game,
            num_games,
            swap,
            bots,
            itself,
        } => {
            let mut bots = bots.clone();
            if bots.is_empty() {
                bots.push(BotT::Random);
            }

            for &bot1 in &bots {
                for &bot2 in &bots {
                    if bot1 == bot2 && !itself {
                        continue;
                    }
                    args.run_match(*game, bot1, bot2, *num_games as u32, *swap)
                }
            }
        }
    };
}

fn random_bot() -> impl Fn() -> RandomBot<ThreadRng> {
    || RandomBot::new(rand::thread_rng())
}

fn solver_bot(depth: u32) -> impl Fn() -> SolverBot<ThreadRng> {
    move || SolverBot::new(depth, rand::thread_rng())
}

fn rollout_bot(rollouts: u32) -> impl Fn() -> RolloutBot<ThreadRng> {
    move || RolloutBot::new(rollouts, rand::thread_rng())
}

fn minimax_bot<B: Board, H: Heuristic<B> + Clone>(
    heuristic: H,
    depth: u32,
) -> impl Fn() -> MiniMaxBot<B, H, ThreadRng> {
    move || MiniMaxBot::new(depth, heuristic.clone(), rand::thread_rng())
}

fn animate<B: Board>(
    mut board: B,
    mut bot1: Box<dyn Bot<B>>,
    mut bot2: Box<dyn Bot<B>>,
    duration: usize,
) -> Option<Outcome> {
    fn step<B: Board>(bot: &mut Box<dyn Bot<B>>, board: &mut B, duration: usize) -> Option<Outcome> {
        match bot.select_move(&board) {
            Err(_) => board.outcome(),
            Ok(mv) => {
                let _ = board.play(mv);
                print_frame(board);
                thread::sleep(Duration::from_millis(duration as u64));
                None
            }
        }
    }

    loop {
        step(&mut bot1, &mut board, duration);
        step(&mut bot2, &mut board, duration);
        if let Some(result) = board.outcome() {
            return Some(result);
        }
    }
}

fn print_frame(board: &impl Board) {
    for _ in 0..20 {
        println!("\n")
    }
    println!("{}", board);
}
