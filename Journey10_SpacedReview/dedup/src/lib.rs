// PROBLÈME (RareCode — Journey 10, « Vector Deduplication with HashSet »)
//
// Écris une fonction  dedup  qui prend un  Vec<i32>  et renvoie un  Vec<i32>
// contenant les mêmes valeurs, mais SANS DOUBLON.
//
// Méthode imposée par l'énoncé RareCode : transformer le vecteur en ensemble
// (HashSet), puis l'ensemble de nouveau en vecteur.
// Un set ne garde pas l'ordre : le vecteur renvoyé peut être dans n'importe quel
// ordre (les tests trient le résultat avant de le comparer).
//
// Exemples (après tri) :
//   [1, 2, 2, 3, 4, 4, 4, 5, 1]  -> [1, 2, 3, 4, 5]
//   [7, 7, 7]                    -> [7]
//   [3, 1, 2]                    -> [1, 2, 3]
//   []                           -> []
//
// (écris ta fonction ici, puis dans ce dossier : cargo test)

use std::collections::HashSet;

pub fn dedup(v: Vec<i32>) -> Vec<i32> {
    let set: HashSet<i32> = v.into_iter().collect();
    let vec: Vec<i32> = set.into_iter().collect();
    vec
}

#[cfg(test)]
mod tests {
    use super::*;

    fn trie(mut v: Vec<i32>) -> Vec<i32> {
        v.sort();
        v
    }

    #[test]
    fn plusieurs_doublons() {
        assert_eq!(
            trie(dedup(vec![1, 2, 2, 3, 4, 4, 4, 5, 1])),
            vec![1, 2, 3, 4, 5]
        );
    }

    #[test]
    fn tout_identique() {
        assert_eq!(trie(dedup(vec![7, 7, 7])), vec![7]);
    }

    #[test]
    fn aucun_doublon() {
        assert_eq!(trie(dedup(vec![3, 1, 2])), vec![1, 2, 3]);
    }

    #[test]
    fn vecteur_vide() {
        assert_eq!(dedup(vec![]), Vec::<i32>::new());
    }
}
