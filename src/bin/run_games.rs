use board_game::ai::{
    mcts::MCTSBot, minimax::MiniMaxBot, simple::RandomBot, simple::RolloutBot, solver::SolverBot, Bot,
};
use board_game::board::{Board, BoardDone, Outcome};
use board_game::games::anygame::{AnyBoard, AnyHeuristic};
use board_game::games::connect4::Connect4;
use board_game::games::hnefatafl::TaflBoard;
use board_game::games::onitama::OnitamaBoard;
use board_game::games::ttt::TTTBoard;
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
    /// Only avoid moves that lose in the next turns
    Solver,
    /// Simulate mini-games with random moves
    Rollout,
    /// Monte Carlo tree search
    Mcts,
    /// Minimax search with the default heuristic of each game
    Minimax,
}

impl Display for BotT {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Random => write!(f, "random"),
            Self::Solver => write!(f, "solver"),
            Self::Rollout => write!(f, "rollout"),
            Self::Mcts => write!(f, "mcts"),
            Self::Minimax => write!(f, "minimax"),
        }
    }
}

/// Run matches between bots. Use tafl_arena to compare the levels of the Hnefatafl bot.
#[derive(Parser, Debug)]
#[command(name = "BoardGame-rs")]
#[command(version = "1.0")]
#[command(about = "Test board games in this crate", long_about = None)]
struct Args {
    /// Depth of search in the solver bot
    #[arg(short, long, default_value_t = 2)]
    solver_depth: u32,

    /// Number of simulations in the rollout bot
    #[arg(short, long, default_value_t = 10)]
    rollouts: u32,

    /// Number of iterations in the mcts bot
    #[arg(short, long, default_value_t = 1000)]
    mcts_iterations: u64,

    /// Depth of search in the minimax bot
    #[arg(long, default_value_t = 2)]
    minimax_depth: u32,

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
            Self::Hnefatafl => AnyBoard::Hnefatafl(TaflBoard::new()),
            Self::TicTacToe => AnyBoard::TicTacToe(TTTBoard::default()),
            Self::Connect4 => AnyBoard::Connect4(Connect4::default()),
        }
    }
}

impl Args {
    fn bot(&self, kind: BotT) -> AnyBot {
        let rng = thread_rng();
        match kind {
            BotT::Random => AnyBot::Random(RandomBot::new(rng)),
            BotT::Solver => AnyBot::Solver(SolverBot::new(self.solver_depth, rng)),
            BotT::Rollout => AnyBot::Rollout(RolloutBot::new(self.rollouts, rng)),
            BotT::Mcts => AnyBot::Mcts(MCTSBot::new(self.mcts_iterations, 2.0, rng)),
            BotT::Minimax => AnyBot::Minimax(MiniMaxBot::new(self.minimax_depth, AnyHeuristic::default(), rng)),
        }
    }

    fn run_match(&self, game: Game, bot1: BotT, bot2: BotT, num_games: u32, swap: bool) {
        println!("Running bench: {:?} ({} vs {})", game, bot1, bot2);
        let result = bot_game::run(
            || game.board(),
            || self.bot(bot1),
            || self.bot(bot2),
            num_games,
            swap,
            self.cores,
            |_, _| (),
        );
        println!("{:?}", result);
    }
}

#[derive(Debug)]
enum AnyBot {
    Random(RandomBot<ThreadRng>),
    Solver(SolverBot<ThreadRng>),
    Rollout(RolloutBot<ThreadRng>),
    Mcts(MCTSBot<ThreadRng>),
    Minimax(MiniMaxBot<AnyBoard, AnyHeuristic, ThreadRng>),
}

impl Bot<AnyBoard> for AnyBot {
    fn select_move(&mut self, board: &AnyBoard) -> Result<<AnyBoard as Board>::Move, BoardDone> {
        match self {
            Self::Random(bot) => bot.select_move(board),
            Self::Solver(bot) => bot.select_move(board),
            Self::Rollout(bot) => bot.select_move(board),
            Self::Mcts(bot) => bot.select_move(board),
            Self::Minimax(bot) => bot.select_move(board),
        }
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

fn animate<B: Board>(mut board: B, mut bot1: impl Bot<B>, mut bot2: impl Bot<B>, duration: usize) -> Option<Outcome> {
    fn step<B: Board>(bot: &mut impl Bot<B>, board: &mut B, duration: usize) -> Option<Outcome> {
        match bot.select_move(board) {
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
