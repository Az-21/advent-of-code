use crate::matrix::direction::Direction;
use crate::matrix::direction::Direction8;

#[test]
fn direction_rotations_and_opposites_round_trip() {
    for direction in Direction::ALL {
        assert_eq!(
            direction.turn_right().turn_left(),
            direction,
            "turning right then left should return to {direction}"
        );
        assert_eq!(
            direction.turn_left().turn_right(),
            direction,
            "turning left then right should return to {direction}"
        );
        assert_eq!(
            direction.turn_right().turn_right(),
            direction.opposite(),
            "two right turns should equal opposite for {direction}"
        );
        assert_eq!(
            direction.opposite().opposite(),
            direction,
            "double opposite should return to {direction}"
        );
    }
}

#[test]
fn direction_parsers_and_axes_match_expectations() {
    assert_eq!(Direction::from_arrow('^'), Some(Direction::Up));
    assert_eq!(Direction::from_arrow('>'), Some(Direction::Right));
    assert_eq!(Direction::from_arrow('v'), Some(Direction::Down));
    assert_eq!(Direction::from_arrow('V'), Some(Direction::Down));
    assert_eq!(Direction::from_arrow('<'), Some(Direction::Left));
    assert_eq!(Direction::from_arrow('x'), None);

    assert_eq!(Direction::from_nesw('N'), Some(Direction::NORTH));
    assert_eq!(Direction::from_nesw('e'), Some(Direction::EAST));
    assert_eq!(Direction::from_nesw('s'), Some(Direction::SOUTH));
    assert_eq!(Direction::from_nesw('W'), Some(Direction::WEST));
    assert_eq!(Direction::from_nesw('Z'), None);

    assert_eq!(Direction::from_udlr('u'), Some(Direction::Up));
    assert_eq!(Direction::from_udlr('R'), Some(Direction::Right));
    assert_eq!(Direction::from_udlr('d'), Some(Direction::Down));
    assert_eq!(Direction::from_udlr('L'), Some(Direction::Left));
    assert_eq!(Direction::from_udlr('Q'), None);

    assert_eq!(Direction::Up.to_arrow(), '^');
    assert_eq!(Direction::Right.to_arrow(), '>');
    assert_eq!(Direction::Down.to_arrow(), 'v');
    assert_eq!(Direction::Left.to_arrow(), '<');

    assert!(Direction::Up.is_vertical());
    assert!(!Direction::Up.is_horizontal());
    assert!(Direction::Right.is_horizontal());
    assert!(!Direction::Right.is_vertical());

    assert_eq!(Direction::Up.delta(), (-1, 0));
    assert_eq!(Direction::Right.delta(), (0, 1));
    assert_eq!(Direction::Down.delta(), (1, 0));
    assert_eq!(Direction::Left.delta(), (0, -1));
}

#[test]
fn direction8_rotations_conversions_and_classification_are_consistent() {
    for direction in Direction8::ALL {
        assert_eq!(
            direction
                .rotate_clockwise_45()
                .rotate_counter_clockwise_45(),
            direction,
            "45-degree rotations should invert for {direction}"
        );
        assert_eq!(
            direction
                .rotate_clockwise_90()
                .rotate_counter_clockwise_90(),
            direction,
            "90-degree rotations should invert for {direction}"
        );
        assert_eq!(
            direction.rotate_clockwise_90().rotate_clockwise_90(),
            direction.opposite(),
            "two 90-degree turns should equal opposite for {direction}"
        );
        assert_eq!(
            direction.is_cardinal(),
            !direction.is_diagonal(),
            "every compass direction must be either cardinal or diagonal"
        );
    }

    for cardinal in Direction::ALL {
        let compass = Direction8::from(cardinal);
        assert!(compass.is_cardinal());
        assert_eq!(compass.as_cardinal(), Some(cardinal));
        assert_eq!(compass.delta(), cardinal.delta());
    }

    for diagonal in Direction8::DIAGONALS {
        assert!(diagonal.is_diagonal());
        assert_eq!(diagonal.as_cardinal(), None);
    }
}
