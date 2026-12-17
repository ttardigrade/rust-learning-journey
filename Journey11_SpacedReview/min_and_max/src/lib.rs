// PROBLÈME (RareCode — Journey 11, problème 6, « Tuple Return Value for Min and Max »)
//
// Écris une fonction  min_and_max  qui prend deux i32 et renvoie un tuple
// contenant le plus petit puis le plus grand, dans cet ordre.
//
// Exemples :
//   5, 3      -> (3, 5)
//   -5, 7     -> (-5, 7)
//   100, -100 -> (-100, 100)
//
// (écris ta fonction ici, puis dans ce dossier : cargo test)

pub fn min_and_max(x: i32, y: i32) -> (i32, i32) {
    if x <= y {
        (x, y)
    } else {
        (y, x)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn premier_plus_grand() {
        assert_eq!(min_and_max(5, 3), (3, 5));
    }

    #[test]
    fn deja_dans_l_ordre() {
        assert_eq!(min_and_max(-5, 7), (-5, 7));
    }

    #[test]
    fn opposes() {
        assert_eq!(min_and_max(100, -100), (-100, 100));
    }

    #[test]
    fn egaux() {
        assert_eq!(min_and_max(4, 4), (4, 4));
    }
}
