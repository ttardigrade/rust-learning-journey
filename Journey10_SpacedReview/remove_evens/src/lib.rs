// PROBLÈME (RareCode — Journey 10, « Filtering HashSet Elements »)
//
// Écris une fonction  remove_evens  qui prend un  HashSet<i32>  et renvoie un
// NOUVEAU  HashSet<i32>  ne contenant que les nombres IMPAIRS du set reçu.
//
// Méthode attendue par RareCode : créer un nouveau set mutable, convertir le set
// reçu en itérateur, le parcourir, et insérer chaque élément impair dans le nouveau set.
//
// Exemples :
//   {1, 2, 3, 4, 5, 6, 7, 8, 9, 10}  -> {1, 3, 5, 7, 9}
//   {2, 4, 6}                        -> {}
//   {-3, -2, 0, 7}                   -> {-3, 7}
//   {}                               -> {}
//
// (écris ta fonction ici, puis dans ce dossier : cargo test)

use std::collections::HashSet;

pub fn remove_evens(s: HashSet<i32>) -> HashSet<i32> {
    let mut a = HashSet::new();
    for i in s.into_iter() {
        if i % 2 != 0 {
            a.insert(i);
        }
    }
    a
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn un_a_dix() {
        let attendu: HashSet<i32> = HashSet::from([1, 3, 5, 7, 9]);
        assert_eq!(
            remove_evens(HashSet::from([1, 2, 3, 4, 5, 6, 7, 8, 9, 10])),
            attendu
        );
    }

    #[test]
    fn que_des_pairs() {
        assert_eq!(remove_evens(HashSet::from([2, 4, 6])), HashSet::new());
    }

    #[test]
    fn negatifs_et_zero() {
        let attendu: HashSet<i32> = HashSet::from([-3, 7]);
        assert_eq!(remove_evens(HashSet::from([-3, -2, 0, 7])), attendu);
    }

    #[test]
    fn set_vide() {
        assert_eq!(remove_evens(HashSet::new()), HashSet::new());
    }
}
