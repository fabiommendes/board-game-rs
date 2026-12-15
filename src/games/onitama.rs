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
type Move = Either<Action, Action>;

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

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Action {
    piece_location: Coord,
    card_action: usize,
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
        data.iter().map(|vec| vec.into_iter().collect()).collect()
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

    fn is_available_action_for_card(&self, action: Action, card: &Card) -> Result<bool, crate::board::BoardDone> {
        // Player must own piece
        match self.grid[action.piece_location] {
            None => return Ok(false),
            Some(Piece { kind: _, side }) if side != self.player => return Ok(false),
            _ => (),
        }

        // Destination must be valid
        let destination = match card.action(action.card_action, self.player == Player::B) {
            None => return Ok(false),
            Some((x, y)) => action.piece_location.translate_xy(x, y),
        };

        // Destination must be empty...
        let piece = match destination {
            None => return Ok(true),
            Some(coord) => self.grid[coord],
        };

        // .. or have a piece from a rival player
        match piece {
            None => return Ok(false),
            Some(Piece { kind: _, side }) => Ok(side != self.player),
        }
    }

    fn play_card(&mut self, action: Action, card: &Card) -> Result<(), PlayError> {
        if let Some((x, y)) = card.action(action.card_action, self.player == Player::B) {
            let piece = self.grid[action.piece_location];
            let destination = action.piece_location.translate_xy(x, y).unwrap();
            self.grid[action.piece_location] = None;
            self.grid[destination] = piece;
            Ok(())
        } else {
            Err(PlayError::UnavailableMove)
        }
    }
}

impl Board for OnitamaBoard {
    type Move = Move;

    fn next_player(&self) -> Player {
        self.player
    }

    fn is_available_move(&self, mv: Self::Move) -> Result<bool, crate::board::BoardDone> {
        match mv {
            Either::Left(action) => self.is_available_action_for_card(action, &self.hand().left),
            Either::Right(action) => self.is_available_action_for_card(action, &self.hand().right),
        }
    }

    fn play(&mut self, mv: Self::Move) -> Result<(), PlayError> {
        let used_card;
        match mv {
            Either::Left(action) => {
                used_card = self.hand().left.clone();
                self.play_card(action, &used_card)?;
                self.hand_mut().left = self.extra_card.clone();
            }
            Either::Right(action) => {
                used_card = self.hand().right.clone();
                self.play_card(action, &used_card)?;
                self.hand_mut().right = self.extra_card.clone();
            }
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
        let board = self.board();

        fn left(x: Action) -> Move {
            Either::Left(x)
        }

        fn right(x: Action) -> Move {
            Either::Right(x)
        }

        fn flip(pair: &(isize, isize)) -> (isize, isize) {
            (-pair.0, -pair.1)
        }

        fn dont_flip(pair: &(isize, isize)) -> (isize, isize) {
            (pair.0, pair.1)
        }

        let local_move = if self.board().player == Player::A {
            dont_flip
        } else {
            flip
        };
        let left = left as fn(x: Action) -> Move;
        let right = right as fn(x: Action) -> Move;

        for (piece_location, piece) in board.grid.items() {
            if piece.filter(|p| p.side == board.player).is_none() {
                continue;
            }

            let hand = board.hand();
            for (card, wrapper) in [(&hand.left, left), (&hand.right, right)] {
                for (card_action, (x, y)) in card.actions.iter().map(local_move).enumerate() {
                    match piece_location.translate_xy(x, y) {
                        None => continue,
                        Some(destination) => {
                            let piece = board.grid[destination];
                            let is_valid = piece.is_none() || piece.unwrap().side != board.player;
                            if is_valid {
                                f(wrapper(Action {
                                    piece_location,
                                    card_action,
                                }))?;
                            }
                        }
                    }
                }
            }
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
        write!(f, "{}->{}", self.piece_location, self.card_action)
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

    #[test]
    fn create_board() {
        let board = OnitamaBoard::new();
        println!("{}", board.grid);
        assert_eq!(1, 2);
    }
}
