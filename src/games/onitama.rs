use std::{fmt::Display, ops::ControlFlow};

use internal_iterator::InternalIterator;
use itertools::Either;
use once_cell::sync::Lazy;
use rand::{seq::SliceRandom, Rng};

use crate::{
    board::{AvailableMovesIterator, Board, BoardDone, Outcome, PlayError, Player},
    impl_unit_symmetry_board,
    util::{
        coord::Coord5,
        direction::{Directional, Orthogonal},
        square_grid::{DisplayChar, SquareGrid},
    },
};

type Coord = Coord5;
type Direction = Orthogonal;
/// Play with the left or with the right card.
pub type Move = Either<Action, Action>;

const MASTER_A: Piece = Piece {
    side: Player::A,
    kind: Level::Master,
};

const MASTER_B: Piece = Piece {
    side: Player::B,
    kind: Level::Master,
};

const STUDENT_A: Piece = Piece {
    side: Player::A,
    kind: Level::Student,
};

const STUDENT_B: Piece = Piece {
    side: Player::B,
    kind: Level::Student,
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OnitamaBoard {
    grid: SquareGrid<Option<Piece>, 5>,
    player: Player,
    hand_a: Hand,
    hand_b: Hand,
    extra_card: Card,
}

/// What to do with one of the cards in the hand.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Action {
    /// Move a piece using one of the actions of the card.
    Play { piece_location: Coord, card_action: usize },
    /// Only exchange the card. It is available when the player cannot move any piece.
    Pass,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    Master,
    Student,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Piece {
    pub side: Player,
    pub kind: Level,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Card {
    title: String,
    actions: Vec<(isize, isize)>,
    seal: Player,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hand {
    left: Card,
    right: Card,
}

impl OnitamaBoard {
    pub fn new() -> Self {
        Self::new_with_rng(rand::thread_rng())
    }

    pub fn new_with_rng(mut rng: impl Rng) -> Self {
        let mut cards: Vec<&Card> = DECK.choose_multiple(&mut rng, 5).collect();
        let mut card = || cards.pop().unwrap().clone();
        let extra_card = card();

        let grid = SquareGrid::new(None);
        let mut new = OnitamaBoard {
            grid,
            player: extra_card.seal,
            hand_a: Hand::new(card(), card()),
            hand_b: Hand::new(card(), card()),
            extra_card,
        };

        let base_a = new.base(Player::A);
        let base_b = new.base(Player::B);
        new.grid[base_a] = Some(MASTER_A);
        new.grid[base_b] = Some(MASTER_B);
        for n in 1..=2 {
            for direction in [Direction::Right, Direction::Left] {
                let coord_a = direction.translate(base_a, n);
                let coord_b = direction.translate(base_b, n);
                new.grid[coord_a.unwrap()] = Some(STUDENT_A);
                new.grid[coord_b.unwrap()] = Some(STUDENT_B);
            }
        }
        new
    }

    pub fn grid(&self) -> &SquareGrid<Option<Piece>, 5> {
        &self.grid
    }
}

impl Hand {
    fn new(first: Card, second: Card) -> Self {
        Hand {
            left: first,
            right: second,
        }
    }

    fn flip(&self) -> Self {
        Self::new(self.right.flip(), self.left.flip())
    }
}

impl Piece {
    pub fn master(side: Player) -> Self {
        Piece {
            side,
            kind: Level::Master,
        }
    }

    pub fn student(side: Player) -> Self {
        Piece {
            side,
            kind: Level::Student,
        }
    }
}

impl Card {
    pub fn flip(&self) -> Self {
        Card {
            title: self.title.clone(),
            actions: self.actions.iter().map(|(x, y)| (-x, -y)).collect(),
            seal: self.seal,
        }
    }

    pub fn action(&self, index: usize, flip: bool) -> Option<(isize, isize)> {
        let (x, y) = self.actions.get(index)?;
        if flip {
            Some((-x, -y))
        } else {
            Some((*x, *y))
        }
    }

    fn fmt_rows(&self) -> Vec<String> {
        let mut data = vec![vec![' '; 5]; 5];
        let (x0, y0) = (2, 2);
        data[2][2] = '*';
        for (i, (x, y)) in self.actions.iter().enumerate() {
            data[(y + y0) as usize][(x + x0) as usize] = ('1' as u8 + (i as u8)) as char;
        }
        // The top row comes first, like in the grid
        data.iter().rev().map(|vec| vec.into_iter().collect()).collect()
    }
}

impl OnitamaBoard {
    fn base(&self, player: Player) -> Coord {
        match player {
            Player::A => xy(2, 0),
            Player::B => xy(2, 4),
        }
    }

    /// Coordinates of the Master pawn for the selected side.
    fn master(&self, side: Player) -> Option<Coord> {
        self.grid
            .items()
            .filter_map(|(coord, piece)| {
                piece
                    .filter(|p| p.side == side && p.kind == Level::Master)
                    .map(|_| coord)
            })
            .nth(0)
    }

    /// Return the hand of the current player
    fn hand<'a>(&'a self) -> &'a Hand {
        match self.player {
            Player::A => &self.hand_a,
            Player::B => &self.hand_b,
        }
    }

    /// Return the hand of the current player
    fn hand_mut<'a>(&'a mut self) -> &'a mut Hand {
        match self.player {
            Player::A => &mut self.hand_a,
            Player::B => &mut self.hand_b,
        }
    }

    /// Destination of the piece, if it is possible to use it with the given card.
    fn destination(&self, piece_location: Coord, card_action: usize, card: &Card) -> Option<Coord> {
        let is_owned = |coord: Coord| self.grid[coord].map_or(false, |piece| piece.side == self.player);
        if !is_owned(piece_location) {
            return None;
        }
        let (x, y) = card.action(card_action, self.player == Player::B)?;
        piece_location.translate_xy(x, y).filter(|&coord| !is_owned(coord))
    }

    /// All moves that use a piece. The player must pass if there is none.
    fn piece_moves(&self) -> Vec<Move> {
        let hand = self.hand();
        let cards = [
            (&hand.left, Either::Left as fn(Action) -> Move),
            (&hand.right, Either::Right as fn(Action) -> Move),
        ];
        let mut moves = vec![];
        for piece_location in Coord::all() {
            for (card, wrapper) in cards {
                for card_action in 0..card.actions.len() {
                    if self.destination(piece_location, card_action, card).is_some() {
                        moves.push(wrapper(Action::Play {
                            piece_location,
                            card_action,
                        }));
                    }
                }
            }
        }
        moves
    }
}

