use common::PuzzleId;
use common::input;

use crate::solver;

const EXAMPLE: &str = "example line 1\nexample line 2\n";

#[test]
fn solves_example_part_one() {
    let input = solver::parse(EXAMPLE);
    let answer = solver::part_one(&input);
    assert_eq!(
        answer, 2,
        "replace this assertion with the real part 1 example expectation"
    );
}

#[test]
fn solves_example_part_two() {
    let input = solver::parse(EXAMPLE);
    let answer = solver::part_two(&input);
    assert_eq!(
        answer, 0,
        "replace this assertion with the real part 2 example expectation"
    );
}

#[test]
#[ignore = "requires local puzzle input"]
fn runs_against_local_input() {
    let puzzle = PuzzleId::try_new(2026, 1).expect("puzzle id should be valid");
    let raw = input::read_input(puzzle).expect("local puzzle input should be readable");
    let input = solver::parse(&raw);
    let _part_one = solver::part_one(&input);
    let _part_two = solver::part_two(&input);
}
