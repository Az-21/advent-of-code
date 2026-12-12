//! Bounds-checked dense row-major 2D matrix and grid container.

use std::convert::Infallible;
use std::fmt;
use std::iter;
use std::mem;
use std::ops;
use std::slice;
use std::vec;

use crate::error::MatrixError;
use crate::matrix::coordinate::Coordinate;
use crate::matrix::direction::Direction;
use crate::matrix::direction::Direction8;
use crate::matrix::iter::ColumnIter;
use crate::matrix::iter::Columns;
use crate::matrix::iter::CoordinateIter;
use crate::matrix::iter::Rows;
use crate::matrix::iter::RowsMut;

/// Dense row-major two-dimensional matrix of `T`.
///
/// Coordinates use zero-based `(row, column)` indexing with `(0, 0)` at the top-left corner.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Matrix<T> {
    rows: usize,
    columns: usize,
    data: Vec<T>,
}

impl<T> Default for Matrix<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> Matrix<T> {
    /// Creates an empty `0x0` matrix.
    #[must_use]
    pub fn new() -> Self {
        Self {
            rows: 0,
            columns: 0,
            data: Vec::new(),
        }
    }

    /// Creates a `rows` by `columns` matrix from a flat row-major `data` vector.
    ///
    /// # Errors
    ///
    /// Returns [`MatrixError::DimensionOverflow`] if `rows * columns` overflows `usize`, or [`MatrixError::SizeMismatch`] if `data.len() != rows * columns`.
    pub fn try_new(rows: usize, columns: usize, data: Vec<T>) -> Result<Self, MatrixError> {
        let expected_len = checked_cell_count(rows, columns)?;
        if data.len() != expected_len {
            return Err(MatrixError::SizeMismatch {
                expected_len,
                actual_len: data.len(),
            });
        }
        Ok(Self {
            rows,
            columns,
            data,
        })
    }

    /// Creates a `rows` by `columns` matrix initialized with clones of `value`.
    ///
    /// # Errors
    ///
    /// Returns [`MatrixError::DimensionOverflow`] if `rows * columns` overflows `usize`.
    pub fn try_filled(rows: usize, columns: usize, value: T) -> Result<Self, MatrixError>
    where
        T: Clone,
    {
        let len = checked_cell_count(rows, columns)?;
        Ok(Self {
            rows,
            columns,
            data: vec![value; len],
        })
    }

    /// Creates a `rows` by `columns` matrix by invoking `generator` for each [`Coordinate`] in row-major order.
    ///
    /// # Errors
    ///
    /// Returns [`MatrixError::DimensionOverflow`] if `rows * columns` overflows `usize`.
    pub fn try_from_fn<F>(
        rows: usize,
        columns: usize,
        mut generator: F,
    ) -> Result<Self, MatrixError>
    where
        F: FnMut(Coordinate) -> T,
    {
        let len = checked_cell_count(rows, columns)?;
        let mut data = Vec::with_capacity(len);
        for coordinate in CoordinateIter::new(rows, columns) {
            data.push(generator(coordinate));
        }
        Ok(Self {
            rows,
            columns,
            data,
        })
    }

    /// Creates a matrix from an iterator of rows, verifying every row has identical width.
    ///
    /// # Errors
    ///
    /// Returns [`MatrixError::EmptyInput`] if `rows` yields no rows, [`MatrixError::RaggedRows`] if any row width differs from the first row, or [`MatrixError::DimensionOverflow`] if `rows * columns` overflows `usize`.
    pub fn from_rows<R, I>(rows: R) -> Result<Self, MatrixError>
    where
        R: IntoIterator<Item = I>,
        I: IntoIterator<Item = T>,
    {
        let mut row_count = 0_usize;
        let mut expected_columns: Option<usize> = None;
        let mut data = Vec::new();

        for (row_index, row_iter) in rows.into_iter().enumerate() {
            let start_len = data.len();
            data.extend(row_iter);
            let actual_columns = data.len().saturating_sub(start_len);

            match expected_columns {
                None => expected_columns = Some(actual_columns),
                Some(expected) if actual_columns != expected => {
                    return Err(MatrixError::RaggedRows {
                        expected_columns: expected,
                        row: row_index,
                        actual_columns,
                    });
                }
                Some(_) => {}
            }

            row_count = row_count
                .checked_add(1)
                .ok_or_else(|| MatrixError::DimensionOverflow {
                    rows: usize::MAX,
                    columns: expected_columns.unwrap_or(0),
                })?;
        }

        let Some(columns) = expected_columns else {
            return Err(MatrixError::EmptyInput);
        };
        let _ = checked_cell_count(row_count, columns)?;
        Ok(Self {
            rows: row_count,
            columns,
            data,
        })
    }

