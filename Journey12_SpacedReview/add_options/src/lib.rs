// Rappel actif RareCode — Journey 12, « Combining Option Values with Arithmetic Operations ».
//
// Écris la fonction demandée par la spécification RareCode.
// Déduis toi-même l'import et la signature à partir des tests.
//
// La fonction reçoit deux options contenant des i32 et les additionne.
// Si l'une des deux options vaut None, le résultat doit être None.
// Sinon, le résultat doit contenir la somme dans Some.

pub fn add_opt(a: Option<i32>, b: Option<i32>) -> Option<i32> {
    if a.is_none() || b.is_none() {
        None
    } else {
        Some(a.unwrap() + b.unwrap())
    }
}
