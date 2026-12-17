// Rappel actif RareCode — Journey 14, « HashMaps ».
//
// Écris la fonction demandée par la spécification RareCode.
// Déduis toi-même les imports et la signature à partir des tests.
//
// Transforme un vecteur de i32 en table associant chaque valeur à son
// premier indice d'apparition. Si une valeur apparaît plusieurs fois,
// son premier indice doit être conservé.
// Un vecteur vide produit une table vide.

use std::collections::HashMap;

pub fn first_indices(v: Vec<i32>) -> HashMap<i32, usize> {
    let mut map = HashMap::new();

    for i in 0..v.len() {
        if map.get(&v[i]).is_none() {
            map.insert(v[i], i);
        }
    }

    map
}
