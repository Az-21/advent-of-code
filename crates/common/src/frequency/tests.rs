use std::collections::HashMap;

use crate::frequency;
use crate::frequency::Frequency;
use crate::frequency::SortOrder;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct UnorderedKey {
    label: &'static str,
}

#[test]
fn counts_string_array_example() {
    let items = ["A", "A", "B", "A", "B", "C"];
    let table = frequency::count(items);

    assert_eq!(table.len(), 3, "table should track three distinct keys");
    assert!(
        !table.is_empty(),
        "non-empty input should produce a non-empty table"
    );
    assert_eq!(table.total(), 6, "total should equal the six input items");
    assert_eq!(table.count(&"A"), 3, "A appears three times");
    assert_eq!(table.count(&"B"), 2, "B appears two times");
    assert_eq!(table.count(&"C"), 1, "C appears once");
    assert_eq!(table.count(&"Z"), 0, "absent keys should report zero");
    assert!(table.contains(&"A"), "present key should be contained");
    assert!(!table.contains(&"Z"), "absent key should not be contained");

    let collected: Frequency<&str> = items.into_iter().collect();
    assert_eq!(
        table, collected,
        "frequency::count and FromIterator should produce identical tables"
    );
}

#[test]
fn counts_vectors_slices_owned_strings_and_iterators() {
    let numbers = vec![10_i32, -5, 10, 42, -5, 10];
    let number_freq = Frequency::from_items(numbers);
    assert_eq!(
        number_freq.sorted(),
        vec![(&10, 3), (&-5, 2), (&42, 1)],
        "integer vector frequencies should match occurrences"
    );

    let slice: &[u8] = &[2, 2, 1, 3, 2];
    let slice_freq = frequency::count(slice);
    assert_eq!(
        slice_freq.count(&&2_u8),
        3,
        "slice input should count borrowed elements accurately"
    );

    let owned = vec![
        String::from("alpha"),
        String::from("beta"),
        String::from("alpha"),
    ];
    let owned_freq = Frequency::from_items(owned);
    assert_eq!(
        owned_freq.count("alpha"),
        2,
        "borrowed &str lookup should work against Frequency<String>"
    );
    assert!(
        owned_freq.contains("beta"),
        "borrowed &str contains check should work against Frequency<String>"
    );

    let char_freq = frequency::count("aababc".chars());
    assert_eq!(
        char_freq.into_sorted(),
        vec![('a', 3), ('b', 2), ('c', 1)],
        "character iterator frequencies should match occurrences"
    );
}

#[test]
fn handles_empty_table() {
    let table: Frequency<i32> = Frequency::default();
    assert!(table.is_empty(), "default table should be empty");
    assert_eq!(
        table.len(),
        0,
        "empty table should have zero distinct items"
    );
    assert_eq!(table.total(), 0, "empty table should have zero total count");
    assert_eq!(
        table.count(&1),
        0,
        "empty table should report zero for any item"
    );
    assert!(
        table.sorted().is_empty(),
        "sorted on empty table should be empty"
    );
    assert!(
        table.top_n(3).is_empty(),
        "top_n on empty table should be empty"
    );
    assert!(
        table.bottom_n(3).is_empty(),
        "bottom_n on empty table should be empty"
    );
    assert_eq!(
        table.most_common(),
        None,
        "most_common on empty table should be None"
    );
    assert_eq!(
        table.least_common(),
        None,
        "least_common on empty table should be None"
    );
    assert!(
        table.clone().into_top_n(2).is_empty(),
        "into_top_n on empty table should be empty"
    );
    assert!(
        table.into_bottom_n(2).is_empty(),
        "into_bottom_n on empty table should be empty"
    );
}

#[test]
fn sorts_by_order_with_deterministic_tie_breaking() {
    let table = frequency::count(["C", "B", "A", "B", "C", "D", "E", "E", "E"]);

    assert_eq!(
        table.sorted(),
        vec![(&"E", 3), (&"B", 2), (&"C", 2), (&"A", 1), (&"D", 1)],
        "default sort should be descending by count with ascending item tie-break"
    );
    assert_eq!(
        table.sorted_with(SortOrder::Ascending),
        vec![(&"A", 1), (&"D", 1), (&"B", 2), (&"C", 2), (&"E", 3)],
        "ascending sort should be ascending by count with ascending item tie-break"
    );
    assert_eq!(
        table.clone().into_sorted(),
        vec![("E", 3), ("B", 2), ("C", 2), ("A", 1), ("D", 1)],
        "into_sorted should match borrowed descending order"
    );
    assert_eq!(
        table.into_sorted_with(SortOrder::Ascending),
        vec![("A", 1), ("D", 1), ("B", 2), ("C", 2), ("E", 3)],
        "into_sorted_with should match borrowed ascending order"
    );
}

