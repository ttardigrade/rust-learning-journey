use add_options::add_opt;

#[test]
fn adds_two_present_values() {
    assert_eq!(add_opt(Some(5), Some(10)), Some(15));
}

#[test]
fn returns_none_when_the_second_value_is_absent() {
    assert_eq!(add_opt(Some(5), None), None);
}

#[test]
fn returns_none_when_the_first_value_is_absent() {
    assert_eq!(add_opt(None, Some(10)), None);
}

#[test]
fn returns_none_when_both_values_are_absent() {
    assert_eq!(add_opt(None, None), None);
}
