use common::PuzzleId;
use common::input;

use crate::solver;

const EXAMPLE: &str = "
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

#[test]
fn solves_example_part_one() {
    let input = solver::parse(EXAMPLE).expect("example input should parse");
    let answer = solver::part_one(&input).expect("example part 1 should solve");
    assert_eq!(answer, 186_276, "example part 1 product should match");
}

#[test]
fn solves_example_part_two() {
    let input = solver::parse(EXAMPLE).expect("example input should parse");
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
    let input = solver::parse(&raw).expect("local puzzle input should parse");
    let _part_one = solver::part_one(&input).expect("local part 1 should solve");
    let _part_two = solver::part_two(&input);
}
