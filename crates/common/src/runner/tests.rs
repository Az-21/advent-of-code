use std::path::Path;

use crate::error::RunnerError;
use crate::puzzle_id::PuzzleId;
use crate::runner::Part;
use crate::runner::PartSelection;
use crate::runner::RunOptions;
use crate::runner::Runner;

fn to_args(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| String::from(*value)).collect()
}

#[test]
fn parses_valid_cli_options() {
    let options = RunOptions::from_args(to_args(&[
        "--part",
        "2",
        "--input",
        "custom.txt",
        "--no-timing",
    ]))
    .expect("valid flags should parse cleanly");

    assert_eq!(
        options.part(),
        PartSelection::Two,
        "--part 2 should select PartSelection::Two"
    );
    assert_eq!(
        options.input_path(),
        Some(Path::new("custom.txt")),
        "--input should store the provided path"
    );
    assert!(
        !options.show_timing(),
        "--no-timing should disable timing output"
    );
    assert!(
        !options.show_help(),
        "help flag should stay false unless requested"
    );
}

#[test]
fn rejects_invalid_cli_options() {
    let bad_part =
        RunOptions::from_args(to_args(&["--part", "3"])).expect_err("part 3 must be rejected");
    assert!(
        matches!(bad_part, RunnerError::InvalidArgs { .. }),
        "invalid part value should return RunnerError::InvalidArgs"
    );

    let unknown =
        RunOptions::from_args(to_args(&["--unknown"])).expect_err("unknown flag must be rejected");
    assert!(
        matches!(unknown, RunnerError::InvalidArgs { .. }),
        "unknown flag should return RunnerError::InvalidArgs"
    );
}

#[test]
fn runs_selected_parts_and_formats_output() {
    let puzzle = PuzzleId::try_new(2026, 1).expect("2026 day 1 should be valid");
    let mut options = RunOptions::new();
    options.set_show_timing(false);

    let mut buffer = Vec::new();
    let mut runner = Runner::new(puzzle, options, &mut buffer);
    let parsed = runner
        .parse(|| "1\n2\n3\n".lines().count())
        .expect("infallible parse should succeed");
    runner
        .part(Part::One, || parsed)
        .expect("part 1 should succeed");
    runner
        .part(Part::Two, || parsed.saturating_mul(2))
        .expect("part 2 should succeed");

    let output = String::from_utf8(buffer).expect("runner output should be valid UTF-8");
    assert_eq!(
        output, "=== Advent of Code 2026 day 01 ===\nPart 1: 3\nPart 2: 6\n",
        "runner should format header and both answers when timing is disabled"
    );
}

#[test]
fn skips_unselected_parts_and_reports_fallible_errors() {
    let puzzle = PuzzleId::try_new(2026, 1).expect("2026 day 1 should be valid");
    let mut options = RunOptions::new();
    options.set_part(PartSelection::One);
    options.set_show_timing(false);

    let mut buffer = Vec::new();
    let mut runner = Runner::new(puzzle, options.clone(), &mut buffer);
    let parse_err = runner
        .try_parse(|| -> Result<(), &'static str> { Err("unexpected token") })
        .expect_err("parse failure must propagate");
    assert!(
        matches!(parse_err, RunnerError::Parse { ref message } if message == "unexpected token"),
        "parse failure should return RunnerError::Parse, got: {parse_err}"
    );

    let mut runner = Runner::new(puzzle, options, &mut buffer);
    let solve_err = runner
        .try_part(Part::One, || -> Result<u64, &'static str> {
            Err("no path found")
        })
        .expect_err("part 1 failure must propagate");
    assert!(
        matches!(
            solve_err,
            RunnerError::Solve {
                part: Part::One,
                ref message,
            } if message == "no path found"
        ),
        "part 1 failure should return RunnerError::Solve for Part::One, got: {solve_err}"
    );

    runner
        .try_part(Part::Two, || -> Result<u64, &'static str> {
            Err("should not run")
        })
        .expect("unselected part 2 must be skipped without executing");
}
