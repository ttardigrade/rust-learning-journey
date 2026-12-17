use reverse_range_with_step::reverse_range_with_step;

#[test]
fn step_two_reverses_the_inclusive_range() {
    assert_eq!(
        reverse_range_with_step(2),
        vec![10, 8, 6, 4, 2, 0]
    );
}

#[test]
fn step_three_reverses_the_inclusive_range() {
    assert_eq!(reverse_range_with_step(3), vec![10, 7, 4, 1]);
}

#[test]
fn step_one_keeps_every_value_in_reverse() {
    assert_eq!(
        reverse_range_with_step(1),
        vec![10, 9, 8, 7, 6, 5, 4, 3, 2, 1, 0]
    );
}
