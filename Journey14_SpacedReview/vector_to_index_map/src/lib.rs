// PROBLÈME (RareCode — Journey 14, « HashMap Vector to key-value »)
//
// Écris une fonction  vector_to_index_map  qui prend un  Vec<i32>
// et renvoie un  HashMap<i32, usize>.
//   - clé    = un élément du vecteur
//   - valeur = l'indice (la position) où cet élément apparaît
// Si un même nombre apparaît plusieurs fois, on garde SON DERNIER indice.
//
// Exemples :
//   [5, 7, 5, 9]     -> {5: 2, 7: 1, 9: 3}   (5 est en position 0 puis 2 -> on garde 2)
//   [1, 2, 3, 4, 5]  -> {1: 0, 2: 1, 3: 2, 4: 3, 5: 4}
//   [10, 10, 10]     -> {10: 2}
//   []               -> {}
//
// (écris ta fonction ici, puis dans ce dossier : cargo test)

use std::collections::HashMap;

pub fn vector_to_index_map(v: Vec<i32>) -> HashMap<i32, usize> {
    let mut map = HashMap::new();
    for i in 0..v.len() {
        map.insert(v[i], i);
    }
    map
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[test]
    fn exemple_doublon() {
        let attendu: HashMap<i32, usize> = [(5, 2usize), (7, 1), (9, 3)].into_iter().collect();
        assert_eq!(vector_to_index_map(vec![5, 7, 5, 9]), attendu);
    }

    #[test]
    fn sans_doublon() {
        let attendu: HashMap<i32, usize> = [(1, 0usize), (2, 1), (3, 2), (4, 3), (5, 4)]
            .into_iter()
            .collect();
        assert_eq!(vector_to_index_map(vec![1, 2, 3, 4, 5]), attendu);
    }

    #[test]
    fn dernier_indice_gagne() {
        let attendu: HashMap<i32, usize> = [(10, 2usize)].into_iter().collect();
        assert_eq!(vector_to_index_map(vec![10, 10, 10]), attendu);
    }

    #[test]
    fn vecteur_vide() {
        let attendu: HashMap<i32, usize> = HashMap::new();
        assert_eq!(vector_to_index_map(vec![]), attendu);
    }
}
