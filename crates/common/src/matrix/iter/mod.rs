//! Iterator types for traversing rows, columns, and coordinates of a [`crate::Matrix`].

use std::iter::FusedIterator;
use std::slice;

use crate::matrix::coordinate::Coordinate;

/// Row-major iterator over all valid [`Coordinate`] positions in a matrix.
#[derive(Debug, Clone)]
pub struct CoordinateIter {
    columns: usize,
    row: usize,
    column: usize,
    remaining: usize,
}

impl CoordinateIter {
    pub(crate) fn new(rows: usize, columns: usize) -> Self {
        let remaining = rows.saturating_mul(columns);
        Self {
            columns,
            row: 0,
            column: 0,
            remaining,
        }
    }
}

impl Iterator for CoordinateIter {
    type Item = Coordinate;

    fn next(&mut self) -> Option<Self::Item> {
        if self.remaining == 0 {
            return None;
        }
        let coordinate = Coordinate::new(self.row, self.column);
        self.remaining = self.remaining.saturating_sub(1);
        let next_column = self.column.saturating_add(1);
        if next_column < self.columns {
            self.column = next_column;
        } else {
            self.column = 0;
            self.row = self.row.saturating_add(1);
        }
        Some(coordinate)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.remaining, Some(self.remaining))
    }
}

impl ExactSizeIterator for CoordinateIter {}

impl FusedIterator for CoordinateIter {}

#[derive(Debug, Clone)]
enum RowsInner<'matrix, T> {
    Chunks(slice::ChunksExact<'matrix, T>),
    ZeroWidth { remaining: usize },
}

/// Iterator over borrowed row slices (`&[T]`) of a [`crate::Matrix`].
#[derive(Debug, Clone)]
pub struct Rows<'matrix, T> {
    inner: RowsInner<'matrix, T>,
}

impl<'matrix, T> Rows<'matrix, T> {
    pub(crate) fn new(data: &'matrix [T], rows: usize, columns: usize) -> Self {
        let inner = if rows == 0 || columns == 0 {
            RowsInner::ZeroWidth { remaining: rows }
        } else {
            RowsInner::Chunks(data.chunks_exact(columns))
        };
        Self { inner }
    }
}

impl<'matrix, T> Iterator for Rows<'matrix, T> {
    type Item = &'matrix [T];

    fn next(&mut self) -> Option<Self::Item> {
        match &mut self.inner {
            RowsInner::Chunks(chunks) => chunks.next(),
            RowsInner::ZeroWidth { remaining } => {
                if *remaining == 0 {
                    None
                } else {
                    *remaining = remaining.saturating_sub(1);
                    Some(&[])
                }
            }
        }
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        match &self.inner {
            RowsInner::Chunks(chunks) => chunks.size_hint(),
            RowsInner::ZeroWidth { remaining } => (*remaining, Some(*remaining)),
        }
    }
}

impl<T> DoubleEndedIterator for Rows<'_, T> {
    fn next_back(&mut self) -> Option<Self::Item> {
        match &mut self.inner {
            RowsInner::Chunks(chunks) => chunks.next_back(),
            RowsInner::ZeroWidth { remaining } => {
                if *remaining == 0 {
                    None
                } else {
                    *remaining = remaining.saturating_sub(1);
                    Some(&[])
                }
            }
        }
    }
}

impl<T> ExactSizeIterator for Rows<'_, T> {}

impl<T> FusedIterator for Rows<'_, T> {}

#[derive(Debug)]
enum RowsMutInner<'matrix, T> {
    Chunks(slice::ChunksExactMut<'matrix, T>),
    ZeroWidth { remaining: usize },
}

/// Iterator over mutable row slices (`&mut [T]`) of a [`crate::Matrix`].
#[derive(Debug)]
pub struct RowsMut<'matrix, T> {
    inner: RowsMutInner<'matrix, T>,
}

impl<'matrix, T> RowsMut<'matrix, T> {
    pub(crate) fn new(data: &'matrix mut [T], rows: usize, columns: usize) -> Self {
        let inner = if rows == 0 || columns == 0 {
            RowsMutInner::ZeroWidth { remaining: rows }
        } else {
            RowsMutInner::Chunks(data.chunks_exact_mut(columns))
        };
        Self { inner }
    }
}

