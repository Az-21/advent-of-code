use std::path::PathBuf;

use crate::error::InputError;
use crate::error::MatrixError;
use crate::error::PuzzleIdError;
use crate::error::RunnerError;
use crate::runner::Part;

#[test]
fn puzzle_id_error_formats_clear_messages() {
    let year_err = PuzzleIdError::YearOutOfRange {
        year: 2014,
        min_year: 2015,
    };
    assert_eq!(
        year_err.to_string(),
        "invalid Advent of Code year 2014: expected 2015 or later",
        "year error message should report both the invalid value and minimum year"
    );

    let day_err = PuzzleIdError::DayOutOfRange { day: 26 };
    assert_eq!(
        day_err.to_string(),
        "invalid Advent of Code day 26: expected a value in 1..=25",
        "day error message should report the invalid day and valid range"
    );
}

#[test]
fn input_not_found_error_mentions_path_and_override_flag() {
    let err = InputError::NotFound {
        path: PathBuf::from("inputs/2026/day01.txt"),
    };
    let rendered = err.to_string();
    assert!(
        rendered.contains("inputs/2026/day01.txt"),
        "missing input message should include the expected path: {rendered}"
    );
    assert!(
        rendered.contains("--input"),
        "missing input message should tell callers about the --input override: {rendered}"
    );
}

#[test]
fn runner_solve_error_includes_part_and_cause() {
    let err = RunnerError::Solve {
        part: Part::Two,
        message: String::from("overflowed counter"),
    };
    assert_eq!(
        err.to_string(),
        "failed to solve part 2: overflowed counter",
        "runner solve error should include the failing part and solver message"
    );
}

#[test]
fn matrix_errors_format_context_clearly() {
    let ragged = MatrixError::RaggedRows {
        expected_columns: 4,
        row: 2,
        actual_columns: 3,
    };
    assert_eq!(
        ragged.to_string(),
        "ragged matrix row 2: expected 4 columns, found 3",
        "ragged row error should report row index and column counts"
    );

    let out_of_bounds = MatrixError::OutOfBounds {
        row: 5,
        column: 1,
        rows: 5,
        columns: 4,
    };
    assert_eq!(
        out_of_bounds.to_string(),
        "coordinate (5, 1) is out of bounds for 5x4 matrix",
        "out-of-bounds error should report coordinate and matrix shape"
    );
}
