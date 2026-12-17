use div_options::div_options;

#[test]
fn divides_present_values() {
    assert_eq!(div_options(Some(10), Some(2)), Some(5));
}

#[test]
fn absent_numerator_produces_none() {
    assert_eq!(div_options(None, Some(2)), None);
}

#[test]
fn absent_denominator_produces_none() {
    assert_eq!(div_options(Some(10), None), None);
}

#[test]
fn zero_denominator_produces_none() {
    assert_eq!(div_options(Some(10), Some(0)), None);
}

#[test]
fn zero_numerator_produces_zero() {
    assert_eq!(div_options(Some(0), Some(5)), Some(0));
}
