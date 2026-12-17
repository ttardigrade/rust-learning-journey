use std::collections::HashMap;

use does_k_exist::does_k_exist;

#[test]
fn returns_one_for_an_existing_key() {
    let mut hm = HashMap::new();
    hm.insert(7_i32, 99_i64);
    let key = 7_i32;

    assert_eq!(does_k_exist(hm, &key), 1);
}

#[test]
fn returns_zero_for_a_missing_key() {
    let mut hm = HashMap::new();
    hm.insert(7_i32, 99_i64);
    let key = 3_i32;

    assert_eq!(does_k_exist(hm, &key), 0);
}

#[test]
fn returns_zero_for_an_empty_map() {
    let hm: HashMap<i32, i64> = HashMap::new();
    let key = 0_i32;

    assert_eq!(does_k_exist(hm, &key), 0);
}
