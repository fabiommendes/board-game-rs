use std::ops::ControlFlow;

use internal_iterator::InternalIterator;

use crate::{
    board::{Board, Player},
    util::{
        direction::{Directional, Orthogonal},
        movement::OrthogonalMove,
    },
};

use super::{BoardWithPieces, CellInfo, Coord, KingCapture, Piece, Rules, SpecialCapture};

/// Extend HasPieces to having a rule that determines forbidden destinations.
pub trait BoardWithRules<const N: usize>: BoardWithPieces<N> + Board + Sized {
    /// A reference to the rules object
    fn rules(&self) -> &'_ Rules;

    /// Special role of the given position, if any.
    fn cell_info(&self, coord: Coord<N>) -> Option<CellInfo>;

    /// If true, king cannot move to destination.
    fn is_forbidden_for_king(&self, coord: Coord<N>) -> bool;

    /// If true, regular pieces cannot move to destination.
    fn is_forbidden_for_pieces(&self, coord: Coord<N>) -> bool;

    /// Return true if a piece or a special cell at the given position supports captures made by the given Player
    fn supports_capture(&self, coord: Coord<N>, player: Player) -> bool {
        let is_empty = match self.pieces()[coord] {
            Some(Piece::King) if !self.rules().king_is_armed => false,
            Some(piece) if piece.side() == player => return true,
            Some(_) => false,
            None => true,
        };
        let special = match self.cell_info(coord) {
            Some(CellInfo::Fort) => self.rules().fort_capture,
            Some(CellInfo::Castle) => self.rules().castle_capture,
            _ => SpecialCapture::Never,
        };
        match special {
            SpecialCapture::Never => false,
            SpecialCapture::Always => true,
            SpecialCapture::WhenEmpty => is_empty,
        }
    }

    /// Check if destination is valid for given move
    ///
    /// It does not check if there are pieces in the way. Use is_available_move() to also check that.
    fn is_valid_destination(&self, mv: OrthogonalMove<Coord<N>>) -> bool {
        match self.pieces()[mv.start()] {
            Some(Piece::Attacker) | Some(Piece::Defender) => !self.is_forbidden_for_pieces(mv.end()),
            Some(Piece::King) => !self.is_forbidden_for_king(mv.end()),
            None => false,
        }
    }

