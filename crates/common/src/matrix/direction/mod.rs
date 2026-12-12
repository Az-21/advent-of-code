//! Cardinal and eight-way compass directions for two-dimensional matrices.

use std::fmt;

/// Four cardinal movement directions in a row-major 2D matrix.
///
/// Row indices increase downward (`Down`/`South`) and column indices increase rightward (`Right`/`East`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[expect(
    clippy::exhaustive_enums,
    reason = "Cardinal 2D matrix directions form a fixed four-way set"
)]
pub enum Direction {
    /// Negative row direction (`-1, 0`), also known as north.
    Up,
    /// Positive column direction (`0, +1`), also known as east.
    Right,
    /// Positive row direction (`+1, 0`), also known as south.
    Down,
    /// Negative column direction (`0, -1`), also known as west.
    Left,
}

impl Direction {
    /// All four cardinal directions in clockwise order starting from [`Direction::Up`].
    pub const ALL: [Self; 4] = [Self::Up, Self::Right, Self::Down, Self::Left];

    /// Alias for [`Direction::Up`].
    pub const NORTH: Self = Self::Up;

    /// Alias for [`Direction::Right`].
    pub const EAST: Self = Self::Right;

    /// Alias for [`Direction::Down`].
    pub const SOUTH: Self = Self::Down;

    /// Alias for [`Direction::Left`].
    pub const WEST: Self = Self::Left;

    /// Returns the signed `(row_delta, column_delta)` step offset for one cell in this direction.
    #[must_use]
    pub const fn delta(self) -> (isize, isize) {
        match self {
            Self::Up => (-1, 0),
            Self::Right => (0, 1),
            Self::Down => (1, 0),
            Self::Left => (0, -1),
        }
    }

    /// Returns the direction obtained by rotating 90 degrees clockwise.
    #[must_use]
    pub const fn turn_right(self) -> Self {
        match self {
            Self::Up => Self::Right,
            Self::Right => Self::Down,
            Self::Down => Self::Left,
            Self::Left => Self::Up,
        }
    }

    /// Returns the direction obtained by rotating 90 degrees counter-clockwise.
    #[must_use]
    pub const fn turn_left(self) -> Self {
        match self {
            Self::Up => Self::Left,
            Self::Right => Self::Up,
            Self::Down => Self::Right,
            Self::Left => Self::Down,
        }
    }

    /// Returns the opposite direction (180-degree turn).
    #[must_use]
    pub const fn opposite(self) -> Self {
        match self {
            Self::Up => Self::Down,
            Self::Right => Self::Left,
            Self::Down => Self::Up,
            Self::Left => Self::Right,
        }
    }

    /// Returns whether this direction moves along columns (`Left` or `Right`).
    #[must_use]
    pub const fn is_horizontal(self) -> bool {
        matches!(self, Self::Left | Self::Right)
    }

    /// Returns whether this direction moves along rows (`Up` or `Down`).
    #[must_use]
    pub const fn is_vertical(self) -> bool {
        matches!(self, Self::Up | Self::Down)
    }

    /// Parses an arrow character (`^`, `>`, `v`, `V`, `<`) into a [`Direction`].
    #[must_use]
    pub const fn from_arrow(ch: char) -> Option<Self> {
        match ch {
            '^' => Some(Self::Up),
            '>' => Some(Self::Right),
            'v' | 'V' => Some(Self::Down),
            '<' => Some(Self::Left),
            _ => None,
        }
    }

    /// Parses a compass character (`N`, `E`, `S`, `W`, case-insensitive) into a [`Direction`].
    #[must_use]
    pub const fn from_nesw(ch: char) -> Option<Self> {
        match ch {
            'N' | 'n' => Some(Self::Up),
            'E' | 'e' => Some(Self::Right),
            'S' | 's' => Some(Self::Down),
            'W' | 'w' => Some(Self::Left),
            _ => None,
        }
    }

    /// Parses an `U`/`R`/`D`/`L` character (case-insensitive) into a [`Direction`].
    #[must_use]
    pub const fn from_udlr(ch: char) -> Option<Self> {
        match ch {
            'U' | 'u' => Some(Self::Up),
            'R' | 'r' => Some(Self::Right),
            'D' | 'd' => Some(Self::Down),
            'L' | 'l' => Some(Self::Left),
            _ => None,
        }
    }

    /// Returns the arrow character (`^`, `>`, `v`, or `<`) representing this direction.
    #[must_use]
    pub const fn to_arrow(self) -> char {
        match self {
            Self::Up => '^',
            Self::Right => '>',
            Self::Down => 'v',
            Self::Left => '<',
        }
    }
}

impl fmt::Display for Direction {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let label = match self {
            Self::Up => "up",
            Self::Right => "right",
            Self::Down => "down",
            Self::Left => "left",
        };
        formatter.write_str(label)
    }
}

/// Eight compass movement directions (cardinal and diagonal) in a row-major 2D matrix.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[expect(
    clippy::exhaustive_enums,
    reason = "Compass 2D matrix directions form a fixed eight-way set"
)]
pub enum Direction8 {
    /// North (`-1, 0`).
    North,
    /// North-east (`-1, +1`).
    NorthEast,
    /// East (`0, +1`).
    East,
    /// South-east (`+1, +1`).
    SouthEast,
    /// South (`+1, 0`).
    South,
    /// South-west (`+1, -1`).
    SouthWest,
    /// West (`0, -1`).
    West,
    /// North-west (`-1, -1`).
    NorthWest,
}

