use crate::matrix::coordinate::Coordinate;
use crate::matrix::direction::Direction;
use crate::matrix::direction::Direction8;

#[test]
fn coordinate_step_and_offset_respect_bounds_and_overflow() {
    let origin = Coordinate::ORIGIN;
    assert_eq!(origin.checked_step(Direction::Up), None);
    assert_eq!(origin.checked_step(Direction::Left), None);
    assert_eq!(
        origin.checked_step(Direction::Right),
        Some(Coordinate::new(0, 1))
    );
    assert_eq!(
        origin.checked_step(Direction::Down),
        Some(Coordinate::new(1, 0))
    );

    let center = Coordinate::new(3, 4);
    assert_eq!(
        center.checked_step_by(Direction::Up, 3),
        Some(Coordinate::new(0, 4))
    );
    assert_eq!(center.checked_step_by(Direction::Up, 4), None);
    assert_eq!(
        center.checked_step8_by(Direction8::SouthWest, 2),
        Some(Coordinate::new(5, 2))
    );
    assert_eq!(center.checked_offset(-2, 5), Some(Coordinate::new(1, 9)));
    assert_eq!(center.checked_offset(-4, 0), None);

    let max_coordinate = Coordinate::new(usize::MAX, usize::MAX);
    assert_eq!(max_coordinate.checked_step(Direction::Down), None);
    assert_eq!(max_coordinate.checked_step(Direction::Right), None);
    assert_eq!(max_coordinate.checked_step8(Direction8::SouthEast), None);
}

#[test]
fn coordinate_neighbors_skip_underflow_and_overflow() {
    let origin_four: Vec<Coordinate> = Coordinate::ORIGIN.neighbors4().collect();
    assert_eq!(
        origin_four,
        vec![Coordinate::new(0, 1), Coordinate::new(1, 0)]
    );

    let origin_eight: Vec<Coordinate> = Coordinate::ORIGIN.neighbors8().collect();
    assert_eq!(
        origin_eight,
        vec![
            Coordinate::new(0, 1),
            Coordinate::new(1, 1),
            Coordinate::new(1, 0),
        ]
    );

    let interior = Coordinate::new(2, 2);
    assert_eq!(interior.neighbors4().count(), 4);
    assert_eq!(interior.neighbors8().count(), 8);
}

#[test]
fn coordinate_distances_and_conversions_match_definitions() {
    let first = Coordinate::new(1, 2);
    let second = Coordinate::new(4, 6);

    assert_eq!(first.manhattan_distance(second), 7);
    assert_eq!(second.manhattan_distance(first), 7);
    assert_eq!(first.chebyshev_distance(second), 4);
    assert_eq!(first.squared_distance(second), Some(25));

    let tuple: (usize, usize) = second.into();
    assert_eq!(tuple, (4, 6));
    assert_eq!(Coordinate::from((4, 6)), second);
    assert_eq!(second.to_string(), "(4, 6)");

    let far = Coordinate::new(0, usize::MAX);
    assert_eq!(Coordinate::ORIGIN.squared_distance(far), None);
    assert_eq!(Coordinate::ORIGIN.manhattan_distance(far), usize::MAX);
}
