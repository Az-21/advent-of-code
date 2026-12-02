use std::result;

use anyhow::Context as _;
use anyhow::Result;
use common::frequency;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Input {
    ids: Vec<u64>,
}

pub(crate) fn parse(raw: &str) -> Result<Input> {
    Ok(Input {
        ids: raw
            .split_whitespace()
            .map(str::parse)
            .collect::<result::Result<Vec<u64>, _>>()?,
    })
}

const SELECTED_ITEM_COUNT: usize = 3;

pub(crate) fn part_one(input: &Input) -> Result<u64> {
    frequency::count(&input.ids)
        .into_top_n(SELECTED_ITEM_COUNT)
        .into_iter()
        .try_fold(1_u64, |acc, (&id, _)| acc.checked_mul(id))
        .context("product of selected item IDs overflowed u64")
}

pub(crate) fn part_two(input: &Input) -> Result<u64> {
    frequency::count(&input.ids)
        .into_bottom_n(SELECTED_ITEM_COUNT)
        .into_iter()
        .try_fold(1_u64, |acc, (&id, _)| acc.checked_mul(id))
        .context("product of selected item IDs overflowed u64")
}

#[cfg(test)]
mod tests;