    /// Parses a newline-delimited character matrix using a custom per-cell parser.
    ///
    /// # Errors
    ///
    /// Returns [`MatrixError::EmptyInput`] if `input` contains no non-empty lines, [`MatrixError::RaggedRows`] if lines have differing character lengths, [`MatrixError::InvalidCell`] if `parse_cell` returns an error, or [`MatrixError::DimensionOverflow`] if total cell count overflows `usize`.
    pub fn try_parse<F, E>(input: &str, parse_cell: F) -> Result<Self, MatrixError>
    where
        F: FnMut(Coordinate, char) -> Result<T, E>,
        E: fmt::Display,
    {
        parse_text_matrix(input.lines().map(str::chars), parse_cell)
    }

    /// Parses a newline-delimited whitespace-separated matrix (such as a numeric matrix).
    ///
    /// # Errors
    ///
    /// Returns [`MatrixError::EmptyInput`] if `input` has no tokens on the first line or no lines, [`MatrixError::RaggedRows`] if lines have differing token counts, [`MatrixError::InvalidCell`] if `parse_cell` fails, or [`MatrixError::DimensionOverflow`] if total cell count overflows `usize`.
    pub fn from_whitespace_delimited<F, E>(input: &str, parse_cell: F) -> Result<Self, MatrixError>
    where
        F: FnMut(Coordinate, &str) -> Result<T, E>,
        E: fmt::Display,
    {
        parse_text_matrix(input.lines().map(str::split_whitespace), parse_cell)
    }

    /// Creates a `size` by `size` identity matrix using explicit `zero` and `one` values.
    ///
    /// # Errors
    ///
    /// Returns [`MatrixError::DimensionOverflow`] if `size * size` overflows `usize`.
    pub fn try_identity_with(size: usize, zero: T, one: T) -> Result<Self, MatrixError>
    where
        T: Clone,
    {
        let mut matrix = Self::try_filled(size, size, zero)?;
        for index in 0..size {
            if let Some(cell) = matrix.get_mut(Coordinate::new(index, index)) {
                *cell = one.clone();
            }
        }
        Ok(matrix)
    }

    /// Creates a `size` by `size` identity matrix for numeric types implementing `From<u8>`.
    ///
    /// # Errors
    ///
    /// Returns [`MatrixError::DimensionOverflow`] if `size * size` overflows `usize`.
    pub fn try_identity(size: usize) -> Result<Self, MatrixError>
    where
        T: Clone + From<u8>,
    {
        Self::try_identity_with(size, T::from(0_u8), T::from(1_u8))
    }

    /// Creates a square diagonal matrix with `values` along the main diagonal and `zero` elsewhere.
    ///
    /// # Errors
    ///
    /// Returns [`MatrixError::DimensionOverflow`] if `size * size` overflows `usize`.
    pub fn try_diagonal<I>(values: I, zero: T) -> Result<Self, MatrixError>
    where
        I: IntoIterator<Item = T>,
        T: Clone,
    {
        let diagonal: Vec<T> = values.into_iter().collect();
        let size = diagonal.len();
        let mut matrix = Self::try_filled(size, size, zero)?;
        for (index, value) in diagonal.into_iter().enumerate() {
            if let Some(cell) = matrix.get_mut(Coordinate::new(index, index)) {
                *cell = value;
            }
        }
        Ok(matrix)
    }

    /// Returns the number of rows.
    #[must_use]
    pub fn rows(&self) -> usize {
        self.rows
    }

    /// Returns the number of columns.
    #[must_use]
    pub fn columns(&self) -> usize {
        self.columns
    }

    /// Returns the matrix dimensions as `(rows, columns)`.
    #[must_use]
    pub fn dimensions(&self) -> (usize, usize) {
        (self.rows, self.columns)
    }

    /// Returns the total number of cells (`rows * columns`).
    #[must_use]
    pub fn len(&self) -> usize {
        self.data.len()
    }

