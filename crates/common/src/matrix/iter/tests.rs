use crate::matrix::coordinate::Coordinate;
use crate::matrix::iter::ColumnIter;
use crate::matrix::iter::Columns;
use crate::matrix::iter::CoordinateIter;
use crate::matrix::iter::Rows;
use crate::matrix::iter::RowsMut;

#[test]
fn coordinate_iter_yields_row_major_exact_count() {
    let mut iter = CoordinateIter::new(2, 3);
    assert_eq!(iter.len(), 6);
    let coordinates: Vec<Coordinate> = iter.by_ref().collect();
    assert_eq!(
        coordinates,
        vec![
            Coordinate::new(0, 0),
            Coordinate::new(0, 1),
            Coordinate::new(0, 2),
            Coordinate::new(1, 0),
            Coordinate::new(1, 1),
            Coordinate::new(1, 2),
        ]
    );
    assert_eq!(iter.len(), 0);
    assert_eq!(iter.next(), None);

    assert_eq!(CoordinateIter::new(0, 4).count(), 0);
    assert_eq!(CoordinateIter::new(4, 0).count(), 0);
}

#[test]
fn rows_and_columns_iterators_support_double_ended_traversal() {
    let data = [1_i32, 2, 3, 4, 5, 6];

    let rows: Vec<&[i32]> = Rows::new(&data, 2, 3).collect();
    assert_eq!(rows, vec![&[1, 2, 3][..], &[4, 5, 6][..]]);

    let rows_reversed: Vec<&[i32]> = Rows::new(&data, 2, 3).rev().collect();
    assert_eq!(rows_reversed, vec![&[4, 5, 6][..], &[1, 2, 3][..]]);

    let zero_width_rows: Vec<&[i32]> = Rows::new(&[], 3, 0).collect();
    assert_eq!(zero_width_rows.len(), 3);
    assert!(zero_width_rows.iter().all(|row| row.is_empty()));

    let mut mutable = data;
    for row in RowsMut::new(&mut mutable, 2, 3).rev() {
        row[0] += 10;
    }
    assert_eq!(mutable, [11, 2, 3, 14, 5, 6]);

    let column_one: Vec<i32> = ColumnIter::new(&data, 3, 1).copied().rev().collect();
    assert_eq!(column_one, vec![5, 2]);

    let all_columns: Vec<Vec<i32>> = Columns::new(&data, 3)
        .rev()
        .map(|column| column.copied().collect())
        .collect();
    assert_eq!(all_columns, vec![vec![3, 6], vec![2, 5], vec![1, 4]]);
}
