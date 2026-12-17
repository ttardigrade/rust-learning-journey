use std::collections::HashMap;

use count_occurrences::count_occurrences;

#[test]
fn counts_each_value() {
    let values = vec![2, 5, 2, 2, 5, 9];

    let mut expected = HashMap::new();
    expected.insert(2, 3);
    expected.insert(5, 2);
    expected.insert(9, 1);

    assert_eq!(count_occurrences(values), expected);
}

#[test]
fn handles_an_empty_vector() {
    let values: Vec<i32> = Vec::new();
    let expected: HashMap<i32, i32> = HashMap::new();

    assert_eq!(count_occurrences(values), expected);
}

#[test]
fn counts_negative_values() {
    let values = vec![-1, -1, 0, 3, 0];

    let mut expected = HashMap::new();
    expected.insert(-1, 2);
    expected.insert(0, 2);
    expected.insert(3, 1);

    assert_eq!(count_occurrences(values), expected);
}