    /// Returns whether the matrix has zero cells (`rows == 0 || columns == 0`).
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }

    /// Returns whether `rows == columns`.
    #[must_use]
    pub fn is_square(&self) -> bool {
        self.rows == self.columns
    }

    /// Returns whether `coordinate` lies within `0..rows` and `0..columns`.
    #[must_use]
    pub fn contains(&self, coordinate: Coordinate) -> bool {
        coordinate.row < self.rows && coordinate.column < self.columns
    }

    /// Steps one cell from `coordinate` in `direction`, returning `None` if the target leaves the matrix bounds.
    #[must_use]
    pub fn step(&self, coordinate: Coordinate, direction: Direction) -> Option<Coordinate> {
        coordinate
            .checked_step(direction)
            .filter(|&next| self.contains(next))
    }

    /// Steps `steps` cells from `coordinate` in `direction`, returning `None` if the target leaves the matrix bounds.
    #[must_use]
    pub fn step_by(
        &self,
        coordinate: Coordinate,
        direction: Direction,
        steps: usize,
    ) -> Option<Coordinate> {
        coordinate
            .checked_step_by(direction, steps)
            .filter(|&next| self.contains(next))
    }

    /// Steps one cell from `coordinate` in eight-way compass `direction`, returning `None` if out of bounds.
    #[must_use]
    pub fn step8(&self, coordinate: Coordinate, direction: Direction8) -> Option<Coordinate> {
        coordinate
            .checked_step8(direction)
            .filter(|&next| self.contains(next))
    }

    /// Applies signed `(row_delta, column_delta)` offset to `coordinate`, returning `None` if out of bounds.
    #[must_use]
    pub fn offset(
        &self,
        coordinate: Coordinate,
        row_delta: isize,
        column_delta: isize,
    ) -> Option<Coordinate> {
        coordinate
            .checked_offset(row_delta, column_delta)
            .filter(|&next| self.contains(next))
    }

    /// Returns a shared reference to the cell at `coordinate`, or `None` if out of bounds.
    #[must_use]
    pub fn get(&self, coordinate: Coordinate) -> Option<&T> {
        let index = self.index_of(coordinate)?;
        self.data.get(index)
    }

    /// Returns a mutable reference to the cell at `coordinate`, or `None` if out of bounds.
    #[must_use]
    pub fn get_mut(&mut self, coordinate: Coordinate) -> Option<&mut T> {
        let index = self.index_of(coordinate)?;
        self.data.get_mut(index)
    }

    /// Overwrites the cell at `coordinate` with `value`.
    ///
    /// # Errors
    ///
    /// Returns [`MatrixError::OutOfBounds`] if `coordinate` is outside the matrix.
    pub fn set(&mut self, coordinate: Coordinate, value: T) -> Result<(), MatrixError> {
        drop(self.replace(coordinate, value)?);
        Ok(())
    }

    /// Replaces the cell at `coordinate` with `value` and returns the previous value.
    ///
    /// # Errors
    ///
    /// Returns [`MatrixError::OutOfBounds`] if `coordinate` is outside the matrix.
    pub fn replace(&mut self, coordinate: Coordinate, value: T) -> Result<T, MatrixError> {
        let rows = self.rows;
        let columns = self.columns;
        let cell = self.get_mut(coordinate).ok_or(MatrixError::OutOfBounds {
            row: coordinate.row,
            column: coordinate.column,
            rows,
            columns,
        })?;
        Ok(mem::replace(cell, value))
    }

    /// Swaps the values at `first` and `second`.
    ///
    /// # Errors
    ///
    /// Returns [`MatrixError::OutOfBounds`] if either coordinate is outside the matrix.
    pub fn swap(&mut self, first: Coordinate, second: Coordinate) -> Result<(), MatrixError> {
        let first_index = self.index_of(first).ok_or(MatrixError::OutOfBounds {
            row: first.row,
            column: first.column,
            rows: self.rows,
            columns: self.columns,
        })?;
        let second_index = self.index_of(second).ok_or(MatrixError::OutOfBounds {
            row: second.row,
            column: second.column,
            rows: self.rows,
            columns: self.columns,
        })?;
        self.data.swap(first_index, second_index);
        Ok(())
    }

    /// Fills every cell in the matrix with clones of `value`.
    pub fn fill(&mut self, value: T)
    where
        T: Clone,
    {
        self.data.fill(value);
    }

    /// Borrows the underlying flat row-major slice.
    #[must_use]
    pub fn as_slice(&self) -> &[T] {
        &self.data
    }

    /// Mutably borrows the underlying flat row-major slice.
    #[must_use]
    pub fn as_mut_slice(&mut self) -> &mut [T] {
        &mut self.data
    }

    /// Consumes the matrix and returns the underlying flat row-major vector.
    #[must_use]
    pub fn into_vec(self) -> Vec<T> {
        self.data
    }

    /// Borrows row `row` as a slice, or returns `None` if `row >= rows`.
    #[must_use]
    pub fn row(&self, row: usize) -> Option<&[T]> {
        if row >= self.rows {
            return None;
        }
        let start = row.checked_mul(self.columns)?;
        let end = start.checked_add(self.columns)?;
        self.data.get(start..end)
    }

    /// Mutably borrows row `row` as a slice, or returns `None` if `row >= rows`.
    #[must_use]
    pub fn row_mut(&mut self, row: usize) -> Option<&mut [T]> {
        if row >= self.rows {
            return None;
        }
        let start = row.checked_mul(self.columns)?;
        let end = start.checked_add(self.columns)?;
        self.data.get_mut(start..end)
    }

    /// Returns an iterator over elements in `column`, or `None` if `column >= columns`.
    #[must_use]
    pub fn column(&self, column: usize) -> Option<ColumnIter<'_, T>> {
        if column >= self.columns {
            return None;
        }
        Some(ColumnIter::new(&self.data, self.columns, column))
    }

    /// Iterates over all valid coordinates in row-major order.
    #[must_use]
    pub fn coordinates(&self) -> CoordinateIter {
        CoordinateIter::new(self.rows, self.columns)
    }

    /// Iterates over borrowed cell values in row-major order.
    pub fn iter(&self) -> slice::Iter<'_, T> {
        self.data.iter()
    }

    /// Iterates over mutable cell values in row-major order.
    pub fn iter_mut(&mut self) -> slice::IterMut<'_, T> {
        self.data.iter_mut()
    }

    /// Iterates over `(Coordinate, &T)` pairs in row-major order.
    pub fn cells(&self) -> impl ExactSizeIterator<Item = (Coordinate, &T)> {
        self.coordinates().zip(self.data.iter())
    }

    /// Iterates over `(Coordinate, &mut T)` pairs in row-major order.
    pub fn cells_mut(&mut self) -> impl ExactSizeIterator<Item = (Coordinate, &mut T)> {
        CoordinateIter::new(self.rows, self.columns).zip(self.data.iter_mut())
    }

    /// Iterates over borrowed row slices from top to bottom.
    #[must_use]
    pub fn rows_iter(&self) -> Rows<'_, T> {
        Rows::new(&self.data, self.rows, self.columns)
    }

    /// Iterates over mutable row slices from top to bottom.
    #[must_use]
    pub fn rows_mut(&mut self) -> RowsMut<'_, T> {
        RowsMut::new(&mut self.data, self.rows, self.columns)
    }

    /// Iterates over column iterators from left to right.
    #[must_use]
    pub fn columns_iter(&self) -> Columns<'_, T> {
        Columns::new(&self.data, self.columns)
    }

    /// Iterates over elements along the main diagonal `(i, i)` for `i < min(rows, columns)`.
    pub fn main_diagonal(&self) -> impl Iterator<Item = &T> {
        let diagonal_len = self.rows.min(self.columns);
        (0..diagonal_len).filter_map(|index| self.get(Coordinate::new(index, index)))
    }

    /// Iterates over elements along the anti-diagonal `(i, columns - 1 - i)` for `i < min(rows, columns)`.
    pub fn anti_diagonal(&self) -> impl Iterator<Item = &T> {
        let diagonal_len = self.rows.min(self.columns);
        (0..diagonal_len).filter_map(move |index| {
            let column = self.columns.checked_sub(1)?.checked_sub(index)?;
            self.get(Coordinate::new(index, column))
        })
    }

    /// Iterates over in-bounds four-way cardinal neighbor coordinates around `coordinate`.
    pub fn neighbor_coordinates4(
        &self,
        coordinate: Coordinate,
    ) -> impl Iterator<Item = Coordinate> + '_ {
        coordinate.neighbors4().filter(|&next| self.contains(next))
    }

    /// Iterates over `(Coordinate, &T)` pairs for in-bounds four-way cardinal neighbors around `coordinate`.
    pub fn neighbors4(
        &self,
        coordinate: Coordinate,
    ) -> impl Iterator<Item = (Coordinate, &T)> + '_ {
        self.neighbor_coordinates4(coordinate)
            .filter_map(|next| self.get(next).map(|cell| (next, cell)))
    }

    /// Iterates over in-bounds eight-way compass neighbor coordinates around `coordinate`.
    pub fn neighbor_coordinates8(
        &self,
        coordinate: Coordinate,
    ) -> impl Iterator<Item = Coordinate> + '_ {
        coordinate.neighbors8().filter(|&next| self.contains(next))
    }

    /// Iterates over `(Coordinate, &T)` pairs for in-bounds eight-way compass neighbors around `coordinate`.
    pub fn neighbors8(
        &self,
        coordinate: Coordinate,
    ) -> impl Iterator<Item = (Coordinate, &T)> + '_ {
        self.neighbor_coordinates8(coordinate)
            .filter_map(|next| self.get(next).map(|cell| (next, cell)))
    }

    /// Walks along a ray starting one step ahead of `start` in `direction` until leaving the matrix.
    pub fn ray(
        &self,
        start: Coordinate,
        direction: Direction,
    ) -> impl Iterator<Item = (Coordinate, &T)> + '_ {
        iter::successors(self.step(start, direction), move |&position| {
            self.step(position, direction)
        })
        .filter_map(|position| self.get(position).map(|cell| (position, cell)))
    }

    /// Walks along a ray starting one step ahead of `start` in eight-way `direction` until leaving the matrix.
    pub fn ray8(
        &self,
        start: Coordinate,
        direction: Direction8,
    ) -> impl Iterator<Item = (Coordinate, &T)> + '_ {
        iter::successors(self.step8(start, direction), move |&position| {
            self.step8(position, direction)
        })
        .filter_map(|position| self.get(position).map(|cell| (position, cell)))
    }

    /// Returns the first coordinate in row-major order whose cell equals `target`.
    #[must_use]
    pub fn find(&self, target: &T) -> Option<Coordinate>
    where
        T: PartialEq,
    {
        self.find_by(|cell| cell == target)
    }

    /// Returns the first coordinate in row-major order satisfying `predicate`.
    #[must_use]
    pub fn find_by<F>(&self, mut predicate: F) -> Option<Coordinate>
    where
        F: FnMut(&T) -> bool,
    {
        self.cells()
            .find(|&(_, cell)| predicate(cell))
            .map(|(coordinate, _)| coordinate)
    }

    /// Iterates over all coordinates in row-major order whose cell equals `target`.
    pub fn find_all<'matrix>(
        &'matrix self,
        target: &'matrix T,
    ) -> impl Iterator<Item = Coordinate> + 'matrix
    where
        T: PartialEq,
    {
        self.cells()
            .filter(move |&(_, cell)| cell == target)
            .map(|(coordinate, _)| coordinate)
    }

    /// Counts how many cells equal `target`.
    #[must_use]
    pub fn count_value(&self, target: &T) -> usize
    where
        T: PartialEq,
    {
        self.count_by(|cell| cell == target)
    }

    /// Counts how many cells satisfy `predicate`.
    #[must_use]
    pub fn count_by<F>(&self, mut predicate: F) -> usize
    where
        F: FnMut(&T) -> bool,
    {
        self.data.iter().filter(|cell| predicate(cell)).count()
    }

    /// Transforms every cell with `mapper`, preserving matrix dimensions.
    #[must_use]
    pub fn map<U, F>(&self, mut mapper: F) -> Matrix<U>
    where
        F: FnMut(&T) -> U,
    {
        Matrix {
            rows: self.rows,
            columns: self.columns,
            data: self.data.iter().map(&mut mapper).collect(),
        }
    }

    /// Transforms every cell with `mapper`, supplying each cell's [`Coordinate`].
    #[must_use]
    pub fn map_with_coordinate<U, F>(&self, mut mapper: F) -> Matrix<U>
    where
        F: FnMut(Coordinate, &T) -> U,
    {
        Matrix {
            rows: self.rows,
            columns: self.columns,
            data: self
                .cells()
                .map(|(coordinate, cell)| mapper(coordinate, cell))
                .collect(),
        }
    }

    /// Combines corresponding cells of `self` and `other` using `combiner`.
    ///
    /// # Errors
    ///
    /// Returns [`MatrixError::DimensionMismatch`] if `self` and `other` have different dimensions.
    pub fn zip_with<U, V, F>(
        &self,
        other: &Matrix<U>,
        mut combiner: F,
    ) -> Result<Matrix<V>, MatrixError>
    where
        F: FnMut(&T, &U) -> V,
    {
        if self.dimensions() != other.dimensions() {
            return Err(MatrixError::DimensionMismatch {
                left_rows: self.rows,
                left_columns: self.columns,
                right_rows: other.rows,
                right_columns: other.columns,
            });
        }
        let data = self
            .data
            .iter()
            .zip(other.data.iter())
            .map(|(left, right)| combiner(left, right))
            .collect();
        Ok(Matrix {
            rows: self.rows,
            columns: self.columns,
            data,
        })
    }

    /// Returns the transposed `columns x rows` matrix.
    #[must_use]
    pub fn transpose(&self) -> Self
    where
        T: Clone,
    {
        let data = self.columns_iter().flat_map(Iterator::cloned).collect();
        Self {
            rows: self.columns,
            columns: self.rows,
            data,
        }
    }

    /// Returns a copy rotated 90 degrees clockwise (`columns x rows`).
    #[must_use]
    pub fn rotate_clockwise(&self) -> Self
    where
        T: Clone,
    {
        let data = self
            .columns_iter()
            .flat_map(|column| column.rev().cloned())
            .collect();
        Self {
            rows: self.columns,
            columns: self.rows,
            data,
        }
    }

    /// Returns a copy rotated 90 degrees counter-clockwise (`columns x rows`).
    #[must_use]
    pub fn rotate_counter_clockwise(&self) -> Self
    where
        T: Clone,
    {
        let data = self
            .columns_iter()
            .rev()
            .flat_map(Iterator::cloned)
            .collect();
        Self {
            rows: self.columns,
            columns: self.rows,
            data,
        }
    }

    /// Returns a copy rotated 180 degrees.
    #[must_use]
    pub fn rotate_180(&self) -> Self
    where
        T: Clone,
    {
        Self {
            rows: self.rows,
            columns: self.columns,
            data: self.data.iter().rev().cloned().collect(),
        }
    }

    /// Returns a horizontally mirrored copy (each row reversed).
    #[must_use]
    pub fn flip_horizontal(&self) -> Self
    where
        T: Clone,
    {
        let mut flipped = self.clone();
        flipped.flip_horizontal_in_place();
        flipped
    }

    /// Reverses each row in place.
    pub fn flip_horizontal_in_place(&mut self) {
        for row in self.rows_mut() {
            row.reverse();
        }
    }

    /// Returns a vertically mirrored copy (row order reversed).
    #[must_use]
    pub fn flip_vertical(&self) -> Self
    where
        T: Clone,
    {
        let mut flipped = self.clone();
        flipped.flip_vertical_in_place();
        flipped
    }

    /// Reverses the order of rows in place.
    pub fn flip_vertical_in_place(&mut self) {
        if self.rows < 2 || self.columns == 0 {
            return;
        }
        let half = self.rows / 2;
        for top_row in 0..half {
            let Some(bottom_row) = self
                .rows
                .checked_sub(1)
                .and_then(|last| last.checked_sub(top_row))
            else {
                break;
            };
            let Some(top_start) = top_row.checked_mul(self.columns) else {
                break;
            };
            let Some(top_end) = top_start.checked_add(self.columns) else {
                break;
            };
            let Some(bottom_start) = bottom_row.checked_mul(self.columns) else {
                break;
            };
            if let Some((head, tail)) = self.data.split_at_mut_checked(bottom_start)
                && let (Some(top_slice), Some(bottom_slice)) = (
                    head.get_mut(top_start..top_end),
                    tail.get_mut(..self.columns),
                )
            {
                top_slice.swap_with_slice(bottom_slice);
            }
        }
    }

    /// Extracts a `height` by `width` submatrix starting at `top_left`.
    ///
    /// # Errors
    ///
    /// Returns [`MatrixError::SubmatrixOutOfBounds`] if the requested region extends beyond `self`.
    pub fn submatrix(
        &self,
        top_left: Coordinate,
        height: usize,
        width: usize,
    ) -> Result<Self, MatrixError>
    where
        T: Clone,
    {
        let end_row = top_left
            .row
            .checked_add(height)
            .filter(|&end| end <= self.rows);
        let end_column = top_left
            .column
            .checked_add(width)
            .filter(|&end| end <= self.columns);
        let (Some(_), Some(end_column)) = (end_row, end_column) else {
            return Err(MatrixError::SubmatrixOutOfBounds {
                start_row: top_left.row,
                start_column: top_left.column,
                height,
                width,
                rows: self.rows,
                columns: self.columns,
            });
        };

        let capacity = checked_cell_count(height, width)?;
        let mut data = Vec::with_capacity(capacity);
        for row in self.rows_iter().skip(top_left.row).take(height) {
            if let Some(slice) = row.get(top_left.column..end_column) {
                data.extend_from_slice(slice);
            }
        }
        Ok(Self {
            rows: height,
            columns: width,
            data,
        })
    }

    /// Returns a new matrix padded with a `border`-wide ring of `value` on all four sides.
    ///
    /// # Errors
    ///
    /// Returns [`MatrixError::DimensionOverflow`] if the padded dimensions overflow `usize`.
    pub fn padded(&self, border: usize, value: T) -> Result<Self, MatrixError>
    where
        T: Clone,
    {
        let double_border = border
            .checked_mul(2)
            .ok_or(MatrixError::DimensionOverflow {
                rows: self.rows,
                columns: self.columns,
            })?;
        let new_rows =
            self.rows
                .checked_add(double_border)
                .ok_or(MatrixError::DimensionOverflow {
                    rows: self.rows,
                    columns: self.columns,
                })?;
        let new_columns =
            self.columns
                .checked_add(double_border)
                .ok_or(MatrixError::DimensionOverflow {
                    rows: self.rows,
                    columns: self.columns,
                })?;
        let mut output = Self::try_filled(new_rows, new_columns, value)?;
        let Some(column_end) = border.checked_add(self.columns) else {
            return Err(MatrixError::DimensionOverflow {
                rows: new_rows,
                columns: new_columns,
            });
        };
        for (source_row, destination_row) in self.rows_iter().zip(output.rows_mut().skip(border)) {
            if let Some(target) = destination_row.get_mut(border..column_end) {
                target.clone_from_slice(source_row);
            }
        }
        Ok(output)
    }

    /// Returns a submatrix obtained by removing `skip_row` and `skip_column`.
    ///
    /// # Errors
    ///
    /// Returns [`MatrixError::OutOfBounds`] if `skip_row >= rows` or `skip_column >= columns`.
    pub fn minor(&self, skip_row: usize, skip_column: usize) -> Result<Self, MatrixError>
    where
        T: Clone,
    {
        if skip_row >= self.rows || skip_column >= self.columns {
            return Err(MatrixError::OutOfBounds {
                row: skip_row,
                column: skip_column,
                rows: self.rows,
                columns: self.columns,
            });
        }
        let new_rows = self.rows.saturating_sub(1);
        let new_columns = self.columns.saturating_sub(1);
        let mut data = Vec::with_capacity(new_rows.saturating_mul(new_columns));
        for (row_index, row) in self.rows_iter().enumerate() {
            if row_index == skip_row {
                continue;
            }
            for (column_index, cell) in row.iter().enumerate() {
                if column_index != skip_column {
                    data.push(cell.clone());
                }
            }
        }
        Ok(Self {
            rows: new_rows,
            columns: new_columns,
            data,
        })
    }

    /// Computes the trace (sum of main-diagonal elements) of a square matrix.
    ///
    /// # Errors
    ///
    /// Returns [`MatrixError::NotSquare`] if `rows != columns`.
    pub fn trace(&self) -> Result<T, MatrixError>
    where
        T: Clone + Default + ops::Add<Output = T>,
    {
        if !self.is_square() {
            return Err(MatrixError::NotSquare {
                rows: self.rows,
                columns: self.columns,
            });
        }
        let sum = self
            .main_diagonal()
            .cloned()
            .fold(T::default(), ops::Add::add);
        Ok(sum)
    }

    /// Adds two matrices element-wise.
    ///
    /// # Errors
    ///
    /// Returns [`MatrixError::DimensionMismatch`] if `self` and `rhs` have different dimensions.
    pub fn add(&self, rhs: &Self) -> Result<Self, MatrixError>
    where
        T: Clone + ops::Add<Output = T>,
    {
        self.zip_with(rhs, |left, right| {
            ops::Add::add(left.clone(), right.clone())
        })
    }

    /// Subtracts `rhs` from `self` element-wise.
    ///
    /// # Errors
    ///
    /// Returns [`MatrixError::DimensionMismatch`] if `self` and `rhs` have different dimensions.
    pub fn subtract(&self, rhs: &Self) -> Result<Self, MatrixError>
    where
        T: Clone + ops::Sub<Output = T>,
    {
        self.zip_with(rhs, |left, right| {
            ops::Sub::sub(left.clone(), right.clone())
        })
    }

    /// Multiplies two matrices element-wise (Hadamard product).
    ///
    /// # Errors
    ///
    /// Returns [`MatrixError::DimensionMismatch`] if `self` and `rhs` have different dimensions.
    pub fn hadamard(&self, rhs: &Self) -> Result<Self, MatrixError>
    where
        T: Clone + ops::Mul<Output = T>,
    {
        self.zip_with(rhs, |left, right| {
            ops::Mul::mul(left.clone(), right.clone())
        })
    }

    /// Multiplies every element of the matrix by `factor`.
    #[must_use]
    pub fn scale(&self, factor: &T) -> Self
    where
        T: Clone + ops::Mul<Output = T>,
    {
        self.map(|cell| ops::Mul::mul(cell.clone(), factor.clone()))
    }

    /// Computes the matrix product `self * rhs` for an `(m x k)` matrix and a `(k x n)` matrix.
    ///
    /// # Errors
    ///
    /// Returns [`MatrixError::DimensionMismatch`] if `self.columns != rhs.rows`, or [`MatrixError::DimensionOverflow`] if `self.rows * rhs.columns` overflows `usize`.
    pub fn multiply(&self, rhs: &Self) -> Result<Self, MatrixError>
    where
        T: Clone + Default + ops::Add<Output = T> + ops::Mul<Output = T>,
    {
        if self.columns != rhs.rows {
            return Err(MatrixError::DimensionMismatch {
                left_rows: self.rows,
                left_columns: self.columns,
                right_rows: rhs.rows,
                right_columns: rhs.columns,
            });
        }
        let mut output = Self::try_filled(self.rows, rhs.columns, T::default())?;
        if output.is_empty() || self.columns == 0 {
            return Ok(output);
        }
        for (output_row, left_row) in output.rows_mut().zip(self.rows_iter()) {
            for (left_value, rhs_row) in left_row.iter().zip(rhs.rows_iter()) {
                for (output_cell, rhs_value) in output_row.iter_mut().zip(rhs_row.iter()) {
                    let product = ops::Mul::mul(left_value.clone(), rhs_value.clone());
                    *output_cell = ops::Add::add(output_cell.clone(), product);
                }
            }
        }
        Ok(output)
    }

    /// Computes the matrix-vector product `self * rhs`.
    ///
    /// # Errors
    ///
    /// Returns [`MatrixError::VectorLengthMismatch`] if `self.columns != rhs.len()`.
    pub fn multiply_vector(&self, rhs: &[T]) -> Result<Vec<T>, MatrixError>
    where
        T: Clone + Default + ops::Add<Output = T> + ops::Mul<Output = T>,
    {
        if self.columns != rhs.len() {
            return Err(MatrixError::VectorLengthMismatch {
                columns: self.columns,
                vector_len: rhs.len(),
            });
        }
        let result = self
            .rows_iter()
            .map(|row| {
                row.iter()
                    .zip(rhs.iter())
                    .fold(T::default(), |acc, (left, right)| {
                        let product = ops::Mul::mul(left.clone(), right.clone());
                        ops::Add::add(acc, product)
                    })
            })
            .collect();
        Ok(result)
    }

    /// Returns a [`Display`](fmt::Display) adapter that prints rows without spaces between cells, suitable for character and single-digit matrices.
    #[must_use]
    pub fn display_compact(&self) -> CompactDisplay<'_, T> {
        CompactDisplay { matrix: self }
    }

    fn index_of(&self, coordinate: Coordinate) -> Option<usize> {
        if coordinate.row < self.rows && coordinate.column < self.columns {
            coordinate
                .row
                .checked_mul(self.columns)?
                .checked_add(coordinate.column)
        } else {
            None
        }
    }
}