impl<'matrix, T> Iterator for RowsMut<'matrix, T> {
    type Item = &'matrix mut [T];

    fn next(&mut self) -> Option<Self::Item> {
        match &mut self.inner {
            RowsMutInner::Chunks(chunks) => chunks.next(),
            RowsMutInner::ZeroWidth { remaining } => {
                if *remaining == 0 {
                    None
                } else {
                    *remaining = remaining.saturating_sub(1);
                    Some(&mut [])
                }
            }
        }
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        match &self.inner {
            RowsMutInner::Chunks(chunks) => chunks.size_hint(),
            RowsMutInner::ZeroWidth { remaining } => (*remaining, Some(*remaining)),
        }
    }
}

impl<T> DoubleEndedIterator for RowsMut<'_, T> {
    fn next_back(&mut self) -> Option<Self::Item> {
        match &mut self.inner {
            RowsMutInner::Chunks(chunks) => chunks.next_back(),
            RowsMutInner::ZeroWidth { remaining } => {
                if *remaining == 0 {
                    None
                } else {
                    *remaining = remaining.saturating_sub(1);
                    Some(&mut [])
                }
            }
        }
    }
}

impl<T> ExactSizeIterator for RowsMut<'_, T> {}

impl<T> FusedIterator for RowsMut<'_, T> {}

/// Iterator over borrowed elements in a single column of a [`crate::Matrix`].
#[derive(Debug, Clone)]
pub struct ColumnIter<'matrix, T> {
    rows: slice::ChunksExact<'matrix, T>,
    column: usize,
}

impl<'matrix, T> ColumnIter<'matrix, T> {
    pub(crate) fn new(data: &'matrix [T], columns: usize, column: usize) -> Self {
        let rows = if columns == 0 {
            [].chunks_exact(1)
        } else {
            data.chunks_exact(columns)
        };
        Self { rows, column }
    }
}

impl<'matrix, T> Iterator for ColumnIter<'matrix, T> {
    type Item = &'matrix T;

    fn next(&mut self) -> Option<Self::Item> {
        self.rows.next().and_then(|row| row.get(self.column))
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        self.rows.size_hint()
    }
}

impl<T> DoubleEndedIterator for ColumnIter<'_, T> {
    fn next_back(&mut self) -> Option<Self::Item> {
        self.rows.next_back().and_then(|row| row.get(self.column))
    }
}

impl<T> ExactSizeIterator for ColumnIter<'_, T> {}

impl<T> FusedIterator for ColumnIter<'_, T> {}

/// Iterator over all columns of a [`crate::Matrix`], yielding a [`ColumnIter`] per column.
#[derive(Debug, Clone)]
pub struct Columns<'matrix, T> {
    data: &'matrix [T],
    width: usize,
    front: usize,
    back: usize,
}

impl<'matrix, T> Columns<'matrix, T> {
    pub(crate) fn new(data: &'matrix [T], width: usize) -> Self {
        Self {
            data,
            width,
            front: 0,
            back: width,
        }
    }
}

impl<'matrix, T> Iterator for Columns<'matrix, T> {
    type Item = ColumnIter<'matrix, T>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.front >= self.back {
            return None;
        }
        let column = self.front;
        self.front = self.front.saturating_add(1);
        Some(ColumnIter::new(self.data, self.width, column))
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let len = self.back.saturating_sub(self.front);
        (len, Some(len))
    }
}

impl<T> DoubleEndedIterator for Columns<'_, T> {
    fn next_back(&mut self) -> Option<Self::Item> {
        if self.front >= self.back {
            return None;
        }
        self.back = self.back.saturating_sub(1);
        Some(ColumnIter::new(self.data, self.width, self.back))
    }
}

impl<T> ExactSizeIterator for Columns<'_, T> {}

impl<T> FusedIterator for Columns<'_, T> {}

#[cfg(test)]
mod tests;
