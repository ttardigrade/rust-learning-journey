// Rappel actif RareCode — Journey 15, « Range into Set ».
//
// Écris ici la fonction demandée par la spécification RareCode.
// Déduis toi-même les imports et la signature à partir de la spécification
// et des tests d'intégration. N'ajoute pas de fonction main.
//
// La fonction doit recevoir le début et la fin d'une range exclusive,
// construire un HashSet<i32> contenant toutes les valeurs de cette range,
// puis retourner ce HashSet.

use std::collections::HashSet;

pub fn collect_range_to_set(a: i32, b: i32) -> HashSet<i32> {
    let mut set = HashSet::new();

    for i in a..b {
        set.insert(i);
    }

    set
}