impl Matrix<char> {
    /// Parses a newline-delimited character matrix into `Matrix<char>`.
    ///
    /// # Errors
    ///
    /// Returns [`MatrixError::EmptyInput`] if `input` is empty, [`MatrixError::RaggedRows`] if lines have differing character lengths, or [`MatrixError::DimensionOverflow`] if total cell count overflows `usize`.
    pub fn from_chars(input: &str) -> Result<Self, MatrixError> {
        Self::try_parse(input, |_, ch| Ok::<char, Infallible>(ch))
    }
}

impl Matrix<u8> {
    /// Parses a newline-delimited matrix into raw `u8` bytes.
    ///
    /// # Errors
    ///
    /// Returns [`MatrixError::EmptyInput`] if `input` has no non-empty lines, [`MatrixError::RaggedRows`] if lines have differing byte lengths, or [`MatrixError::DimensionOverflow`] if total cell count overflows `usize`.
    pub fn from_bytes(input: &str) -> Result<Self, MatrixError> {
        parse_text_matrix(
            input.lines().map(|line| line.as_bytes().iter().copied()),
            |_, byte| Ok::<u8, Infallible>(byte),
        )
    }

    /// Parses a newline-delimited matrix of ASCII decimal digits (`'0'..='9'`) into `u8` values `0..=9`.
    ///
    /// # Errors
    ///
    /// Returns [`MatrixError::EmptyInput`], [`MatrixError::RaggedRows`], [`MatrixError::InvalidCell`] on any non-digit character, or [`MatrixError::DimensionOverflow`].
    pub fn from_digits(input: &str) -> Result<Self, MatrixError> {
        Self::try_parse(input, |_, ch| {
            ch.to_digit(10)
                .and_then(|digit| u8::try_from(digit).ok())
                .ok_or_else(|| format!("expected ASCII digit, found {ch:?}"))
        })
    }
}

