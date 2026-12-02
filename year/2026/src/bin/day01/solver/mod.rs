//! Solver implementation for Advent of Code 2026 day 01.

/// Parsed input representation for 2026 day 01.
pub(crate) struct Input {
    lines: Vec<String>,
}

/// Parses raw puzzle text into a structured [`Input`].
pub(crate) fn parse(raw: &str) -> Input {
    let lines = raw.lines().map(str::to_owned).collect();
    Input { lines }
}

/// Solves part 1 for 2026 day 01.
pub(crate) fn part_one(input: &Input) -> usize {
    input.lines.len()
}

/// Solves part 2 for 2026 day 01.
pub(crate) fn part_two(_input: &Input) -> usize {
    0
}

#[cfg(test)]
mod tests;
