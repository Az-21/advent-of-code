use anyhow::Result;
use common::Coordinate;
use common::Matrix;

const TREE: char = '#';

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Input {
    matrix: Matrix<char>,
}

pub(crate) fn parse(raw: &str) -> Result<Input> {
    let matrix = Matrix::from_chars(raw.trim())?;
    Ok(Input { matrix })
}

#[must_use]
fn is_square_at(
    matrix: &Matrix<char>,
    origin: Coordinate,
    row_offset: usize,
    column_offset: usize,
) -> bool {
    let (Ok(row_offset), Ok(column_offset)) =
        (isize::try_from(row_offset), isize::try_from(column_offset))
    else {
        return false;
    };
    let (Some(neg_row_offset), Some(sum_offset), Some(diff_offset)) = (
        row_offset.checked_neg(),
        row_offset.checked_add(column_offset),
        column_offset.checked_sub(row_offset),
    ) else {
        return false;
    };

    [
        (row_offset, column_offset),
        (column_offset, neg_row_offset),
        (sum_offset, diff_offset),
    ]
    .into_iter()
    .all(|(row_delta, column_delta)| {
        let (Some(row), Some(column)) = (
            origin.row.checked_add_signed(row_delta),
            origin.column.checked_add_signed(column_delta),
        ) else {
            return false;
        };
        matrix.get(Coordinate::new(row, column)) == Some(&TREE)
    })
}

#[must_use]
pub(crate) fn part_one(input: &Input) -> usize {
    let last_row = input.matrix.rows().saturating_sub(1);
    let last_column = input.matrix.columns().saturating_sub(1);

    input
        .matrix
        .cells()
        .filter(|&(coordinate, &cell)| {
            coordinate.row < last_row && coordinate.column < last_column && cell == TREE
        })
        .map(|(coordinate, _)| {
            let max_offset = last_row
                .saturating_sub(coordinate.row)
                .min(last_column.saturating_sub(coordinate.column));
            (1..=max_offset)
                .filter(|&offset| is_square_at(&input.matrix, coordinate, 0, offset))
                .count()
        })
        .sum()
}

#[must_use]
pub(crate) fn part_two(input: &Input) -> usize {
    let trees: Vec<Coordinate> = input.matrix.find_all(&TREE).collect();

    trees
        .iter()
        .enumerate()
        .map(|(index, &origin)| {
            trees
                .get(index.saturating_add(1)..)
                .unwrap_or(&[])
                .iter()
                .filter(|&&neighbor| {
                    neighbor.column > origin.column
                        && is_square_at(
                            &input.matrix,
                            origin,
                            neighbor.row.saturating_sub(origin.row),
                            neighbor.column.saturating_sub(origin.column),
                        )
                })
                .count()
        })
        .sum()
}

#[cfg(test)]
mod tests;
