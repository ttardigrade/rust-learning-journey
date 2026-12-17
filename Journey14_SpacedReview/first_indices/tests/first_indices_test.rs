use std::collections::HashMap;

use first_indices::first_indices;

#[test]
fn keeps_the_first_index_for_each_value() {
    let values = vec![10, 20, 10, 30, 20];

    let mut expected = HashMap::new();
    expected.insert(10, 0);
    expected.insert(20, 1);
    expected.insert(30, 3);

    assert_eq!(first_indices(values), expected);
}

#[test]
fn handles_an_empty_vector() {
    let values: Vec<i32> = Vec::new();
    let expected: HashMap<i32, usize> = HashMap::new();

    assert_eq!(first_indices(values), expected);
}

#[test]
fn handles_negative_values() {
    let values = vec![-4, 2, -4];

    let mut expected = HashMap::new();
    expected.insert(-4, 0);
    expected.insert(2, 1);

    assert_eq!(first_indices(values), expected);
}
