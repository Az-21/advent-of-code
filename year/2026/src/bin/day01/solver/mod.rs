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

fn multiply_ids(selected: &[(&u64, usize)]) -> Result<u64> {
    anyhow::ensure!(
        selected.len() == N_SELECTED_ITEM_COUNT,
        "expected at least {N_SELECTED_ITEM_COUNT} distinct item IDs, found {}",
        selected.len()
    );

    selected.iter().try_fold(1_u64, |product, (id, _count)| {
        product
            .checked_mul(**id)
            .context("product of selected item IDs overflowed u64")
    })
}

const N_SELECTED_ITEM_COUNT: usize = 3;

pub(crate) fn part_one(input: &Input) -> Result<u64> {
    let n_most_frequent = frequency::count(&input.ids).into_top_n(N_SELECTED_ITEM_COUNT);
    multiply_ids(&n_most_frequent)
}

pub(crate) fn part_two(input: &Input) -> Result<u64> {
    let n_least_frequent = frequency::count(&input.ids).into_bottom_n(N_SELECTED_ITEM_COUNT);
    multiply_ids(&n_least_frequent)
}

#[cfg(test)]
mod tests;