#[test]
fn supports_custom_sort_without_ord() {
    let items = [
        UnorderedKey { label: "b" },
        UnorderedKey { label: "a" },
        UnorderedKey { label: "b" },
        UnorderedKey { label: "c" },
    ];
    let table = Frequency::from_items(items);

    let borrowed = table.sorted_by(|(left_key, left_count), (right_key, right_count)| {
        right_count
            .cmp(&left_count)
            .then_with(|| left_key.label.cmp(right_key.label))
    });
    let borrowed_labels: Vec<(&str, usize)> = borrowed
        .into_iter()
        .map(|(key, count)| (key.label, count))
        .collect();
    assert_eq!(
        borrowed_labels,
        vec![("b", 2), ("a", 1), ("c", 1)],
        "sorted_by should sort keys that do not implement Ord"
    );

    let owned = table.into_sorted_by(|(left_key, left_count), (right_key, right_count)| {
        left_count
            .cmp(right_count)
            .then_with(|| right_key.label.cmp(left_key.label))
    });
    let owned_labels: Vec<(&str, usize)> = owned
        .into_iter()
        .map(|(key, count)| (key.label, count))
        .collect();
    assert_eq!(
        owned_labels,
        vec![("c", 1), ("a", 1), ("b", 2)],
        "into_sorted_by should apply the custom comparator"
    );
}

#[test]
fn selects_top_n_bottom_n_and_extremes() {
    let table = frequency::count(["D", "B", "A", "C", "B", "A", "C", "D", "E", "E", "E"]);

    assert!(
        table.top_n(0).is_empty(),
        "top_n(0) should return no entries"
    );
    assert!(
        table.bottom_n(0).is_empty(),
        "bottom_n(0) should return no entries"
    );
    assert_eq!(
        table.top_n(3),
        vec![(&"E", 3), (&"A", 2), (&"B", 2)],
        "top_n should break ties at the cutoff deterministically by item"
    );
    assert_eq!(
        table.top_n(5),
        table.sorted(),
        "top_n equal to len should match full sorted output"
    );
    assert_eq!(
        table.top_n(20),
        table.sorted(),
        "top_n exceeding len should return all sorted entries"
    );

    assert_eq!(
        table.bottom_n(2),
        vec![(&"A", 2), (&"B", 2)],
        "bottom_n should select lowest counts with ascending item tie-break"
    );
    assert_eq!(
        table.bottom_n(20),
        table.sorted_with(SortOrder::Ascending),
        "bottom_n exceeding len should return all ascending entries"
    );

    assert_eq!(
        table.most_common(),
        Some((&"E", 3)),
        "most_common should return the highest frequency entry"
    );
    assert_eq!(
        table.least_common(),
        Some((&"A", 2)),
        "least_common should break ties by item in ascending order"
    );

    assert_eq!(
        table.clone().into_top_n(2),
        vec![("E", 3), ("A", 2)],
        "into_top_n should return owned top entries"
    );
    assert_eq!(
        table.into_bottom_n(2),
        vec![("A", 2), ("B", 2)],
        "into_bottom_n should return owned bottom entries"
    );
}

#[test]
fn mutates_merges_and_converts_maps_preserving_invariants() {
    let mut table = Frequency::new();
    table.add("x");
    table.add_count("y", 0);
    table.add_count("z", 2);
    table.extend(["x", "z"]);

    assert!(
        !table.contains(&"y"),
        "zero add_count must not insert an entry"
    );
    assert_eq!(table.count(&"x"), 2, "x should be incremented twice");
    assert_eq!(
        table.count(&"z"),
        3,
        "z should accumulate add_count and extend"
    );

    let mut raw = HashMap::new();
    raw.insert("x", 4);
    raw.insert("zero", 0);
    raw.insert("w", 1);

    let from_raw = Frequency::from(raw);
    assert!(
        !from_raw.contains(&"zero"),
        "From<HashMap> must drop zero-count entries"
    );
    assert_eq!(
        from_raw.as_map().len(),
        2,
        "as_map should expose only non-zero entries"
    );

    table.merge(from_raw);
    assert_eq!(table.count(&"x"), 6, "merge should sum overlapping keys");
    assert_eq!(table.count(&"w"), 1, "merge should insert new keys");

    let map = table.into_map();
    assert_eq!(
        map.get(&"x"),
        Some(&6),
        "into_map should preserve accumulated counts"
    );
    assert_eq!(
        map.get(&"z"),
        Some(&3),
        "into_map should retain existing counts"
    );

    let mut saturated = Frequency::new();
    saturated.add_count("max", usize::MAX);
    saturated.add("max");
    assert_eq!(
        saturated.count(&"max"),
        usize::MAX,
        "incrementing past usize::MAX should saturate"
    );
    saturated.add("other");
    assert_eq!(
        saturated.total(),
        usize::MAX,
        "total count should saturate at usize::MAX"
    );
}
