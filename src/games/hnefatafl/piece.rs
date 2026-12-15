use crate::{board::Player, util::square_grid::DisplayChar};

/// Piece types
#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash)]
pub enum Piece {
    King,
    Attacker,
    Defender,
}

impl Piece {
    /// Return true if piece is friendly to other.
    pub fn is_friendly(&self, other: Piece) -> bool {
        match (self, other) {
            (Self::Attacker, Self::Attacker)
            | (Self::Defender, Self::Defender)
            | (Self::Defender, Self::King)
            | (Self::King, Self::Defender) => true,
            _ => false,
        }
    }

    /// Return the side the piece belongs to.
    ///
    /// By convention, attacker pieces are Player::A and defending pieces (and the king) are Player::B
    pub fn side(&self) -> Player {
        match self {
            Self::Defender | Self::King => Player::B,
            Self::Attacker => Player::A,
        }
    }

    /// Query if Piece is king.
    pub fn is_king(&self) -> bool {
        *self == Self::King
    }
}

impl From<Piece> for Player {
    fn from(value: Piece) -> Self {
        match value {
            Piece::Attacker => Player::A,
            Piece::Defender | Piece::King => Player::B,
        }
    }
}

impl DisplayChar for Piece {
    fn display_char(&self) -> char {
        match self {
            Piece::King => 'K',
            Piece::Attacker => '*',
            Piece::Defender => 'o',
        }
    }
}
