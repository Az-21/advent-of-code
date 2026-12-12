//! Zero-based 2D matrix coordinates with checked arithmetic and distance helpers.

use std::fmt;

use crate::matrix::direction::Direction;
use crate::matrix::direction::Direction8;

/// Zero-based `(row, column)` position in a two-dimensional matrix.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[expect(
    clippy::exhaustive_structs,
    reason = "A 2D matrix coordinate permanently consists of row and column"
)]
pub struct Coordinate {
    /// Zero-based row index (increasing downward).
    pub row: usize,
    /// Zero-based column index (increasing rightward).
    pub column: usize,
}

impl Coordinate {
    /// Top-left origin coordinate `(0, 0)`.
    pub const ORIGIN: Self = Self { row: 0, column: 0 };

    /// Creates a coordinate at `(row, column)`.
    #[must_use]
    pub const fn new(row: usize, column: usize) -> Self {
        Self { row, column }
    }

    /// Returns the coordinate as a `(row, column)` tuple.
    #[must_use]
    pub const fn as_tuple(self) -> (usize, usize) {
        (self.row, self.column)
    }

    /// Steps one cell in `direction`, returning `None` if either index would underflow `0` or overflow `usize::MAX`.
    #[must_use]
    pub const fn checked_step(self, direction: Direction) -> Option<Self> {
        self.checked_step_by(direction, 1)
    }

    /// Steps `steps` cells in `direction`, returning `None` if either index would underflow `0` or overflow `usize::MAX`.
    #[must_use]
    pub const fn checked_step_by(self, direction: Direction, steps: usize) -> Option<Self> {
        match direction {
            Direction::Up => match self.row.checked_sub(steps) {
                Some(row) => Some(Self {
                    row,
                    column: self.column,
                }),
                None => None,
            },
            Direction::Right => match self.column.checked_add(steps) {
                Some(column) => Some(Self {
                    row: self.row,
                    column,
                }),
                None => None,
            },
            Direction::Down => match self.row.checked_add(steps) {
                Some(row) => Some(Self {
                    row,
                    column: self.column,
                }),
                None => None,
            },
            Direction::Left => match self.column.checked_sub(steps) {
                Some(column) => Some(Self {
                    row: self.row,
                    column,
                }),
                None => None,
            },
        }
    }

    /// Steps one cell in an eight-way compass `direction`, returning `None` on underflow or overflow.
    #[must_use]
    pub const fn checked_step8(self, direction: Direction8) -> Option<Self> {
        self.checked_step8_by(direction, 1)
    }

    /// Steps `steps` cells in an eight-way compass `direction`, returning `None` on underflow or overflow.
    #[must_use]
    pub const fn checked_step8_by(self, direction: Direction8, steps: usize) -> Option<Self> {
        let row = match direction {
            Direction8::North | Direction8::NorthEast | Direction8::NorthWest => {
                self.row.checked_sub(steps)
            }
            Direction8::South | Direction8::SouthEast | Direction8::SouthWest => {
                self.row.checked_add(steps)
            }
            Direction8::East | Direction8::West => Some(self.row),
        };
        let column = match direction {
            Direction8::NorthEast | Direction8::East | Direction8::SouthEast => {
                self.column.checked_add(steps)
            }
            Direction8::SouthWest | Direction8::West | Direction8::NorthWest => {
                self.column.checked_sub(steps)
            }
            Direction8::North | Direction8::South => Some(self.column),
        };
        match (row, column) {
            (Some(row), Some(column)) => Some(Self { row, column }),
            _ => None,
        }
    }

    /// Applies a signed `(row_delta, column_delta)` offset, returning `None` on underflow or overflow.
    #[must_use]
    pub const fn checked_offset(self, row_delta: isize, column_delta: isize) -> Option<Self> {
        let Some(row) = self.row.checked_add_signed(row_delta) else {
            return None;
        };
        let Some(column) = self.column.checked_add_signed(column_delta) else {
            return None;
        };
        Some(Self { row, column })
    }

    /// Iterates over valid four-way cardinal neighbors in clockwise order starting from `Up`, skipping underflow or overflow coordinates.
    pub fn neighbors4(self) -> impl Iterator<Item = Self> {
        Direction::ALL
            .into_iter()
            .filter_map(move |direction| self.checked_step(direction))
    }

    /// Iterates over valid eight-way compass neighbors in clockwise order starting from `North`, skipping underflow or overflow coordinates.
    pub fn neighbors8(self) -> impl Iterator<Item = Self> {
        Direction8::ALL
            .into_iter()
            .filter_map(move |direction| self.checked_step8(direction))
    }

    /// Returns the Manhattan (`L1`) distance between `self` and `other`, saturating at `usize::MAX`.
    #[must_use]
    pub const fn manhattan_distance(self, other: Self) -> usize {
        self.row
            .abs_diff(other.row)
            .saturating_add(self.column.abs_diff(other.column))
    }

    /// Returns the Chebyshev (`L-infinity`) distance between `self` and `other`.
    #[must_use]
    pub fn chebyshev_distance(self, other: Self) -> usize {
        self.row
            .abs_diff(other.row)
            .max(self.column.abs_diff(other.column))
    }

    /// Returns the squared Euclidean distance between `self` and `other`, or `None` if it overflows `usize`.
    #[must_use]
    pub const fn squared_distance(self, other: Self) -> Option<usize> {
        let row_diff = self.row.abs_diff(other.row);
        let column_diff = self.column.abs_diff(other.column);
        let Some(row_squared) = row_diff.checked_mul(row_diff) else {
            return None;
        };
        let Some(column_squared) = column_diff.checked_mul(column_diff) else {
            return None;
        };
        row_squared.checked_add(column_squared)
    }
}

impl From<(usize, usize)> for Coordinate {
    fn from((row, column): (usize, usize)) -> Self {
        Self::new(row, column)
    }
}

impl From<Coordinate> for (usize, usize) {
    fn from(coordinate: Coordinate) -> Self {
        coordinate.as_tuple()
    }
}

impl fmt::Display for Coordinate {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "({}, {})", self.row, self.column)
    }
}

#[cfg(test)]
mod tests;