impl Board for OnitamaBoard {
    type Move = Move;

    fn next_player(&self) -> Player {
        self.player
    }

    fn is_available_move(&self, mv: Self::Move) -> Result<bool, BoardDone> {
        self.check_done()?;
        let card = match mv {
            Either::Left(_) => &self.hand().left,
            Either::Right(_) => &self.hand().right,
        };
        Ok(match mv.into_inner() {
            Action::Play {
                piece_location,
                card_action,
            } => self.destination(piece_location, card_action, card).is_some(),
            Action::Pass => self.piece_moves().is_empty(),
        })
    }

    fn play(&mut self, mv: Self::Move) -> Result<(), PlayError> {
        self.check_can_play(mv)?;

        let new_card = self.extra_card.clone();
        let used_card = match mv {
            Either::Left(_) => std::mem::replace(&mut self.hand_mut().left, new_card),
            Either::Right(_) => std::mem::replace(&mut self.hand_mut().right, new_card),
        };
        if let Action::Play {
            piece_location,
            card_action,
        } = mv.into_inner()
        {
            let destination = self.destination(piece_location, card_action, &used_card).unwrap();
            self.grid[destination] = self.grid[piece_location].take();
        }
        self.extra_card = used_card;
        self.player = self.player.other();
        Ok(())
    }

