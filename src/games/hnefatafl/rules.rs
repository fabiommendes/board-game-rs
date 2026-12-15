use crate::board::{Outcome, Player};

/// Does it capture against forts or castles?
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpecialCapture {
    Never,
    Always,
    WhenEmpty,
}

/// How many attackers are necessary to capture the king.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KingCapture {
    /// The king is captured between two attackers, like any other piece. In the castle or beside
    /// it, the king must be surrounded like in [KingCapture::Surrounded].
    Custodial,
    /// Attackers must occupy all four sides of the king. An empty castle replaces one of them.
    /// Since the edge of the board does not replace an attacker, the king is safe there.
    Surrounded,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rules {
    /// The king helps to capture attackers.
    pub king_is_armed: bool,
    pub king_can_return_to_castle: bool,
    pub king_capture: KingCapture,
    pub castle_capture: SpecialCapture,
    pub fort_capture: SpecialCapture,
    /// The king escapes by reaching a fort.
    pub escape_forts: bool,
    /// The king escapes by reaching any position in the edge of the board.
    pub escape_edges: bool,
    /// The king escapes by touching the edge of the board inside of a fort made of defenders that
    /// cannot be captured.
    pub exit_forts: bool,
    /// A row of two or more pieces along the edge is captured when it is bracketed at both ends and
    /// each piece has an enemy in front of it. Forts can be one of the brackets.
    pub shieldwall: bool,
    /// Attackers win if no defender has a path to the edge of the board.
    pub encirclement: bool,
    /// Result of the game when the same position happens for the third time.
    pub repetition: Outcome,
    pub starting_side: Player,
}

impl Default for Rules {
    fn default() -> Self {
        Self {
            king_is_armed: true,
            king_can_return_to_castle: true,
            king_capture: KingCapture::Custodial,
            castle_capture: SpecialCapture::WhenEmpty,
            fort_capture: SpecialCapture::Always,
            escape_forts: true,
            escape_edges: false,
            exit_forts: false,
            shieldwall: false,
            encirclement: true,
            repetition: Outcome::Draw,
            starting_side: Player::A,
        }
    }
}

impl Rules {
    /// Copenhagen rules, see <http://aagenielsen.dk/copenhagen_rules.php>.
    pub fn copenhagen() -> Self {
        Self {
            king_capture: KingCapture::Surrounded,
            exit_forts: true,
            shieldwall: true,
            repetition: Outcome::WonBy(Player::A),
            ..Self::default()
        }
    }
}
