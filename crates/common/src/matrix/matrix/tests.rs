use crate::error::MatrixError;
use crate::matrix::coordinate::Coordinate;
use crate::matrix::direction::Direction;
use crate::matrix::direction::Direction8;
use crate::matrix::matrix::Matrix;

#[test]
fn constructs_and_validates_matrix_dimensions() {
    let empty: Matrix<i32> = Matrix::default();
    assert!(empty.is_empty());
    assert_eq!(empty.dimensions(), (0, 0));
    assert_eq!(empty.len(), 0);
    assert!(empty.is_square());

    let filled = Matrix::try_filled(2, 3, 7_i32).unwrap();
    assert_eq!(filled.dimensions(), (2, 3));
    assert_eq!(filled.len(), 6);
    assert!(!filled.is_square());
    assert_eq!(filled.as_slice(), &[7, 7, 7, 7, 7, 7]);

    let by_fn =
        Matrix::try_from_fn(2, 3, |coordinate| coordinate.row * 10 + coordinate.column).unwrap();
    assert_eq!(by_fn.row(0), Some(&[0, 1, 2][..]));
    assert_eq!(by_fn.row(1), Some(&[10, 11, 12][..]));
    assert_eq!(by_fn.row(2), None);

    assert_eq!(
        Matrix::try_new(2, 2, vec![1, 2, 3]),
        Err(MatrixError::SizeMismatch {
            expected_len: 4,
            actual_len: 3,
        })
    );
    assert_eq!(
        Matrix::try_filled(usize::MAX, 2, 0_u8),
        Err(MatrixError::DimensionOverflow {
            rows: usize::MAX,
            columns: 2,
        })
    );
}

#[test]
fn parses_char_byte_digit_and_whitespace_matrices() {
    let chars = Matrix::from_chars("#..\n.#.\n").unwrap();
    assert_eq!(chars.dimensions(), (2, 3));
    assert_eq!(chars.get(Coordinate::new(0, 0)), Some(&'#'));
    assert_eq!(chars.get(Coordinate::new(1, 1)), Some(&'#'));
    assert_eq!(chars.display_compact().to_string(), "#..\n.#.");

    let bytes = Matrix::from_bytes("AB\nCD").unwrap();
    assert_eq!(bytes.get(Coordinate::new(1, 0)), Some(&b'C'));

    let digits = Matrix::from_digits("12\n34").unwrap();
    assert_eq!(digits.as_slice(), &[1, 2, 3, 4]);

    let invalid_digit = Matrix::from_digits("12\n3x").unwrap_err();
    assert!(matches!(
        invalid_digit,
        MatrixError::InvalidCell {
            row: 1,
            column: 1,
            ..
        }
    ));

    let matrix =
        Matrix::from_whitespace_delimited("1  2   3\n4 5 6", |_, token| token.parse::<i32>())
            .unwrap();
    assert_eq!(matrix.dimensions(), (2, 3));
    assert_eq!(matrix.to_string(), "1 2 3\n4 5 6");

    assert_eq!(Matrix::from_chars(""), Err(MatrixError::EmptyInput));
    assert_eq!(Matrix::from_chars("\n"), Err(MatrixError::EmptyInput));
    assert_eq!(
        Matrix::from_chars("ab\nc"),
        Err(MatrixError::RaggedRows {
            expected_columns: 2,
            row: 1,
            actual_columns: 1,
        })
    );
    assert_eq!(
        Matrix::from_rows(Vec::<Vec<i32>>::new()),
        Err(MatrixError::EmptyInput)
    );
}

#[test]
fn mutates_cells_swaps_and_navigates_neighbors_and_rays() {
    let mut matrix = Matrix::from_chars("abc\ndef\nghi").unwrap();
    assert_eq!(matrix.replace(Coordinate::new(1, 1), 'X').unwrap(), 'e');
    matrix.set(Coordinate::new(0, 0), 'Z').unwrap();
    matrix
        .swap(Coordinate::new(0, 0), Coordinate::new(2, 2))
        .unwrap();
    assert_eq!(matrix.get(Coordinate::new(0, 0)), Some(&'i'));
    assert_eq!(matrix.get(Coordinate::new(2, 2)), Some(&'Z'));
    assert_eq!(matrix.get(Coordinate::new(1, 1)), Some(&'X'));

    assert!(matches!(
        matrix.set(Coordinate::new(3, 0), '?'),
        Err(MatrixError::OutOfBounds {
            row: 3,
            column: 0,
            rows: 3,
            columns: 3,
        })
    ));

    let center = Coordinate::new(1, 1);
    let cardinals: Vec<(Coordinate, char)> = matrix
        .neighbors4(center)
        .map(|(coordinate, &ch)| (coordinate, ch))
        .collect();
    assert_eq!(
        cardinals,
        vec![
            (Coordinate::new(0, 1), 'b'),
            (Coordinate::new(1, 2), 'f'),
            (Coordinate::new(2, 1), 'h'),
            (Coordinate::new(1, 0), 'd'),
        ]
    );
    assert_eq!(matrix.neighbor_coordinates8(Coordinate::ORIGIN).count(), 3);

    let ray_right: Vec<(Coordinate, char)> = matrix
        .ray(Coordinate::new(1, 0), Direction::Right)
        .map(|(coordinate, &ch)| (coordinate, ch))
        .collect();
    assert_eq!(
        ray_right,
        vec![(Coordinate::new(1, 1), 'X'), (Coordinate::new(1, 2), 'f'),]
    );

    let ray_diagonal: Vec<(Coordinate, char)> = matrix
        .ray8(Coordinate::ORIGIN, Direction8::SouthEast)
        .map(|(coordinate, &ch)| (coordinate, ch))
        .collect();
    assert_eq!(
        ray_diagonal,
        vec![(Coordinate::new(1, 1), 'X'), (Coordinate::new(2, 2), 'Z'),]
    );

    assert_eq!(matrix.find(&'X'), Some(Coordinate::new(1, 1)));
    assert_eq!(matrix.count_value(&'X'), 1);
    assert_eq!(
        matrix.find_all(&'b').collect::<Vec<_>>(),
        vec![Coordinate::new(0, 1)]
    );
}

