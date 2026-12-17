// ─────────────────────────────────────────────────────────────────────────
// PROBLÈME (RareCode — Journey 14, « HashMap Equation »)
//
// Écris une fonction `evenness` qui prend un vecteur d'entiers et renvoie un
// HashMap. Chaque élément du vecteur est une CLÉ ; sa VALEUR est `true` si
// l'élément est pair, `false` s'il est impair.
// Si un même nombre apparaît plusieurs fois, on garde le DERNIER résultat.
//
// Exemples :
//   [1, 2, 3, 4]  ->  {1: false, 2: true, 3: false, 4: true}
//   [4, 7, 4, 9]  ->  {4: true,  7: false, 9: false}
//   []            ->  {}
//
// À TOI d'écrire, au-dessus du bloc de tests :
//   - l'import nécessaire,
//   - la signature de `evenness` (déduis-la des tests et des types attendus),
//   - le corps.
// Rien n'est pré-écrit. Ne regarde pas ton ancienne capture : c'est un rappel.
// Lance ensuite :  cargo test
// ─────────────────────────────────────────────────────────────────────────

use std::collections::HashMap;

pub fn evenness(v: Vec<i32>) -> HashMap<i32, bool> {
    let mut map = HashMap::new();

    for i in v {
        if i % 2 == 0 {
            map.insert(i, true);
        } else {
            map.insert(i, false);
        }
    }

    map
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[test]
    fn exemple_1() {
        let attendu: HashMap<i32, bool> = [(1, false), (2, true), (3, false), (4, true)]
            .into_iter()
            .collect();
        assert_eq!(evenness(vec![1, 2, 3, 4]), attendu);
    }

    #[test]
    fn exemple_2() {
        let attendu: HashMap<i32, bool> = [(4, true), (7, false), (9, false)].into_iter().collect();
        assert_eq!(evenness(vec![4, 7, 4, 9]), attendu);
    }

    #[test]
    fn doublons() {
        let attendu: HashMap<i32, bool> = [(2, true), (3, false)].into_iter().collect();
        assert_eq!(evenness(vec![2, 2, 2, 3]), attendu);
    }

    #[test]
    fn vecteur_vide() {
        let attendu: HashMap<i32, bool> = HashMap::new();
        assert_eq!(evenness(vec![]), attendu);
    }
}
