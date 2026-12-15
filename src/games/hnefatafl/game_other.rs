use crate::errors::MoveError;
use crate::math::*;
use crate::utils::env::{BOARD_SIZE, CORNER_POSITIONS, CORNER_VULNERABLE_POSITIONS, IBOARD_SIZE, KING_POSITIONS};
use either::Either::{self, Left, Right};
use getset::{Getters, MutGetters};
use std::collections::{HashMap, HashSet};
use std::fmt::Display;
use std::hash::{DefaultHasher, Hash, Hasher};

use super::action::{Event, Move};
use super::board::Board;
use super::board_with_rules::BoardWithRules;
use super::cell::Cell::{self, *};
use super::listener::BoardListener;
use super::player::Side;
use super::Rules;

pub type Fitness = f64;
pub type CellGrid = [[Cell; BOARD_SIZE]; BOARD_SIZE];

#[derive(Clone, Debug, PartialEq, Eq, Getters, MutGetters)]
pub struct Game {
    #[getset(get = "pub", set = "pub")]
    board: Board,

    #[getset(get = "pub")]
    rules: Rules,

    #[getset(get = "pub")]
    current_player: Side,

    hashes: Option<HashMap<u64, Move>>,
}

impl Game {
    /// Return true if no player has valid moves
    pub fn is_stalled(&self) -> bool {
        self.iter_valid_attacker_moves().next().is_none() && self.iter_valid_defender_moves().next().is_none()
    }

    //
    // STATISTICS AND BASIC BOARD INFORMATION
    //

    /// Capture piece in cell.
    ///
    /// Return an error if cell is empty or on an invalid position.
    pub fn capture(&mut self, pos: Coords) -> Result<(), MoveError> {
        match self.board.get(pos) {
            None => Err(MoveError::InvalidPosition),
            Some(Empty) => Err(MoveError::EmptyCell),
            _ => {
                // TODO: emit messages
                self.board[pos] = Empty;
                Ok(())
            }
        }
    }