    fn available_destinations_from<'a>(&'a self, coord: Coord<N>) -> Option<impl InternalIterator<Item = Coord<N>>> {
        let piece = self.pieces()[coord]?;
        let is_king = piece == Piece::King;

        Some(self.non_blocked_positions(coord).filter(move |&end| {
            if is_king {
                !self.is_forbidden_for_king(end)
            } else {
                !self.is_forbidden_for_pieces(end)
            }
        }))
    }

    fn available_moves_for_player<'a>(&'a self, player: Player) -> AvailableMoves<'a, Self, N> {
        AvailableMoves { board: self, player }
    }

    /// Return true if player can move at least one piece.
    fn has_available_move(&self, player: Player) -> bool {
        self.available_moves_for_player(player).next().is_some()
    }

    /// Remove the pieces captured by the piece that just moved to `coord` and return them.
    fn capture_after_move(&mut self, coord: Coord<N>) -> Vec<(Coord<N>, Piece)> {
        let mut captured = vec![];
        let Some(piece) = self.pieces()[coord] else {
            return captured;
        };
        if piece == Piece::King && !self.rules().king_is_armed {
            return captured;
        }

        let player = piece.side();
        for direction in Orthogonal::clockwise() {
            let Some(target) = direction.translate(coord, 1) else {
                continue;
            };
            let is_captured = match self.pieces()[target] {
                Some(enemy) if enemy.side() == player => false,
                Some(Piece::King) => self.is_king_captured(target, direction),
                Some(_) => direction
                    .translate(target, 1)
                    .map_or(false, |support| self.supports_capture(support, player)),
                None => false,
            };
            if is_captured {
                captured.extend(self.remove_piece(target));
            }
        }

        if self.rules().shieldwall {
            for direction in Orthogonal::clockwise() {
                for target in self.shieldwall_captures(coord, direction, player) {
                    captured.extend(self.remove_piece(target));
                }
            }
        }
        captured
    }

    /// Remove piece from board and return it with its former position.
    fn remove_piece(&mut self, coord: Coord<N>) -> Option<(Coord<N>, Piece)> {
        self.pieces_mut()[coord].take().map(|piece| (coord, piece))
    }

    /// Return true if the king is captured by an attacker that moves to its side.
    ///
    /// The direction goes from the attacker to the king. The attacker does not need to be in the
    /// board, so bots can use it to predict captures.
    fn is_king_captured(&self, king: Coord<N>, direction: Orthogonal) -> bool {
        let is_castle = |pos| self.cell_info(pos) == Some(CellInfo::Castle);
        let near_castle = is_castle(king)
            || Orthogonal::clockwise()
                .filter_map(|dir| dir.translate(king, 1))
                .any(is_castle);

        let is_hostile = |dir: Orthogonal| {
            dir.translate(king, 1)
                .map_or(false, |pos| self.supports_capture(pos, Player::A))
        };
        if self.rules().king_capture == KingCapture::Surrounded || near_castle {
            Orthogonal::clockwise()
                .filter(|dir| *dir != direction.reverse())
                .all(is_hostile)
        } else {
            is_hostile(direction)
        }
    }

    /// Pieces captured by a shieldwall that starts in `coord` and goes along the given direction.
    ///
    /// The king can take part in the wall that is being captured, but it is not captured itself.
    fn shieldwall_captures(&self, coord: Coord<N>, direction: Orthogonal, player: Player) -> Vec<Coord<N>> {
        let Some(front) = front_of_edge(coord, direction) else {
            return vec![];
        };
        let owned_by = |pos: Coord<N>, side| self.pieces()[pos].map_or(false, |piece| piece.side() == side);

        let mut row = vec![];
        let mut pos = direction.translate(coord, 1);
        while let Some(target) = pos.filter(|&pos| owned_by(pos, player.other())) {
            if !front.translate(target, 1).map_or(false, |pos| owned_by(pos, player)) {
                return vec![];
            }
            row.push(target);
            pos = direction.translate(target, 1);
        }

        let is_bracket = |pos| owned_by(pos, player) || self.cell_info(pos) == Some(CellInfo::Fort);
        if row.len() < 2 || !pos.map_or(false, is_bracket) {
            return vec![];
        }
        row.retain(|&pos| self.pieces()[pos] != Some(Piece::King));
        row
    }

    /// Return true if attackers separate all defenders from the edge of the board.
    fn is_encircled(&self) -> bool {
        let mut visited = [[false; N]; N];
        let mut stack: Vec<Coord<N>> = vec![];
        for i in 0..N {
            for (x, y) in [(i, 0), (i, N - 1), (0, i), (N - 1, i)] {
                stack.push(Coord::<N>::from_xy(x, y));
            }
        }

        // Walk from the edges to the center until it finds the first defender
        while let Some(pos) = stack.pop() {
            let seen = &mut visited[pos.y()][pos.x()];
            if *seen {
                continue;
            }
            *seen = true;
            match self.pieces()[pos] {
                Some(Piece::Attacker) => continue,
                Some(_) => return false,
                None => stack.extend(Orthogonal::clockwise().filter_map(|dir| dir.translate(pos, 1))),
            }
        }
        true
    }

    /// Return true if the king is inside of an exit fort: it touches the edge of the board, has an
    /// empty cell to move to, and is surrounded by defenders that can never be captured.
    fn is_in_exit_fort(&self, king: Coord<N>) -> bool {
        let neighbors = |pos: Coord<N>| Orthogonal::clockwise().map(move |dir| dir.translate(pos, 1));
        let is_edge = neighbors(king).any(|side| side.is_none());
        let can_move = neighbors(king).flatten().any(|side| self.pieces()[side].is_none());
        if !is_edge || !can_move {
            return false;
        }

        // Find the cells that the king can reach and the walls around them
        let mut inside = [[false; N]; N];
        let mut walls = vec![];
        let mut stack = vec![king];
        while let Some(pos) = stack.pop() {
            if inside[pos.y()][pos.x()] {
                continue;
            }
            match self.pieces()[pos] {
                Some(Piece::Attacker) => return false,
                Some(Piece::Defender) => walls.push(pos),
                // They help to capture the walls
                _ if matches!(self.cell_info(pos), Some(CellInfo::Fort | CellInfo::Castle)) => return false,
                _ => {
                    inside[pos.y()][pos.x()] = true;
                    stack.extend(neighbors(pos).flatten());
                }
            }
        }

        // A capture needs attackers in two opposite sides. A defender beside a wall is enough to
        // protect it, even outside of the fort: it touches two walls, which protect it in return.
        let is_protected = |pos: Coord<N>, dir: Orthogonal| match dir.translate(pos, 1) {
            None => true,
            Some(side) => inside[side.y()][side.x()] || self.pieces()[side] == Some(Piece::Defender),
        };
        walls.iter().all(|&pos| {
            [Orthogonal::Top, Orthogonal::Right]
                .iter()
                .all(|dir| is_protected(pos, *dir) || is_protected(pos, dir.reverse()))
        })
    }
}

/// If `coord` is in an edge parallel to `direction`, return the direction that points to the center
/// of the board.
fn front_of_edge<const N: usize>(coord: Coord<N>, direction: Orthogonal) -> Option<Orthogonal> {
    match direction {
        Orthogonal::Left | Orthogonal::Right if coord.y() == 0 => Some(Orthogonal::Top),
        Orthogonal::Left | Orthogonal::Right if coord.y() == N - 1 => Some(Orthogonal::Bottom),
        Orthogonal::Top | Orthogonal::Bottom if coord.x() == 0 => Some(Orthogonal::Right),
        Orthogonal::Top | Orthogonal::Bottom if coord.x() == N - 1 => Some(Orthogonal::Left),
        _ => None,
    }
}

#[derive(Debug)]
pub struct AvailableMoves<'a, B, const N: usize> {
    player: Player,
    board: &'a B,
}

impl<'a, const N: usize, B: BoardWithRules<N>> InternalIterator for AvailableMoves<'a, B, N> {
    type Item = OrthogonalMove<Coord<N>>;

    fn try_for_each<R, F>(self, mut f: F) -> ControlFlow<R>
    where
        F: FnMut(Self::Item) -> ControlFlow<R>,
    {
        for (start, piece) in self.board.pieces().items() {
            if piece.filter(|piece| piece.side() == self.player).is_some() {
                if let Some(ends) = self.board.available_destinations_from(start) {
                    ends.try_for_each(|end| f(OrthogonalMove::try_new(start, end).unwrap()))?;
                }
            }
        }
        ControlFlow::Continue(())
    }
}
