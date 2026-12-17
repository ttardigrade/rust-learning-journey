use odd_descending::odd_descending;

#[test]
fn reproduces_the_rarecode_example() {
    assert_eq!(
        odd_descending(20),
        vec![19, 17, 15, 13, 11, 9, 7, 5, 3, 1]
    );
}

#[test]
fn excludes_the_upper_bound() {
    assert_eq!(odd_descending(9), vec![7, 5, 3, 1]);
}

#[test]
fn returns_an_empty_vector_when_no_positive_odd_value_is_below_end() {
    assert_eq!(odd_descending(1), Vec::<i32>::new());
}
