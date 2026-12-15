use super::bits::BitIter;
use super::direction::{Direction, Directional};

/// A set of directions stored internally as a bitmask
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum DirectionSet {
    Mask(u8),
}

const DIRECTION_BITMASK: [u8; 8] = [
    0b00000001, // up
    0b00000010, // up-right
    0b00000100, // right
    0b00001000, // down-right
    0b00010000, // down
    0b00100000, // down-left
    0b01000000, // left
    0b10000000, // up-left
];

impl DirectionSet {
    /// Empty set of directions
    pub fn new(directions: impl IntoIterator<Item = Direction>) -> Self {
        let mut bitmask: u8 = 0;

        for direction in directions.into_iter() {
            bitmask |= Self::mask(direction)
        }
        DirectionSet::Mask(bitmask)
    }

    /// Return a set with a single element.
    pub fn single(direction: impl Into<Direction>) -> Self {
        DirectionSet::Mask(Self::mask(direction.into()))
    }

    /// Check if set contain direction
    pub fn contains(&self, direction: Direction) -> bool {
        let DirectionSet::Mask(bitmask) = self;
        (Self::mask(direction) & bitmask) != 0
    }

    /// Add direction to set
    pub fn insert(&mut self, direction: impl Into<Direction>) {
        match self {
            DirectionSet::Mask(bitmask) => {
                *bitmask |= Self::mask(direction.into());
            }
        }
    }

    // Return the bitmask associated with direction
    #[inline]
    fn mask(direction: Direction) -> u8 {
        DIRECTION_BITMASK[direction as u8 as usize]
    }
}

/// Iterate over the directions of a [DirectionSet] clockwise, starting from north.
#[derive(Debug)]
pub struct DirectionSetIter {
    bits: BitIter<u8>,
}

impl IntoIterator for DirectionSet {
    type Item = Direction;
    type IntoIter = DirectionSetIter;

    fn into_iter(self) -> Self::IntoIter {
        let DirectionSet::Mask(bitmask) = self;
        DirectionSetIter {
            bits: BitIter::new(bitmask),
        }
    }
}

impl Iterator for DirectionSetIter {
    type Item = Direction;

    fn next(&mut self) -> Option<Self::Item> {
        self.bits.next().and_then(|index| Direction::clockwise().nth(index))
    }
}
