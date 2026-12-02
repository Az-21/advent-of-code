//! Advent of Code 2026 day 01 solution binary.

mod solver;

use anyhow::Result;
use common::Part;
use common::PuzzleId;
use common::Runner;

fn main() -> Result<()> {
    let puzzle = PuzzleId::try_new(2026, 1)?;
    let Some(mut runner) = Runner::from_env(puzzle)? else {
        return Ok(());
    };
    let raw = runner.read_input()?;
    let input = runner.try_parse(|| solver::parse(&raw))?;
    runner.try_part(Part::One, || solver::part_one(&input))?;
    runner.try_part(Part::Two, || solver::part_two(&input))?;
    Ok(())
}
