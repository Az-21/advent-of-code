//! Shared bounds-checked 2D matrix, coordinate, and direction utilities.

pub mod coordinate;
pub mod direction;
pub mod iter;
#[expect(
    clippy::module_inception,
    reason = "Leaf module matrix defines Matrix while parent matrix module groups coordinate, direction, and iter"
)]
pub mod matrix;

pub use coordinate::Coordinate;
pub use direction::Direction;
pub use direction::Direction8;
pub use iter::ColumnIter;
pub use iter::Columns;
pub use iter::CoordinateIter;
pub use iter::Rows;
pub use iter::RowsMut;
pub use matrix::CompactDisplay;
pub use matrix::Matrix;
