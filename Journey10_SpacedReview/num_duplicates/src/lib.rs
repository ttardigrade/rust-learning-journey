// PROBLÈME (RareCode — Journey 10, « Counting Duplicate Items in a Vector »)
//
// Écris une fonction  num_duplicates  qui prend un  Vec<i32>
// et renvoie un  usize : le nombre d'éléments en double dans le vecteur.
//
// Méthode imposée par l'énoncé RareCode : comparer la longueur du vecteur
// à la longueur de l'ensemble (HashSet) obtenu à partir de ce vecteur.
//
// Exemples :
//   [1, 2, 2, 3, 4, 4, 4, 5, 1]  -> 4
//   [1, 2, 3, 4, 5]              -> 0
//   [7, 7, 7]                    -> 2
//   []                           -> 0
//
// (écris ta fonction ici, puis dans ce dossier : cargo test)

use std::collections::HashSet;

pub fn num_duplicates(v: Vec<i32>) -> usize {
    let vlen = v.len();
    let set: HashSet<i32> = v.into_iter().collect();
    vlen - set.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plusieurs_doublons() {
        assert_eq!(num_duplicates(vec![1, 2, 2, 3, 4, 4, 4, 5, 1]), 4);
    }

    #[test]
    fn aucun_doublon() {
        assert_eq!(num_duplicates(vec![1, 2, 3, 4, 5]), 0);
    }

    #[test]
    fn tout_identique() {
        assert_eq!(num_duplicates(vec![7, 7, 7]), 2);
    }

    #[test]
    fn vecteur_vide() {
        assert_eq!(num_duplicates(vec![]), 0);
    }
}
