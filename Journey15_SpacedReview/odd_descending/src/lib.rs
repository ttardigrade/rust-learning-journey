// Rappel actif RareCode — Journey 15, « Range Odd Descending ».
//
// Écris la fonction demandée par la spécification RareCode.
// Déduis toi-même l'import et la signature à partir des tests.
//
// La fonction reçoit une borne end de type i32 et renvoie, dans un Vec,
// tous les nombres impairs strictement inférieurs à end, en ordre décroissant.

pub fn odd_descending(end: i32) -> Vec<i32> {
    let mut vec = vec![];

    for i in 1..end {
        if i % 2 != 0 {
            vec.push(i);
        }
    }

    vec.into_iter().rev().collect()
}