impl Direction8 {
    /// All eight compass directions in clockwise order starting from [`Direction8::North`].
    pub const ALL: [Self; 8] = [
        Self::North,
        Self::NorthEast,
        Self::East,
        Self::SouthEast,
        Self::South,
        Self::SouthWest,
        Self::West,
        Self::NorthWest,
    ];

    /// The four cardinal directions in clockwise order starting from [`Direction8::North`].
    pub const CARDINALS: [Self; 4] = [Self::North, Self::East, Self::South, Self::West];

    /// The four diagonal directions in clockwise order starting from [`Direction8::NorthEast`].
    pub const DIAGONALS: [Self; 4] = [
        Self::NorthEast,
        Self::SouthEast,
        Self::SouthWest,
        Self::NorthWest,
    ];

    /// Converts a four-way [`Direction`] into the corresponding [`Direction8`].
    #[must_use]
    pub const fn from_direction(direction: Direction) -> Self {
        match direction {
            Direction::Up => Self::North,
            Direction::Right => Self::East,
            Direction::Down => Self::South,
            Direction::Left => Self::West,
        }
    }

    /// Converts this direction to a four-way [`Direction`] if it is cardinal.
    #[must_use]
    pub const fn as_cardinal(self) -> Option<Direction> {
        match self {
            Self::North => Some(Direction::Up),
            Self::East => Some(Direction::Right),
            Self::South => Some(Direction::Down),
            Self::West => Some(Direction::Left),
            Self::NorthEast | Self::SouthEast | Self::SouthWest | Self::NorthWest => None,
        }
    }

    /// Returns the signed `(row_delta, column_delta)` step offset for one cell in this direction.
    #[must_use]
    pub const fn delta(self) -> (isize, isize) {
        match self {
            Self::North => (-1, 0),
            Self::NorthEast => (-1, 1),
            Self::East => (0, 1),
            Self::SouthEast => (1, 1),
            Self::South => (1, 0),
            Self::SouthWest => (1, -1),
            Self::West => (0, -1),
            Self::NorthWest => (-1, -1),
        }
    }

    /// Returns the opposite direction (180-degree turn).
    #[must_use]
    pub const fn opposite(self) -> Self {
        match self {
            Self::North => Self::South,
            Self::NorthEast => Self::SouthWest,
            Self::East => Self::West,
            Self::SouthEast => Self::NorthWest,
            Self::South => Self::North,
            Self::SouthWest => Self::NorthEast,
            Self::West => Self::East,
            Self::NorthWest => Self::SouthEast,
        }
    }

    /// Returns the direction obtained by rotating 45 degrees clockwise.
    #[must_use]
    pub const fn rotate_clockwise_45(self) -> Self {
        match self {
            Self::North => Self::NorthEast,
            Self::NorthEast => Self::East,
            Self::East => Self::SouthEast,
            Self::SouthEast => Self::South,
            Self::South => Self::SouthWest,
            Self::SouthWest => Self::West,
            Self::West => Self::NorthWest,
            Self::NorthWest => Self::North,
        }
    }

    /// Returns the direction obtained by rotating 45 degrees counter-clockwise.
    #[must_use]
    pub const fn rotate_counter_clockwise_45(self) -> Self {
        match self {
            Self::North => Self::NorthWest,
            Self::NorthEast => Self::North,
            Self::East => Self::NorthEast,
            Self::SouthEast => Self::East,
            Self::South => Self::SouthEast,
            Self::SouthWest => Self::South,
            Self::West => Self::SouthWest,
            Self::NorthWest => Self::West,
        }
    }

    /// Returns the direction obtained by rotating 90 degrees clockwise.
    #[must_use]
    pub const fn rotate_clockwise_90(self) -> Self {
        self.rotate_clockwise_45().rotate_clockwise_45()
    }

    /// Returns the direction obtained by rotating 90 degrees counter-clockwise.
    #[must_use]
    pub const fn rotate_counter_clockwise_90(self) -> Self {
        self.rotate_counter_clockwise_45()
            .rotate_counter_clockwise_45()
    }

    /// Returns whether this direction is one of the four cardinal directions.
    #[must_use]
    pub const fn is_cardinal(self) -> bool {
        self.as_cardinal().is_some()
    }

    /// Returns whether this direction is one of the four diagonal directions.
    #[must_use]
    pub const fn is_diagonal(self) -> bool {
        !self.is_cardinal()
    }
}

impl From<Direction> for Direction8 {
    fn from(direction: Direction) -> Self {
        Self::from_direction(direction)
    }
}

impl fmt::Display for Direction8 {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let label = match self {
            Self::North => "north",
            Self::NorthEast => "north-east",
            Self::East => "east",
            Self::SouthEast => "south-east",
            Self::South => "south",
            Self::SouthWest => "south-west",
            Self::West => "west",
            Self::NorthWest => "north-west",
        };
        formatter.write_str(label)
    }
}

#[cfg(test)]
mod tests;