    fn outcome(&self) -> Option<Outcome> {
        if self.grid[self.base(Player::A)] == Some(MASTER_B) || self.master(Player::A).is_none() {
            Some(Outcome::WonBy(Player::B))
        } else if self.grid[self.base(Player::B)] == Some(MASTER_A) || self.master(Player::B).is_none() {
            Some(Outcome::WonBy(Player::A))
        } else {
            None
        }
    }

    fn can_lose_after_move() -> bool {
        false
    }

    fn available_moves(&self) -> Result<impl InternalIterator<Item = Self::Move> + Clone, BoardDone> {
        AvailableMovesIterator::new(self)
    }
}

impl_unit_symmetry_board!(OnitamaBoard);

impl<'a> InternalIterator for AvailableMovesIterator<'a, OnitamaBoard> {
    type Item = Move;

    fn try_for_each<R, F>(self, mut f: F) -> ControlFlow<R>
    where
        F: FnMut(Self::Item) -> std::ops::ControlFlow<R>,
    {
        let moves = self.board().piece_moves();
        if moves.is_empty() {
            f(Either::Left(Action::Pass))?;
            f(Either::Right(Action::Pass))?;
        }
        for mv in moves {
            f(mv)?;
        }
        ControlFlow::Continue(())
    }
}

impl Display for OnitamaBoard {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.extra_card)?;
        write!(f, "{}", self.hand_b.flip())?;
        write!(f, "{}", self.grid)?;
        write!(f, "{}", self.hand_a)
    }
}

impl Display for Action {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Play {
                piece_location,
                card_action,
            } => write!(f, "{}->{}", piece_location, card_action),
            Self::Pass => write!(f, "pass"),
        }
    }
}

impl Display for Card {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}\n", self.title)?;
        for row in self.fmt_rows().iter() {
            write!(f, " {}\n", row)?;
        }
        write!(f, "")
    }
}

impl Display for Hand {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:6}|{:6}\n", self.left.title, self.right.title)?;
        for (row1, row2) in self.left.fmt_rows().iter().zip(self.right.fmt_rows().iter()) {
            write!(f, " {}| {}\n", row1, row2)?;
        }
        write!(f, "")
    }
}

impl DisplayChar for Piece {
    fn display_char(&self) -> char {
        let chr = self.side.display_char();
        match self.kind {
            Level::Master => chr.to_ascii_uppercase(),
            Level::Student => chr.to_ascii_lowercase(),
        }
    }
}

fn xy(x: usize, y: usize) -> Coord {
    Coord::from_xy(x, y)
}

fn card(title: &str, actions: &[(isize, isize)], seal: Player) -> Card {
    Card {
        title: title.to_owned(),
        actions: actions.into(),
        seal,
    }
}

static DECK: Lazy<[Card; 16]> = {
    static B: Player = Player::B;
    static A: Player = Player::A;

    Lazy::new(|| {
        [
            card("Tiger", &[(0, 2), (0, -1)], B),
            card("Dragon", &[(2, 1), (-2, 1), (-1, -1), (1, -1)], A),
            card("Frog", &[(-2, 0), (-1, 1), (1, -1)], A),
            card("Rabbit", &[(-1, -1), (1, 1), (2, 0)], B),
            card("Crab", &[(-2, 0), (0, 1), (2, 0)], B),
            card("Elephant", &[(-1, 0), (-1, 1), (1, 0), (1, 1)], A),
            card("Goose", &[(-1, 0), (-1, 1), (1, 0), (1, -1)], B),
            card("Rooster", &[(-1, 0), (-1, -1), (1, 0), (1, 1)], A),
            card("Monkey", &[(-1, 1), (-1, -1), (1, 1), (1, -1)], B),
            card("Mantis", &[(-1, 1), (1, 1), (0, -1)], A),
            card("Horse", &[(-1, 0), (0, 1), (0, -1)], A),
            card("Ox", &[(1, 0), (0, 1), (0, -1)], B),
            card("Crane", &[(-1, -1), (1, -1), (0, 1)], B),
            card("Boar", &[(-1, 0), (1, 0), (0, 1)], A),
            card("Eel", &[(-1, 1), (-1, -1), (1, 0)], B),
            card("Cobra", &[(-1, 0), (1, -1), (1, 1)], A),
        ]
    })
};

