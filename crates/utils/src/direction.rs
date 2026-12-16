use std::{cmp::Ordering, ops::Neg};

pub type PositionVirtual = (isize, isize);

pub trait Direction: Sized + Copy {
    type All: AsRef<[Self]> + IntoIterator<Item = Self>;
    const ALL: Self::All;

    fn dydx(&self, distance: usize) -> PositionVirtual;
    fn all() -> &'static [Self];

    fn add(&self, pos: &PositionVirtual, distance: usize) -> PositionVirtual {
        let (dy, dx) = self.dydx(distance);
        (pos.0 + dy, pos.1 + dx)
    }

    fn add_unsigned(&self, pos: &(usize, usize), distance: usize) -> PositionVirtual {
        let (dy, dx) = self.dydx(distance);
        (pos.0 as isize + dy, pos.1 as isize + dx)
    }

    fn iter() -> <<Self as Direction>::All as IntoIterator>::IntoIter {
        Self::ALL.into_iter()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CardinalDirection {
    North,
    South,
    East,
    West,
}

impl Direction for CardinalDirection {
    type All = [CardinalDirection; 4];
    const ALL: Self::All = [
        CardinalDirection::North,
        CardinalDirection::East,
        CardinalDirection::South,
        CardinalDirection::West,
    ];

    fn all() -> &'static [Self] {
        &Self::ALL
    }

    fn dydx(&self, distance: usize) -> PositionVirtual {
        let distance = distance as isize;
        match self {
            Self::North => (distance.neg(), 0),
            Self::South => (distance, 0),
            Self::East => (0, distance),
            Self::West => (0, distance.neg()),
        }
    }
}

impl CardinalDirection {
    pub fn from_diff(diff: PositionVirtual) -> Option<Self> {
        match diff {
            (0, 0) => None,
            (0, x) if x > 0 => Some(Self::East),
            (0, x) if x < 0 => Some(Self::West),
            (y, 0) if y > 0 => Some(Self::South),
            (y, 0) if y < 0 => Some(Self::North),
            _ => None,
        }
    }

    pub fn from_cmp(y_cmp: Ordering, x_cmp: Ordering) -> Option<Self> {
        match (y_cmp, x_cmp) {
            (Ordering::Less, Ordering::Equal) => Some(Self::North),
            (Ordering::Greater, Ordering::Equal) => Some(Self::South),
            (Ordering::Equal, Ordering::Less) => Some(Self::West),
            (Ordering::Equal, Ordering::Greater) => Some(Self::East),
            _ => None,
        }
    }

    pub fn is_180(&self, other: &Self) -> bool {
        match self {
            Self::North => other == &Self::South,
            Self::South => other == &Self::North,
            Self::East => other == &Self::West,
            Self::West => other == &Self::East,
        }
    }

    pub fn is_90cw(&self, other: &Self) -> bool {
        match self {
            Self::North => other == &Self::East,
            Self::South => other == &Self::West,
            Self::East => other == &Self::South,
            Self::West => other == &Self::North,
        }
    }

    pub fn is_90ccw(&self, other: &Self) -> bool {
        match self {
            Self::North => other == &Self::West,
            Self::South => other == &Self::East,
            Self::East => other == &Self::North,
            Self::West => other == &Self::South,
        }
    }

    pub fn rotate_180(&self) -> Self {
        match self {
            Self::North => Self::South,
            Self::South => Self::North,
            Self::East => Self::West,
            Self::West => Self::East,
        }
    }

    pub fn pairs() -> [(Self, Self); 6] {
        [
            (CardinalDirection::North, CardinalDirection::East),
            (CardinalDirection::North, CardinalDirection::South),
            (CardinalDirection::North, CardinalDirection::West),
            (CardinalDirection::East, CardinalDirection::South),
            (CardinalDirection::East, CardinalDirection::West),
            (CardinalDirection::South, CardinalDirection::West),
        ]
    }
}

impl std::fmt::Display for CardinalDirection {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let x = match self {
            Self::North => "N",
            Self::South => "S",
            Self::East => "E",
            Self::West => "W",
        };
        write!(f, "{}", x)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CardinalConnection {
    Horizontal,
    Vertical,
    CornerNorthEast,
    CornerNorthWest,
    CornerSouthEast,
    CornerSouthWest,
}

impl CardinalConnection {
    pub const ALL: [Self; 6] = [
        Self::Horizontal,
        Self::Vertical,
        Self::CornerNorthEast,
        Self::CornerNorthWest,
        Self::CornerSouthEast,
        Self::CornerSouthWest,
    ];

    pub fn first(&self) -> CardinalDirection {
        use CardinalConnection::*;
        use CardinalDirection::*;
        match self {
            Vertical | CornerNorthEast | CornerNorthWest => North,
            Horizontal | CornerSouthEast => East,
            CornerSouthWest => South,
        }
    }

    pub fn second(&self) -> CardinalDirection {
        use CardinalConnection::*;
        use CardinalDirection::*;
        match self {
            Horizontal | CornerNorthWest | CornerSouthWest => West,
            Vertical | CornerSouthEast => South,
            CornerNorthEast => East,
        }
    }

