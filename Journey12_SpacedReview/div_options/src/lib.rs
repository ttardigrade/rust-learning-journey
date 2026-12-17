// Rappel actif RareCode — Journey 12, « Options ».
//
// Écris la fonction demandée par la spécification RareCode.
// Déduis toi-même les imports et la signature à partir des tests.
//
// Effectue une division sûre : si l'une des deux valeurs est absente,
// ou si le diviseur vaut zéro, le résultat doit représenter l'absence
// de résultat. Sinon, renvoie le quotient dans une valeur présente.
// a / b

pub fn div_options(a: Option<i32>, b: Option<i32>) -> Option<i32> {
    if b.is_none() || b.unwrap() == 0 || a.is_none() {
        None
    } else if a.unwrap() == 0 {
        Some(0)
    } else {
        Some(a.unwrap() / b.unwrap())
    }
}
