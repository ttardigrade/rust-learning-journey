// PROBLÈME (RareCode — Journey 11, problème 5, « Tuple Function Parameter and Multiplication »)
//
// Écris une fonction  product_of_coordinates  qui prend un tuple de trois i32
// représentant une coordonnée (x, y, z) et renvoie leur produit (un i32).
//
// Exemple :
//   (12, 6, 5)  -> 360
//
// (écris ta fonction ici, puis dans ce dossier : cargo test)

pub fn product_of_coordinates((x, y, z): (i32, i32, i32)) -> i32 {
    x * y * z
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exemple_rarecode() {
        assert_eq!(product_of_coordinates((12, 6, 5)), 360);
    }

    #[test]
    fn que_des_un() {
        assert_eq!(product_of_coordinates((1, 1, 1)), 1);
    }

    #[test]
    fn un_zero() {
        assert_eq!(product_of_coordinates((0, 5, 7)), 0);
    }

    #[test]
    fn negatifs() {
        assert_eq!(product_of_coordinates((-2, 3, 4)), -24);
        assert_eq!(product_of_coordinates((-1, -1, -1)), -1);
    }
}
