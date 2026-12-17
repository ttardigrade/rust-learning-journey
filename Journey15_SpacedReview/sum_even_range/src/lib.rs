use std::ops::Range;

// Rappel actif RareCode — Journey 15, « Sum Even Range ».
//
// Complète la fonction. Elle doit renvoyer la somme de tous les nombres pairs
// contenus dans la range reçue. La borne supérieure de Range est exclue.
pub fn sum_even_range(my_range: Range<i32>) -> i32 {
    let mut sum = 0;

    for a in my_range {
        if a % 2 == 0 {
            sum += a;
        }
    }
    sum
}
