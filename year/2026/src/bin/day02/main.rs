//! Advent of Code 2026 day 02 solution binary.

mod solver;

use anyhow::Result;
use common::Part;
use common::PuzzleId;
use common::Runner;

fn main() -> Result<()> {
    let puzzle = PuzzleId::try_new(2026, 2)?;
    let Some(mut runner) = Runner::from_env(puzzle)? else {
        return Ok(());
    };
    let raw = runner.read_input()?;
    let input = runner.try_parse(|| solver::parse(&raw))?;
    runner.part(Part::One, || solver::part_one(&input))?;
    runner.part(Part::Two, || solver::part_two(&input))?;
    Ok(())
}
