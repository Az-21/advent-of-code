use std::path::PathBuf;

use crate::error::PuzzleIdError;
use crate::puzzle_id::PuzzleId;

#[test]
fn accepts_valid_year_and_day_bounds() {
    let first = PuzzleId::try_new(2015, 1).expect("2015 day 1 should be valid");
    assert_eq!(first.year(), 2015, "year getter should return 2015");
    assert_eq!(first.day(), 1, "day getter should return 1");
    assert_eq!(
        first.package_name(),
        "year2015",
        "package name should use yearYYYY format"
    );
    assert_eq!(
        first.binary_name(),
        "day01",
        "binary name should zero-pad single-digit days"
    );
    assert_eq!(
        first.input_relative_path(),
        PathBuf::from("inputs").join("2015").join("day01.txt"),
        "input path should follow inputs/<year>/day<dd>.txt"
    );
    assert_eq!(
        first.to_string(),
        "2015 day 01",
        "display format should zero-pad the day"
    );

    let last = PuzzleId::try_new(2026, 25).expect("2026 day 25 should be valid");
    assert_eq!(
        last.binary_name(),
        "day25",
        "two-digit days should format without extra padding"
    );
}

#[test]
fn rejects_out_of_range_year_and_day() {
    let year_err = PuzzleId::try_new(2014, 1).expect_err("year before 2015 must fail");
    assert_eq!(
        year_err,
        PuzzleIdError::YearOutOfRange {
            year: 2014,
            min_year: 2015,
        },
        "years before 2015 should produce YearOutOfRange"
    );

    let day_zero = PuzzleId::try_new(2026, 0).expect_err("day 0 must fail");
    assert_eq!(
        day_zero,
        PuzzleIdError::DayOutOfRange { day: 0 },
        "day 0 should produce DayOutOfRange"
    );

    let day_26 = PuzzleId::try_new(2026, 26).expect_err("day 26 must fail");
    assert_eq!(
        day_26,
        PuzzleIdError::DayOutOfRange { day: 26 },
        "day 26 should produce DayOutOfRange"
    );
}
