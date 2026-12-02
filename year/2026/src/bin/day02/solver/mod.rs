use std::iter;

use anyhow::{Context as _, Result};

const SEQUENCE: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

/// Steps needed to move forward from `from` to `to`, wrapping around the sequence.
fn forward_step_distance(from: usize, to: usize) -> usize {
    if to > from {
        to.saturating_sub(from)
    } else {
        SEQUENCE.len().saturating_sub(from).saturating_add(to)
    }
}

fn parse_symbol(ch: char) -> Result<usize> {
    SEQUENCE
        .iter()
        .position(|&s| s == ch)
        .with_context(|| format!("unexpected waypoint color {ch:?}"))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Input {
    waypoints: Vec<usize>,
}

pub(crate) fn parse(raw: &str) -> Result<Input> {
    let line = raw.lines().next().unwrap_or_default();
    let waypoints = line.chars().map(parse_symbol).collect::<Result<_>>()?;
    Ok(Input { waypoints })
}

/// Total forward distance when visiting the waypoints in order, starting at 0.
pub(crate) fn traverse(input: &Input) -> usize {
    iter::once(&0)
        .chain(&input.waypoints)
        .zip(&input.waypoints)
        .map(|(&from, &to)| forward_step_distance(from, to))
        .sum()
}

/// Visiting order that maximizes total distance: color 0 first (a full rotation when repeated), then the remaining colors in descending order.
fn max_distance_order() -> impl Iterator<Item = usize> {
    iter::once(0).chain((1..SEQUENCE.len()).rev())
}

fn maximize_input(input: &Input) -> Input {
    let mut counts = [0_usize; SEQUENCE.len()];
    for &waypoint in &input.waypoints {
        if let Some(count) = counts.get_mut(waypoint) {
            *count = count.saturating_add(1);
        }
    }

    let waypoints = max_distance_order()
        .flat_map(|index| iter::repeat_n(index, counts.get(index).copied().unwrap_or(0)))
        .collect();

    Input { waypoints }
}

pub(crate) fn part_one(input: &Input) -> usize {
    traverse(input)
}

pub(crate) fn part_two(input: &Input) -> usize {
    traverse(&maximize_input(input))
}

#[cfg(test)]
mod tests;
