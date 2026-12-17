// Rappel actif RareCode — Journey 15, « Range Reverse Step ».
//
// Écris la fonction demandée par la spécification RareCode.
// Déduis toi-même l'import et la signature à partir des tests.
//
// La fonction reçoit un pas de type usize et renvoie les valeurs de la
// range inclusive 0..=10, dans l'ordre inverse, en avançant selon ce pas.

pub fn reverse_range_with_step(step: usize) -> Vec<i32> {
    let range: std::ops::RangeInclusive<i32> = 0..=10;

    range.rev().step_by(step).collect()
}
