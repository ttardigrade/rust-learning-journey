// Rappel actif RareCode — Journey 14, « HashMaps ».
//
// Écris la fonction demandée par la spécification RareCode.
// Déduis toi-même les imports et la signature à partir des tests.
//
// Reçois un vecteur de i32 et renvoie une table contenant, pour chaque
// valeur, le nombre de fois où elle apparaît dans le vecteur.
// Un vecteur vide produit une table vide.

use std::collections::HashMap;

pub fn count_occurrences(v: Vec<i32>) -> HashMap<i32, i32> {
    let mut map = HashMap::new();

    for i in 0..v.len() {
        if map.get(&v[i]).is_none() {
            map.insert(v[i], 1);
        } else {
            if let Some(count) = map.get_mut(&v[i]) {
                *count += 1;
            }
        }
    }

    map
}
