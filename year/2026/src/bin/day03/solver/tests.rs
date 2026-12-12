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

const PART_TWO_CASES: [(&str, usize); 8] = [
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
.#...
....#
.....
#....
...#.
",
        1,
    ),
    (
        "
..#..
.....
#...#
.....
..#..
",
        1,
    ),
    (
        "
....#..
.......
#......
.......
......#
.......
..#....
",
        1,
    ),
    (
        "
#..#..#
.......
.......
#..#..#
.......
.......
#..#..#
",
        6,
    ),
    (
        "
..#....
....#..
.#....#
...#...
#....#.
..#....
....#..
",
        6,
    ),
    (
        "
#.###
.##.#
##.##
.#.#.
.##.#
",
        5,
    ),
    (
        "
#######
#######
#######
#######
#######
#######
#######
",
        196,
    ),
];

#[test]
fn solves_example_part_two() -> Result<()> {
    for (raw, expected) in PART_TWO_CASES {
        let input = solver::parse(raw)?;
        let count = solver::part_two(&input);
        anyhow::ensure!(
            count == expected,
            "expected {expected} for:\n{raw}\ngot {count}"
        );
    }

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
