use crate::{board::Player, util::coord::Coord};

/// Does it capture against forts or castles?
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpecialCapture {
    Never,
    Always,
    WhenEmpty,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ExclusivePositions<const N: usize> {
    None,
    Corners,
    Center,
    CornersAndCenter,
    Arbitrary(Vec<Coord<N, N>>),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rules<const N: usize> {
    pub king_is_armed: bool,
    pub king_can_return_to_castle: bool,
    pub attackers_to_capture_king: usize,
    pub castle_capture: SpecialCapture,
    pub fort_capture: SpecialCapture,
    pub escape_forts: bool,
    pub escape_edges: bool,
    pub starting_side: Player,
}

impl<const N: usize> Default for Rules<N> {
    fn default() -> Self {
        Self {
            king_is_armed: true,
            king_can_return_to_castle: true,
            attackers_to_capture_king: 2,
            castle_capture: SpecialCapture::WhenEmpty,
            fort_capture: SpecialCapture::Always,
            escape_forts: true,
            escape_edges: false,
            starting_side: Player::A,
        }
    }
}
