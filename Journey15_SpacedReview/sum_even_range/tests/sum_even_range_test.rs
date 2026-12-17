use std::ops::Range;

use sum_even_range::sum_even_range;

#[test]
fn reproduces_rarecode_example() {
    let my_range: Range<i32> = 0..5;

    assert_eq!(sum_even_range(my_range), 6);
}

#[test]
fn sums_even_values_in_a_larger_range() {
    assert_eq!(sum_even_range(1..10), 20);
}

#[test]
fn empty_range_has_sum_zero() {
    assert_eq!(sum_even_range(4..4), 0);
}