/// Display adapter that formats each row's cells adjacently with no separator.
#[derive(Debug, Clone, Copy)]
pub struct CompactDisplay<'matrix, T> {
    matrix: &'matrix Matrix<T>,
}

impl<T: fmt::Display> fmt::Display for CompactDisplay<'_, T> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (row_index, row) in self.matrix.rows_iter().enumerate() {
            if row_index > 0 {
                formatter.write_str("\n")?;
            }
            for cell in row {
                write!(formatter, "{cell}")?;
            }
        }
        Ok(())
    }
}

impl<T: fmt::Display> fmt::Display for Matrix<T> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (row_index, row) in self.rows_iter().enumerate() {
            if row_index > 0 {
                formatter.write_str("\n")?;
            }
            for (column_index, cell) in row.iter().enumerate() {
                if column_index > 0 {
                    formatter.write_str(" ")?;
                }
                write!(formatter, "{cell}")?;
            }
        }
        Ok(())
    }
}

impl<T> IntoIterator for Matrix<T> {
    type Item = T;
    type IntoIter = vec::IntoIter<T>;

    fn into_iter(self) -> Self::IntoIter {
        self.data.into_iter()
    }
}

impl<'matrix, T> IntoIterator for &'matrix Matrix<T> {
    type Item = &'matrix T;
    type IntoIter = slice::Iter<'matrix, T>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

impl<'matrix, T> IntoIterator for &'matrix mut Matrix<T> {
    type Item = &'matrix mut T;
    type IntoIter = slice::IterMut<'matrix, T>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter_mut()
    }
}

