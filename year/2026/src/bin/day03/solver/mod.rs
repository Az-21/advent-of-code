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
fn is_square_at(matrix: &Matrix<char>, origin: Coordinate, offset: usize) -> bool {
    let Some(target_row) = origin.row.checked_add(offset) else {
        return false;
    };
    let Some(target_column) = origin.column.checked_add(offset) else {
        return false;
    };
    let corners = [
        Coordinate::new(target_row, origin.column),
        Coordinate::new(origin.row, target_column),
        Coordinate::new(target_row, target_column),
    ];
    corners
        .into_iter()
        .all(|corner| matrix.get(corner) == Some(&TREE))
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
                .filter(|&offset| is_square_at(&input.matrix, coordinate, offset))
                .count()
        })
        .sum()
}

#[must_use]
pub(crate) fn part_two(_input: &Input) -> usize {
    0
}

#[cfg(test)]
mod tests;
