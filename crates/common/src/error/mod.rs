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

/// Errors returned when constructing or operating on a [`crate::Matrix`].
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[non_exhaustive]
pub enum MatrixError {
    /// Input text or row collection contained no rows.
    #[error("cannot construct a matrix from empty input")]
    EmptyInput,
    /// A row's column count differed from the first row.
    #[error("ragged matrix row {row}: expected {expected_columns} columns, found {actual_columns}")]
    RaggedRows {
        /// Expected column count established by the first row.
        expected_columns: usize,
        /// Zero-based index of the mismatched row.
        row: usize,
        /// Column count observed in `row`.
        actual_columns: usize,
    },
    /// Multiplying `rows * columns` overflowed `usize`.
    #[error("matrix dimensions {rows}x{columns} overflow usize")]
    DimensionOverflow {
        /// Requested row count.
        rows: usize,
        /// Requested column count.
        columns: usize,
    },
    /// Supplied flat buffer length did not match `rows * columns`.
    #[error("matrix data length {actual_len} does not match expected size {expected_len}")]
    SizeMismatch {
        /// Expected number of cells (`rows * columns`).
        expected_len: usize,
        /// Actual length of the provided data buffer.
        actual_len: usize,
    },
    /// A coordinate fell outside the matrix bounds.
    #[error("coordinate ({row}, {column}) is out of bounds for {rows}x{columns} matrix")]
    OutOfBounds {
        /// Requested row index.
        row: usize,
        /// Requested column index.
        column: usize,
        /// Matrix row count.
        rows: usize,
        /// Matrix column count.
        columns: usize,
    },
    /// A requested submatrix region extended outside the matrix bounds.
    #[error(
        "submatrix {height}x{width} at ({start_row}, {start_column}) exceeds {rows}x{columns} matrix"
    )]
    SubmatrixOutOfBounds {
        /// Top-left row of the requested submatrix.
        start_row: usize,
        /// Top-left column of the requested submatrix.
        start_column: usize,
        /// Requested submatrix height in rows.
        height: usize,
        /// Requested submatrix width in columns.
        width: usize,
        /// Source matrix row count.
        rows: usize,
        /// Source matrix column count.
        columns: usize,
    },
    /// Matrix operation received matrices with incompatible dimensions.
    #[error(
        "incompatible matrix dimensions {left_rows}x{left_columns} and {right_rows}x{right_columns}"
    )]
    DimensionMismatch {
        /// Left matrix row count.
        left_rows: usize,
        /// Left matrix column count.
        left_columns: usize,
        /// Right matrix row count.
        right_rows: usize,
        /// Right matrix column count.
        right_columns: usize,
    },
    /// Matrix-vector multiplication received a vector whose length did not match the matrix column count.
    #[error(
        "matrix-vector length mismatch: matrix has {columns} columns, vector has {vector_len} elements"
    )]
    VectorLengthMismatch {
        /// Matrix column count.
        columns: usize,
        /// Supplied vector length.
        vector_len: usize,
    },
    /// Operation required a square matrix (`rows == columns`).
    #[error("matrix operation requires a square matrix, found {rows}x{columns}")]
    NotSquare {
        /// Matrix row count.
        rows: usize,
        /// Matrix column count.
        columns: usize,
    },
    /// Parsing an individual matrix cell failed.
    #[error("failed to parse cell at ({row}, {column}): {message}")]
    InvalidCell {
        /// Row index of the invalid cell.
        row: usize,
        /// Column index of the invalid cell.
        column: usize,
        /// Reason the cell could not be parsed.
        message: String,
    },
}

#[cfg(test)]
mod tests;
