use anyhow::Result;
use common::PuzzleId;
use common::input;

use crate::solver;

const PART_ONE_CASES: [(&str, usize); 9] = [
    (
        "
#...#
.....
.....
.....
#...#
",
        1,
    ),
    (
        "
.....
.....
.##..
.##..
.....
",
        1,
    ),
    (
        "
#.###
.##.#
##.##
.#.#.
.##.#
",
        1,
    ),
    (
        "
#..#
.##.
.##.
#..#
",
        2,
    ),
    (
        "
#...#
.....
..#.#
.....
#.#.#
",
        2,
    ),
    (
        "
#...#..
.......
..#...#
.......
#...#..
.......
..#...#
",
        2,
    ),
    (
        "
.##..
.##.#
.....
#.##.
..##.
",
        2,
    ),
    (
        "
#.#.#
.....
#.#.#
.....
#.#.#
",
        5,
    ),
    (
        "
#####
#####
#####
#####
#####
",
        30,
    ),
];

#[test]
fn solves_example_part_one() -> Result<()> {
    for (raw, expected) in PART_ONE_CASES {
        let input = solver::parse(raw)?;
        let count = solver::part_one(&input);
        anyhow::ensure!(
            count == expected,
            "expected {expected} for:\n{raw}\ngot {count}"
        );
    }

    Ok(())
}

#[test]
fn solves_placeholder_part_two() -> Result<()> {
    let input = solver::parse("#...#\n.....\n.....\n.....\n#...#")?;
    let answer = solver::part_two(&input);
    anyhow::ensure!(
        answer == 0,
        "expected placeholder part 2 answer 0, got {answer}"
    );
    Ok(())
}

#[test]
#[ignore = "requires local puzzle input"]
fn runs_against_local_input() -> Result<()> {
    let puzzle = PuzzleId::try_new(2026, 3)?;
    let raw = input::read_input(puzzle)?;
    let input = solver::parse(&raw)?;
    let _part_one = solver::part_one(&input);
    let _part_two = solver::part_two(&input);
    Ok(())
}
