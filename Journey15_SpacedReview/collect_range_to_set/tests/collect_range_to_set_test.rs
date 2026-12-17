use std::collections::HashSet;

use collect_range_to_set::collect_range_to_set;

#[test]
fn reproduces_rarecode_example() {
    let expected: HashSet<i32> = (0..10).collect();
    assert_eq!(collect_range_to_set(0, 10), expected);
}

#[test]
fn collects_a_subrange() {
    let expected: HashSet<i32> = (5..8).collect();
    assert_eq!(collect_range_to_set(5, 8), expected);
}

#[test]
fn an_empty_range_produces_an_empty_set() {
    let expected: HashSet<i32> = HashSet::new();
    assert_eq!(collect_range_to_set(4, 4), expected);
}
