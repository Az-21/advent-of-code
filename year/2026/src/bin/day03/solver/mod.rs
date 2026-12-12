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

/// Whether the other three corners of the square with an edge running from `origin` by (`down`, `right`) are all trees.
#[must_use]
fn is_square_at(matrix: &Matrix<char>, origin: Coordinate, down: usize, right: usize) -> bool {
    let Some(left_column) = origin.column.checked_sub(down) else {
        return false;
    };

    [
        Coordinate::new(
            origin.row.saturating_add(down),
            origin.column.saturating_add(right),
        ),
        Coordinate::new(origin.row.saturating_add(right), left_column),
        Coordinate::new(
            origin.row.saturating_add(down).saturating_add(right),
            left_column.saturating_add(right),
        ),
    ]
    .into_iter()
    .all(|corner| matrix.get(corner) == Some(&TREE))
}

/// Counts axis-aligned squares.
#[must_use]
pub(crate) fn part_one(input: &Input) -> usize {
    input
        .matrix
        .find_all(&TREE)
        .map(|origin| {
            (1..input.matrix.columns())
                .filter(|&side| is_square_at(&input.matrix, origin, 0, side))
                .count()
        })
        .sum()
}

/// Counts squares at any angle.
#[must_use]
pub(crate) fn part_two(input: &Input) -> usize {
    let trees: Vec<Coordinate> = input.matrix.find_all(&TREE).collect();

    trees
        .iter()
        .map(|&origin| {
            trees
                .iter()
                .filter(|&&neighbor| {
                    let (Some(down), Some(right)) = (
                        neighbor.row.checked_sub(origin.row),
                        neighbor.column.checked_sub(origin.column),
                    ) else {
                        return false;
                    };
                    right > 0 && is_square_at(&input.matrix, origin, down, right)
                })
                .count()
        })
        .sum()
}

#[cfg(test)]
mod tests;