    fn repeated_board_position_checker<'a>(&'a self) -> impl Fn(&Move) -> bool + 'a {
        let forbidden = self.hashes.as_ref().map(move |h| h.get(&self.hash())).flatten();
        move |&mv| match forbidden {
            Some(&mv_) if mv_ == mv => false,
            _ => true,
        }
    }

    pub fn iter_capture_positions<'a>(&'a self, player: Side) -> impl Iterator<Item = Coords> + 'a {
        let mut positions = HashSet::new();

        for (pos, cell) in self.board.into_iter() {
            if !player.owns(cell) {
                continue;
            }

            for direction in Direction::iter_directions() {
                let to_capture = pos.move_by(2, direction);
                let adjacent = self.board[pos.move_by(1, direction)];

                if self.board.get(to_capture) == Some(Empty) && player.rival().owns(adjacent) {
                    positions.insert(to_capture);
                }
            }
        }
        println!("{:?}", positions);
        return positions.into_iter();
    }

    /// King is in check if adjacent to a cell that can capture and if the opposite cell
    /// can be accessed by an attacker piece.
    pub fn is_king_vulnerable(&self) -> bool {
        match self.board.get_king() {
            None => return false,
            Some(pos) => self.is_position_vulnerable(pos, Side::Attacker),
        }
    }

    pub fn can_king_reach_corner(&self) -> bool {
        if let Some(pos) = self.board.get_king() {
            for reachable in self.board.reachable_from_iter(pos) {
                if CORNER_POSITIONS.contains(&reachable) {
                    return true;
                }
            }
        }
        return false;
    }

    /// Position is vulnerable if rival can move a piece to a position that would
    /// capture that piece
    ///
    /// Must pass the PlayerKind of the rival pieces.
    pub fn is_position_vulnerable(&self, pos: Coords, rival: Side) -> bool {
        for direction in Direction::iter_directions() {
            if self.pos_can_be_captured_from(pos, direction, rival) {
                let capturing_pos = pos.move_by(1, direction);
                if self.can_reach_position(capturing_pos, rival) {
                    return true;
                }
            }
        }
        return false;
    }

    /// Return true if cell can be captured by a rival placing an adjacent piece
    /// in the given direction.
    ///
    /// Must pass the PlayerKind of the rival pieces.
    fn pos_can_be_captured_from(&self, pos: Coords, direction: Direction, rival: Side) -> bool {
        let support_pos = pos.move_by(1, direction.reverse());

        match self.board.get(support_pos) {
            None => false,
            Some(Attacker) => rival == Side::Attacker,
            Some(Defender) | Some(King) => rival == Side::Defender,
            Some(Empty) if CORNER_VULNERABLE_POSITIONS.contains(&support_pos) => true,
            Some(Empty) => false,
        }
    }

    /// Return true if any piece of the given player can reach position.
    fn can_reach_position(&self, pos: Coords, kind: Side) -> bool {
        self._can_reach_position(self.board.iter_up_from(pos), kind)
            && self._can_reach_position(self.board.iter_right_from(pos), kind)
            && self._can_reach_position(self.board.iter_down_from(pos), kind)
            && self._can_reach_position(self.board.iter_left_from(pos), kind)
    }

    fn _can_reach_position(&self, iter: impl Iterator<Item = Coords>, side: Side) -> bool {
        iter.map(|pos| self.board[pos])
            .take_while(|&cell| cell == Empty)
            .filter(|&cell| side.owns(cell))
            .next()
            .is_some()
    }

    //
    // MAKE MOVES
    //

    /// Place the given move as the current player, if valid.
    ///
    /// This function tracks all moves and captures passing messages
    /// to the listener.
    pub fn play_move(&mut self, mv: Move, listener: &mut impl BoardListener) -> Result<(), MoveError> {
        if self.winner().is_some() {
            return Err(MoveError::GameHasEnded);
        }

        let hash = self.hashes.as_ref().map(|_| self.hash());
        self.hashes.as_mut().map(|dic| dic.insert(hash.unwrap(), mv));

        // Move piece and check if it results in a defender's win
        let mut event = Event::new(mv);
        let destination = self.move_piece_without_capture(mv)?;
        let destination_type = self.board[destination];

        // Check if defenders win
        if destination_type == King && CORNER_POSITIONS.contains(&destination) {
            event.escape();
            listener.on_event(event, &self);
            self.swap_players();
            return Ok(());
        }

        // Register captures and check if attackers win
        match self.get_valid_captures_after_moving_to(destination) {
            Right(captures) => {
                let kind = self.current_player.rival();
                captures.iter().for_each(|&pos| {
                    let direction = destination.direction_to(pos);
                    assert!(direction.is_some(), "{} => {}?", destination, pos);

                    event.with_capture_at(direction.unwrap(), kind);
                    self.board[pos] = Cell::Empty;
                });
            }
            Left(king) => {
                let direction = destination.direction_to(king);
                assert!(direction.is_some(), "{} => {}?", destination, king);

                event.with_king_capture_at(direction.unwrap());
                self.board[king] = Cell::Empty;
            }
        }

        // Broadcast and leave
        listener.on_event(event, &self);
        self.swap_players();
        Ok(())
    }

    /// If valid, move piece by the number of steps in the given direction.
    /// Internal function. It does not capture pieces and emit events
    ///
    /// Return an error or the new position.
    fn move_piece_without_capture(&mut self, mv: Move) -> Result<Coords, MoveError> {
        match self.check_move_is_unblocked_to_valid_position(mv) {
            Ok((cell, start, end)) => {
                self.board[start] = Empty;
                self.board[end] = cell;

                Ok(mv.end())
            }
            Err(err) => Err(err),
        }
    }

    /// Undo the effects of event
    pub fn undo(&mut self, event: Event) -> Result<(), MoveError> {
        let mut result = Ok(());
        match event {
            Event::MoveAndCapture(mv, directions, kind) => {
                let pos = mv.end();
                for direction in directions {
                    let pos = pos.move_by(1, direction);
                    self.place_piece(pos, kind);
                    if self.board.get(pos) != Some(Empty) {
                        result = Err(MoveError::HasObstacle(pos));
                    }
                }
            }
            Event::MoveAndCaptureKing(mv, direction) => {
                let pos = mv.end().move_by(1, direction);
                if self.board.get(pos) != Some(Empty) {
                    result = Err(MoveError::HasObstacle(pos));
                }
                self.place_king(pos);
            }
            Event::SimpleMove(_) | Event::MoveAndEscape(_) => {}
        }
        self.move_piece_without_capture(event.mv().reverse())?;
        return result;
    }

    /// (Re)apply effects of event
    pub fn redo(&mut self, event: Event) -> Result<(), MoveError> {
        let pos = event.mv().end();
        match event {
            Event::MoveAndCapture(_, directions, _) => directions
                .into_iter()
                .for_each(|direction| self.board[pos.move_by(1, direction)] = Empty),
            Event::MoveAndCaptureKing(_, direction) => {
                self.board[pos.move_by(1, direction)] = Empty;
            }
            Event::SimpleMove(_) | Event::MoveAndEscape(_) => {}
        }
        self.move_piece_without_capture(event.mv())?;
        Ok(())
    }

    pub fn hash(&self) -> u64 {
        let mut hasher = DefaultHasher::new();
        self.board.data.hash(&mut hasher);
        self.current_player.hash(&mut hasher);
        hasher.finish()
    }
}