#[test]
fn transforms_transposes_rotates_flips_slices_and_pads() {
    let rectangular = Matrix::from_rows([[1_i32, 2, 3], [4, 5, 6]]).unwrap();

    let transposed = rectangular.transpose();
    assert_eq!(transposed.dimensions(), (3, 2));
    assert_eq!(transposed.to_string(), "1 4\n2 5\n3 6");

    let clockwise = rectangular.rotate_clockwise();
    assert_eq!(clockwise.dimensions(), (3, 2));
    assert_eq!(clockwise.to_string(), "4 1\n5 2\n6 3");

    let counter_clockwise = rectangular.rotate_counter_clockwise();
    assert_eq!(counter_clockwise.dimensions(), (3, 2));
    assert_eq!(counter_clockwise.to_string(), "3 6\n2 5\n1 4");
    assert_eq!(clockwise.rotate_counter_clockwise(), rectangular);
    assert_eq!(clockwise.rotate_clockwise(), rectangular.rotate_180());
    assert_eq!(rectangular.rotate_180().to_string(), "6 5 4\n3 2 1");

    assert_eq!(rectangular.flip_horizontal().to_string(), "3 2 1\n6 5 4");
    assert_eq!(rectangular.flip_vertical().to_string(), "4 5 6\n1 2 3");

    let sub = rectangular.submatrix(Coordinate::new(0, 1), 2, 2).unwrap();
    assert_eq!(sub.to_string(), "2 3\n5 6");
    assert!(matches!(
        rectangular.submatrix(Coordinate::new(1, 2), 2, 2),
        Err(MatrixError::SubmatrixOutOfBounds { .. })
    ));

    let padded = rectangular.padded(1, 0).unwrap();
    assert_eq!(padded.dimensions(), (4, 5));
    assert_eq!(
        padded.to_string(),
        "0 0 0 0 0\n0 1 2 3 0\n0 4 5 6 0\n0 0 0 0 0"
    );
}

#[test]
fn performs_matrix_operations_and_reports_dimension_errors() {
    let left = Matrix::from_rows([[1_i64, 2, 3], [4, 5, 6]]).unwrap();
    let right = Matrix::from_rows([[7_i64, 8], [9, 10], [11, 12]]).unwrap();

    let product = left.multiply(&right).unwrap();
    assert_eq!(product.dimensions(), (2, 2));
    assert_eq!(product.to_string(), "58 64\n139 154");
    assert_eq!(product.trace().unwrap(), 212);

    let vector_product = left.multiply_vector(&[1, 0, -1]).unwrap();
    assert_eq!(vector_product, vec![-2, -2]);
    assert!(matches!(
        left.multiply_vector(&[1, 2]),
        Err(MatrixError::VectorLengthMismatch {
            columns: 3,
            vector_len: 2,
        })
    ));

    let identity: Matrix<i64> = Matrix::try_identity(3).unwrap();
    assert_eq!(identity.trace().unwrap(), 3);
    assert_eq!(
        identity.main_diagonal().copied().collect::<Vec<_>>(),
        vec![1, 1, 1]
    );
    assert_eq!(
        identity.anti_diagonal().copied().collect::<Vec<_>>(),
        vec![0, 1, 0]
    );
    assert_eq!(
        right.multiply(&Matrix::try_identity(2).unwrap()).unwrap(),
        right
    );

    let diagonal = Matrix::try_diagonal([2_i64, 3, 4], 0).unwrap();
    assert_eq!(diagonal.trace().unwrap(), 9);
    assert_eq!(diagonal.scale(&5).trace().unwrap(), 45);
    assert_eq!(diagonal.add(&identity).unwrap().trace().unwrap(), 12);
    assert_eq!(diagonal.subtract(&identity).unwrap().trace().unwrap(), 6);
    assert_eq!(diagonal.hadamard(&diagonal).unwrap().trace().unwrap(), 29);

    let square = Matrix::from_rows([[1_i32, 2, 3], [4, 5, 6], [7, 8, 9]]).unwrap();
    let minor = square.minor(1, 1).unwrap();
    assert_eq!(minor.to_string(), "1 3\n7 9");

    assert!(matches!(
        left.trace(),
        Err(MatrixError::NotSquare {
            rows: 2,
            columns: 3,
        })
    ));
    assert!(matches!(
        left.add(&right),
        Err(MatrixError::DimensionMismatch {
            left_rows: 2,
            left_columns: 3,
            right_rows: 3,
            right_columns: 2,
        })
    ));
    assert!(matches!(
        left.multiply(&left),
        Err(MatrixError::DimensionMismatch {
            left_rows: 2,
            left_columns: 3,
            right_rows: 2,
            right_columns: 3,
        })
    ));
}
