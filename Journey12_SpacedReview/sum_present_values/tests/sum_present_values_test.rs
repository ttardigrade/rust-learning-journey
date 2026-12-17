use sum_present_values::sum_present_values;

#[test]
fn sums_present_values() {
    let values = vec![Some(2), None, Some(5), Some(-1), None];
    assert_eq!(sum_present_values(&values), 6);
}

#[test]
fn empty_collection_has_sum_zero() {
    let values: Vec<Option<i32>> = Vec::new();
    assert_eq!(sum_present_values(&values), 0);
}

#[test]
fn all_absent_values_have_sum_zero() {
    let values = vec![None, None, None];
    assert_eq!(sum_present_values(&values), 0);
}
