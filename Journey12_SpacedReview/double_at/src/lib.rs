// Rappel actif RareCode — Journey 12, « Vector Modification with Option Types ».
//
// Écris la fonction demandée par la spécification RareCode.
// Déduis toi-même l'import et la signature à partir des tests.
//
// La fonction reçoit une référence vers un vecteur de i32 et un indice.
// Si l'indice existe, elle renvoie un nouveau vecteur où la valeur située
// à cet indice a été multipliée par 2. Le vecteur d'origine doit rester inchangé.
// Si l'indice est hors limites, elle renvoie None.

pub fn double_at(v: &Vec<i32>, k: usize) -> Option<Vec<i32>> {
    if k >= v.len() {
        return None;
    }
    let mut result = v.clone();
    result[k] *= 2;
    Some(result)
}
