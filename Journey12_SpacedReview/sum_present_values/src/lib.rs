// Rappel actif RareCode — Journey 12, « Options ».
//
// Écris la fonction demandée par la spécification RareCode.
// Déduis toi-même les imports et la signature à partir des tests.
//
// La fonction doit additionner les valeurs présentes dans une collection
// de valeurs Option<i32> et ignorer les valeurs absentes.
// Une collection vide ou composée uniquement de None doit produire 0.

pub fn sum_present_values(v: &Vec<Option<i32>>) -> i32 {
    let mut sum = 0;

    for i in 0..v.len() {
        if v[i].is_some() {
            sum += v[i].unwrap();
        }
    }
    sum
}
