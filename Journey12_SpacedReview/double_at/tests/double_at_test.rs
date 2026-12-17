use double_at::double_at;

#[test]
fn doubles_the_value_at_an_existing_index() {
    let values = vec![1, 2, 3];

    assert_eq!(double_at(&values, 1), Some(vec![1, 4, 3]));
    assert_eq!(values, vec![1, 2, 3]);
}

#[test]
fn returns_none_for_an_out_of_bounds_index() {
    let values = vec![1, 2, 3];

    assert_eq!(double_at(&values, 5), None);
}

#[test]
fn returns_none_for_an_empty_vector() {
    let values: Vec<i32> = Vec::new();

    assert_eq!(double_at(&values, 0), None);
}
