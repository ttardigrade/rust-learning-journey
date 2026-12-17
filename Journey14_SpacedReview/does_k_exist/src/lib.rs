// Rappel actif RareCode — Journey 14, « HashMaps ».
//
// Écris la fonction demandée par la spécification RareCode.
// Déduis toi-même les imports et la signature à partir des tests.
//
// La fonction reçoit une table associant des clés i32 à des valeurs i64,
// ainsi qu'une référence vers une clé i32.
// Elle renvoie 1 si la clé est présente dans la table, et 0 sinon.
// La recherche doit utiliser la clé empruntée.

use std::collections::HashMap;

pub fn does_k_exist(h: HashMap<i32, i64>, k: &i32) -> i32 {
    if h.get(k).is_some() {
        1
    } else {
        0
    }
}
