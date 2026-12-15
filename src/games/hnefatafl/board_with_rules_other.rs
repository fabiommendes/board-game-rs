use rand::seq::IteratorRandom;
use rand::Rng;

use super::action::Move;
use super::{Board, Cell, Rules, Side};
use crate::math::Coords;
use crate::utils::container::Container;
use crate::utils::lazy_extend::LazyExtends;

pub trait BoardWithRules {
    fn board(&self) -> &Board;
    fn rules(&self) -> &Rules;

    /// Return true if current player has at least one valid move
    fn can_move(&self, side: Side) -> bool {
        match side {
            Side::Attacker => self.iter_valid_attacker_moves().next().is_some(),
            Side::Defender => self.iter_valid_defender_moves().next().is_some(),
        }
    }

    /// Return all valid positions that could be reached from an attacker piece on pos.
    ///
    /// NOTE: it does not check if an attacker piece is indeed present in position.
    fn valid_destinations_from<'a>(&'a self, pos: Coords) -> impl Iterator<Item = Coords> + 'a {
        self.board()
            .reachable_from::<LazyExtends<Coords>>(pos)
            .into_iter()
            .filter(|end| !self.rules().positions_locked_to_pieces().contains(end))
    }

    /// Return all valid positions that could be reached from a defender piece or king on pos.
    ///
    /// NOTE: it does not check if an attacker piece is indeed present in position.
    fn iter_valid_defender_positions<'a>(&'a self, pos: Coords, is_king: bool) -> impl Iterator<Item = Coords> + 'a {
        let locked_positions = if is_king {
            self.rules().positions_locked_to_king()
        } else {
            self.rules().positions_locked_to_pieces()
        };
        self.board()
            .reachable_from_iter(pos)
            .filter(move |end| is_king || !locked_positions.contains(end))
    }

    /// Return all valid positions that could be reached from an attacker piece on pos.
    ///
    /// NOTE: it does not check if an attacker piece is indeed present in position.
    fn iter_valid_attacker_positions<'a>(&'a self, pos: Coords) -> impl Iterator<Item = Coords> + 'a {
        let locked_positions = self.rules().positions_locked_to_pieces();
        self.board()
            .reachable_from_iter(pos)
            .filter(move |end| !locked_positions.contains(end))
    }

    fn iter_valid_attacker_moves<'a>(&'a self) -> impl Iterator<Item = Move> + 'a {
        self.board()
            .into_iter()
            .filter_map(|(pos, cell)| Some(pos).filter(|_| cell.is_attacker_piece()))
            .flat_map(|start| {
                self.iter_valid_attacker_positions(start)
                    .map(move |end| Move::from_range(start, end).unwrap())
            })
    }

    fn iter_valid_defender_moves<'a>(&'a self) -> impl Iterator<Item = Move> + 'a {
        self.board()
            .into_iter()
            .filter_map(|(pos, cell)| Some((pos, cell == Cell::King)).filter(|_| cell.is_defender_piece_or_king()))
            .flat_map(|(start, is_king)| {
                self.iter_valid_defender_positions(start, is_king)
                    .map(move |end| Move::from_range(start, end).unwrap())
            })
    }

    /// Make a random valid move.
    ///
    /// Used by bots when they cannot decide or find a move.
    fn random_valid_move<R: Rng>(&self, rng: &mut R, side: Side) -> Option<Move> {
        match side {
            Side::Attacker => self.iter_valid_attacker_moves().choose(rng),
            Side::Defender => self.iter_valid_defender_moves().choose(rng),
        }
    }
}
