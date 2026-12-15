use crate::util::square_grid::DisplayChar;

/// Enumeration used to describe the initial configuration of the board.
/// This is useful for UI to color the underlying pieces.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CellInfo {
    Fort,
    Attacker,
    Defender,
    Castle,
}

impl DisplayChar for CellInfo {
    fn display_char(&self) -> char {
        match self {
            CellInfo::Fort => 'x',
            CellInfo::Attacker => '*',
            CellInfo::Defender => 'o',
            CellInfo::Castle => 'X',
        }
    }
}
