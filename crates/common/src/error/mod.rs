//! Shared error types for Advent of Code utilities.

use std::io;
use std::path::PathBuf;

use thiserror::Error;

use crate::runner::Part;

/// Errors returned when constructing a [`crate::PuzzleId`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
#[non_exhaustive]
pub enum PuzzleIdError {
    /// The year predates the first Advent of Code event in 2015.
    #[error("invalid Advent of Code year {year}: expected {min_year} or later")]
    YearOutOfRange {
        /// Supplied year value.
        year: u16,
        /// Minimum supported year.
        min_year: u16,
    },
    /// The day is outside the valid range 1..=25.
    #[error("invalid Advent of Code day {day}: expected a value in 1..=25")]
    DayOutOfRange {
        /// Supplied day value.
        day: u8,
    },
}

/// Errors returned when locating or reading puzzle input files.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum InputError {
    /// Failed to read the current working directory.
    #[error("failed to determine current working directory")]
    CurrentDir {
        /// Underlying I/O error.
        #[source]
        source: io::Error,
    },
    /// Failed to locate the workspace root from the starting directory.
    #[error("failed to locate workspace root starting from `{}`", start_dir.display())]
    WorkspaceRootNotFound {
        /// Starting directory used for the upward search.
        start_dir: PathBuf,
    },
    /// The expected puzzle input file does not exist on disk.
    #[error(
        "puzzle input file not found at `{}`; save your personal input there or pass `--input <path>`",
        path.display()
    )]
    NotFound {
        /// Missing file path.
        path: PathBuf,
    },
    /// Failed to read the puzzle input file.
    #[error("failed to read puzzle input from `{}`", path.display())]
    Read {
        /// Path that could not be read.
        path: PathBuf,
        /// Underlying I/O error.
        #[source]
        source: io::Error,
    },
}

/// Errors returned while configuring or running a day binary.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum RunnerError {
    /// Invalid command-line arguments passed to a day binary.
    #[error("invalid arguments: {message}")]
    InvalidArgs {
        /// Explanation of the argument error.
        message: String,
    },
    /// Input loading failed before solving could begin.
    #[error(transparent)]
    Input(#[from] InputError),
    /// Parsing the puzzle input failed.
    #[error("failed to parse puzzle input: {message}")]
    Parse {
        /// Display-formatted error from the puzzle parser.
        message: String,
    },
    /// Solving a specific puzzle part failed.
    #[error("failed to solve {part}: {message}")]
    Solve {
        /// Part that failed.
        part: Part,
        /// Display-formatted error from the solver.
        message: String,
    },
    /// Writing output to the target stream failed.
    #[error("failed to write runner output")]
    Output {
        /// Underlying I/O error.
        #[source]
        source: io::Error,
    },
}

#[cfg(test)]
mod tests;