#[cfg(test)]
mod test {
    use super::*;

    /// Each player has a Tiger and a Crab, so moves are easy to predict.
    fn board(grid: SquareGrid<Option<Piece>, 5>) -> OnitamaBoard {
        let tiger = card("Tiger", &[(0, 2), (0, -1)], Player::B);
        let crab = card("Crab", &[(-2, 0), (0, 1), (2, 0)], Player::B);
        OnitamaBoard {
            grid,
            player: Player::A,
            hand_a: Hand::new(tiger.clone(), crab.clone()),
            hand_b: Hand::new(tiger, crab.clone()),
            extra_card: crab,
        }
    }

    fn play(x: usize, y: usize, card_action: usize) -> Action {
        Action::Play {
            piece_location: xy(x, y),
            card_action,
        }
    }

    #[test]
    fn initial_position() {
        let grid = OnitamaBoard::new().grid;
        let count = |piece| grid.items().filter(|(_, p)| *p == Some(piece)).count();
        assert_eq!((count(STUDENT_A), count(STUDENT_B)), (4, 4));
        assert_eq!(grid[xy(2, 0)], Some(MASTER_A));
        assert_eq!(grid[xy(2, 4)], Some(MASTER_B));
    }

    #[test]
    fn only_moves_to_empty_or_enemy_cells_inside_the_board() {
        let board = board(OnitamaBoard::new().grid);
        let available = |mv| board.is_available_move(mv).unwrap();
        assert!(available(Either::Left(play(0, 0, 0))), "empty destination");
        assert!(!available(Either::Left(play(0, 0, 1))), "outside of the board");
        assert!(!available(Either::Right(play(0, 0, 2))), "own piece in the destination");
        assert!(!available(Either::Left(play(0, 4, 1))), "piece of the other player");
        assert!(
            !available(Either::Left(play(0, 0, 9))),
            "card does not have this action"
        );
        assert!(
            !available(Either::Left(Action::Pass)),
            "can only pass without other moves"
        );
    }

    #[test]
    fn used_card_is_exchanged() {
        let mut board = board(OnitamaBoard::new().grid);
        board.play(Either::Left(play(0, 0, 0))).unwrap();
        assert_eq!(board.hand_a.left.title, "Crab");
        assert_eq!(board.extra_card.title, "Tiger");
        assert_eq!(board.next_player(), Player::B);
    }

    #[test]
    fn capturing_the_master_wins() {
        let mut grid = SquareGrid::new(None);
        grid[xy(0, 0)] = Some(MASTER_A);
        grid[xy(3, 1)] = Some(STUDENT_A);
        grid[xy(3, 3)] = Some(MASTER_B);
        let mut board = board(grid);
        board.play(Either::Left(play(3, 1, 0))).unwrap();
        assert_eq!(board.outcome(), Some(Outcome::WonBy(Player::A)));
        assert_eq!(board.play(Either::Left(play(3, 3, 0))), Err(PlayError::BoardDone));
    }

    #[test]
    fn must_pass_when_no_piece_can_move() {
        let mut grid = SquareGrid::new(None);
        grid[xy(0, 4)] = Some(MASTER_A);
        grid[xy(2, 4)] = Some(STUDENT_A);
        grid[xy(4, 4)] = Some(STUDENT_A);
        grid[xy(0, 3)] = Some(STUDENT_A);
        grid[xy(2, 3)] = Some(STUDENT_A);
        grid[xy(4, 0)] = Some(MASTER_B);
        let mut board = board(grid);
        board.hand_a.left = card("Up", &[(0, 1)], Player::A);
        board.hand_a.right = card("Far", &[(0, 2)], Player::A);

        let moves: Vec<_> = board.available_moves().unwrap().collect();
        assert_eq!(moves, vec![Either::Left(Action::Pass), Either::Right(Action::Pass)]);
        board.play(moves[0]).unwrap();
        assert_eq!(board.extra_card.title, "Up");
        assert_eq!(board.next_player(), Player::B);
    }
}
