// PROBLÈME (RareCode — Journey 10, « Increment all elements of the set »)
//
// Écris une fonction  inc_set  qui prend un  HashSet<i32>  et renvoie un
// NOUVEAU  HashSet<i32>  où chaque élément du set reçu est augmenté de 1.
//
// Exemples :
//   {0, -5, 1, 2, 3}  -> {1, -4, 2, 3, 4}
//   {10}              -> {11}
//   {}                -> {}
//
// (écris ta fonction ici, puis dans ce dossier : cargo test)

use std::collections::HashSet;

pub fn inc_set(s: HashSet<i32>) -> HashSet<i32> {
    let mut v: Vec<i32> = s.into_iter().collect();
    for i in 0..v.len() {
        v[i] += 1;
    }
    v.into_iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn exemple_rarecode() {
        let attendu: HashSet<i32> = HashSet::from([1, -4, 2, 3, 4]);
        assert_eq!(inc_set(HashSet::from([0, -5, 1, 2, 3])), attendu);
    }

    #[test]
    fn un_seul_element() {
        let attendu: HashSet<i32> = HashSet::from([11]);
        assert_eq!(inc_set(HashSet::from([10])), attendu);
    }

    #[test]
    fn set_vide() {
        assert_eq!(inc_set(HashSet::new()), HashSet::new());
    }
}
