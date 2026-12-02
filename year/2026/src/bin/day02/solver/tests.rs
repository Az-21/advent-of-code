use anyhow::Result;

use crate::solver;

#[test]
fn solves_example_part_one() -> Result<()> {
    let cases = [
        ("obbvb", 16),
        ("roygbv", 11),
        ("vbgyor", 30),
        ("vvvvvv", 35),
    ];

    for (raw, expected) in cases {
        let input = solver::parse(raw)?;
        let distance = solver::part_one(&input);
        anyhow::ensure!(
            distance == expected,
            "expected {expected} for {raw:?}, got {distance}"
        );
    }

    Ok(())
}

#[test]
fn reorganizes_waypoints_according_to_derived_sequence() -> Result<()> {
    let cases = [
        ("yyyorrr", "rrryyyo"),
        ("obbvb", "vbbbo"),
        ("roygbv", "rvbgyo"),
        ("", ""),
    ];

    for (raw, expected_raw) in cases {
        let input = solver::parse(raw)?;
        let expected = solver::parse(expected_raw)?;
        let actual = solver::maximize_input(&input);
        anyhow::ensure!(
            actual == expected,
            "expected {expected_raw:?} ({expected:?}) for {raw:?}, got {actual:?}"
        );
    }

    Ok(())
}

#[test]
fn solves_example_part_two() -> Result<()> {
    let cases = [
        ("rybryb", 32),
        ("vrvbvg", 33),
        ("groovyyoyo", 55),
        ("roygbvroygbvroygbv", 103),
    ];

    for (raw, expected) in cases {
        let input = solver::parse(raw)?;
        let answer = solver::part_two(&input);
        anyhow::ensure!(
            answer == expected,
            "expected {expected} for {raw:?}, got {answer}"
        );
    }

    Ok(())
}