    pub fn possible(dir: CardinalDirection) -> [CardinalConnection; 3] {
        use CardinalConnection::*;
        match dir {
            CardinalDirection::North => [Vertical, CornerNorthEast, CornerNorthWest],
            CardinalDirection::South => [Vertical, CornerSouthEast, CornerSouthWest],
            CardinalDirection::East => [Horizontal, CornerNorthEast, CornerSouthEast],
            CardinalDirection::West => [Horizontal, CornerNorthWest, CornerSouthWest],
        }
    }

    pub fn has(&self, dir: CardinalDirection) -> bool {
        use CardinalConnection::*;
        use CardinalDirection::*;
        match (self, dir) {
            (Horizontal, East | West) => true,
            (Vertical, North | South) => true,
            (CornerNorthEast, North | East) => true,
            (CornerNorthWest, North | West) => true,
            (CornerSouthEast, South | East) => true,
            (CornerSouthWest, South | West) => true,
            _ => false,
        }
    }

    pub fn other_side(&self, side: CardinalDirection) -> Option<CardinalDirection> {
        use CardinalConnection::*;
        use CardinalDirection::*;
        match (self, side) {
            (Horizontal, East) => Some(West),
            (Horizontal, West) => Some(East),
            (Vertical, North) => Some(South),
            (Vertical, South) => Some(North),
            (CornerNorthEast, North) => Some(East),
            (CornerNorthEast, East) => Some(North),
            (CornerNorthWest, North) => Some(West),
            (CornerNorthWest, West) => Some(North),
            (CornerSouthEast, South) => Some(East),
            (CornerSouthEast, East) => Some(South),
            (CornerSouthWest, South) => Some(West),
            (CornerSouthWest, West) => Some(South),
            _ => None,
        }
    }

    pub fn from_neighbor_positions(
        pos: (usize, usize),
        first: (usize, usize),
        second: (usize, usize),
    ) -> Option<Self> {
        let y = (first.0 as isize - pos.0 as isize) + (second.0 as isize - pos.0 as isize);
        let x = (first.1 as isize - pos.1 as isize) + (second.1 as isize - pos.1 as isize);

        match (y, x) {
            (0, 0) if first.0 == pos.0 => Some(Self::Horizontal),
            (0, 0) => Some(Self::Vertical),
            (1, 1) => Some(Self::CornerSouthEast),
            (1, -1) => Some(Self::CornerSouthWest),
            (-1, 1) => Some(Self::CornerNorthEast),
            (-1, -1) => Some(Self::CornerNorthWest),
            _ => None,
        }
    }
}

impl TryFrom<[CardinalDirection; 2]> for CardinalConnection {
    type Error = ();

    fn try_from(value: [CardinalDirection; 2]) -> Result<Self, Self::Error> {
        use CardinalDirection::*;
        match value {
            [North, East] | [East, North] => Ok(CardinalConnection::CornerNorthEast),
            [North, South] | [South, North] => Ok(CardinalConnection::Vertical),
            [North, West] | [West, North] => Ok(CardinalConnection::CornerNorthWest),
            [East, South] | [South, East] => Ok(CardinalConnection::CornerSouthEast),
            [East, West] | [West, East] => Ok(CardinalConnection::Horizontal),
            [South, West] | [West, South] => Ok(CardinalConnection::CornerSouthWest),
            _ => Err(()),
        }
    }
}

impl TryFrom<(CardinalDirection, CardinalDirection)> for CardinalConnection {
    type Error = ();

    fn try_from(value: (CardinalDirection, CardinalDirection)) -> Result<Self, Self::Error> {
        Self::try_from([value.0, value.1])
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum OrdinalDirection {
    North,
    NorthEast,
    East,
    SouthEast,
    South,
    SouthWest,
    West,
    NorthWest,
}

impl Direction for OrdinalDirection {
    type All = [Self; 8];
    const ALL: Self::All = [
        Self::North,
        Self::NorthEast,
        Self::East,
        Self::SouthEast,
        Self::South,
        Self::SouthWest,
        Self::West,
        Self::NorthWest,
    ];

    fn all() -> &'static [Self] {
        &Self::ALL
    }

    fn dydx(&self, distance: usize) -> PositionVirtual {
        let distance = distance as isize;
        let dy = match self {
            Self::North | Self::NorthEast | Self::NorthWest => distance.neg(),
            Self::East | Self::West => 0,
            _ => distance,
        };
        let dx = match self {
            Self::West | Self::SouthWest | Self::NorthWest => distance.neg(),
            Self::North | Self::South => 0,
            _ => distance,
        };
        (dy, dx)
    }
}

impl OrdinalDirection {
    pub fn from_diff(diff: PositionVirtual) -> Option<Self> {
        match diff {
            (0, 0) => None,
            (0, x) if x > 0 => Some(Self::East),
            (0, x) if x < 0 => Some(Self::West),
            (y, 0) if y > 0 => Some(Self::South),
            (y, 0) if y < 0 => Some(Self::North),
            (y, x) if y > 0 && x > 0 => Some(Self::SouthEast),
            (y, x) if y > 0 && x < 0 => Some(Self::SouthWest),
            (y, x) if y < 0 && x > 0 => Some(Self::NorthEast),
            (y, x) if y < 0 && x < 0 => Some(Self::NorthWest),
            _ => None,
        }
    }
}
