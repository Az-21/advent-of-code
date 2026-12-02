use anyhow::Result;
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
fn solves_example_part_one() -> Result<()> {
    let input = solver::parse(EXAMPLE)?;
    let answer = solver::part_one(&input)?;
    anyhow::ensure!(answer == 186_276, "example part 1 product was {answer}");
    Ok(())
}

#[test]
fn solves_example_part_two() -> Result<()> {
    let input = solver::parse(EXAMPLE)?;
    let answer = solver::part_two(&input)?;
    anyhow::ensure!(answer == 193_050, "example part 2 product was {answer}");
    Ok(())
}

#[test]
#[ignore = "requires local puzzle input"]
fn runs_against_local_input() -> Result<()> {
    let puzzle = PuzzleId::try_new(2026, 1)?;
    let raw = input::read_input(puzzle)?;
    let input = solver::parse(&raw)?;
    solver::part_one(&input)?;
    solver::part_two(&input)?;
    Ok(())
}
