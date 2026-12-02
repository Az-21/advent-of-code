use anyhow::Context as _;
use anyhow::Result;
use common::frequency;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Input {
    ids: Vec<u64>,
}

pub(crate) fn parse(raw: &str) -> Result<Input> {
    let ids: Vec<u64> = raw
        .split_whitespace()
        .map(|token| {
            token
                .parse()
                .with_context(|| format!("invalid item ID `{token}`"))
        })
        .collect::<Result<_>>()?;

    Ok(Input { ids })
}

/// - Get frequency
/// - Select top N = 3
/// - Multiply the ids
pub(crate) fn part_one(input: &Input) -> Result<u64> {
    const TOP_ITEM_COUNT: usize = 3;

    let most_frequent = frequency::count(&input.ids).into_top_n(TOP_ITEM_COUNT);
    anyhow::ensure!(
        most_frequent.len() == TOP_ITEM_COUNT,
        "expected at least {TOP_ITEM_COUNT} distinct item IDs, found {}",
        most_frequent.len()
    );

    most_frequent
        .into_iter()
        .try_fold(1_u64, |product, (id, _count)| {
            product
                .checked_mul(*id)
                .context("product of top three item IDs overflowed u64")
        })
}

#[must_use]
pub(crate) fn part_two(_input: &Input) -> u64 {
    0
}

#[cfg(test)]
mod tests;
