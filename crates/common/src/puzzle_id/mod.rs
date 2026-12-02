//! Strongly typed Advent of Code puzzle identifier.

use std::fmt;
use std::path::PathBuf;

use crate::error::PuzzleIdError;

/// First year Advent of Code was hosted.
pub const FIRST_YEAR: u16 = 2015;

/// First valid Advent of Code puzzle day.
pub const MIN_DAY: u8 = 1;

/// Last valid Advent of Code puzzle day.
pub const MAX_DAY: u8 = 25;

/// Validated year and day pair identifying a single Advent of Code puzzle.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PuzzleId {
    year: u16,
    day: u8,
}

impl PuzzleId {
    /// Creates a validated [`PuzzleId`] for the given `year` and `day`.
    ///
    /// # Errors
    ///
    /// Returns [`PuzzleIdError::YearOutOfRange`] if `year < 2015`, or [`PuzzleIdError::DayOutOfRange`] if `day` is outside `1..=25`.
    pub fn try_new(year: u16, day: u8) -> Result<Self, PuzzleIdError> {
        if year < FIRST_YEAR {
            return Err(PuzzleIdError::YearOutOfRange {
                year,
                min_year: FIRST_YEAR,
            });
        }
        if !(MIN_DAY..=MAX_DAY).contains(&day) {
            return Err(PuzzleIdError::DayOutOfRange { day });
        }
        Ok(Self { year, day })
    }

    /// Returns the puzzle year.
    #[must_use]
    pub fn year(self) -> u16 {
        self.year
    }

    /// Returns the puzzle day in `1..=25`.
    #[must_use]
    pub fn day(self) -> u8 {
        self.day
    }

    /// Returns the Cargo package name for this puzzle's year crate, such as `year2026`.
    #[must_use]
    pub fn package_name(self) -> String {
        format!("year{}", self.year)
    }

    /// Returns the Cargo binary target name for this day, such as `day01`.
    #[must_use]
    pub fn binary_name(self) -> String {
        format!("day{:02}", self.day)
    }

    /// Returns the workspace-relative path to this puzzle's personal input file.
    #[must_use]
    pub fn input_relative_path(self) -> PathBuf {
        PathBuf::from("inputs")
            .join(self.year.to_string())
            .join(format!("day{:02}.txt", self.day))
    }
}

impl fmt::Display for PuzzleId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{} Day {:02}", self.year, self.day)
    }
}

#[cfg(test)]
mod tests;