fn parse_text_matrix<T, Lines, Cells, Item, F, E>(
    lines: Lines,
    mut parse_cell: F,
) -> Result<Matrix<T>, MatrixError>
where
    Lines: Iterator<Item = Cells>,
    Cells: Iterator<Item = Item>,
    F: FnMut(Coordinate, Item) -> Result<T, E>,
    E: fmt::Display,
{
    let mut row_count = 0_usize;
    let mut expected_columns: Option<usize> = None;
    let mut data = Vec::new();

    for (row_index, row_cells) in lines.enumerate() {
        let start_len = data.len();
        for (column_index, item) in row_cells.enumerate() {
            let coordinate = Coordinate::new(row_index, column_index);
            let cell = parse_cell(coordinate, item).map_err(|err| MatrixError::InvalidCell {
                row: row_index,
                column: column_index,
                message: err.to_string(),
            })?;
            data.push(cell);
        }
        let actual_columns = data.len().saturating_sub(start_len);
        match expected_columns {
            None => {
                if actual_columns == 0 {
                    return Err(MatrixError::EmptyInput);
                }
                expected_columns = Some(actual_columns);
            }
            Some(expected) if actual_columns != expected => {
                return Err(MatrixError::RaggedRows {
                    expected_columns: expected,
                    row: row_index,
                    actual_columns,
                });
            }
            Some(_) => {}
        }
        row_count = row_count
            .checked_add(1)
            .ok_or_else(|| MatrixError::DimensionOverflow {
                rows: usize::MAX,
                columns: expected_columns.unwrap_or(0),
            })?;
    }

    let Some(columns) = expected_columns else {
        return Err(MatrixError::EmptyInput);
    };
    let _ = checked_cell_count(row_count, columns)?;
    Ok(Matrix {
        rows: row_count,
        columns,
        data,
    })
}

fn checked_cell_count(rows: usize, columns: usize) -> Result<usize, MatrixError> {
    rows.checked_mul(columns)
        .ok_or(MatrixError::DimensionOverflow { rows, columns })
}

#[cfg(test)]
mod tests;
