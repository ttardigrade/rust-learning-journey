// PROBLÈMES (RareCode — Journey 11, problèmes 7 et 8,
//            « Vector of Tuples with Totals » et « Improved Vector of Tuples with Totals »)
//
// Écris une fonction  append_total  qui prend un vecteur de tuples (i32, i32) et renvoie
// un nouveau vecteur : les mêmes tuples, dans le même ordre, suivis d'un dernier tuple
// (somme des premiers éléments, somme des seconds éléments).
//
// Exemple :
//   [(1, 2), (3, 4), (5, 6), (4, 8), (6, 9)]
//   -> [(1, 2), (3, 4), (5, 6), (4, 8), (6, 9), (19, 29)]
//
// Étape 1 (problème 7) : écris-la en parcourant le vecteur PAR INDICES. Lance cargo test.
// Étape 2 (problème 8) : réécris-la en DÉSTRUCTURANT chaque tuple dans la boucle for,
//                        sans aucun indice. Relance cargo test.
//
// (écris ta fonction ici)

pub fn append_total(v: Vec<(i32, i32)>) -> Vec<(i32, i32)> {
    let mut a = vec![];
    let mut sum_0 = 0;
    let mut sum_1 = 0;
    for (b, c) in v.into_iter() {
        a.push((b, c));
        sum_0 += b;
        sum_1 += c;
    }

    a.push((sum_0, sum_1));
    a
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exemple_rarecode() {
        let v = vec![(1, 2), (3, 4), (5, 6), (4, 8), (6, 9)];
        assert_eq!(
            append_total(v),
            vec![(1, 2), (3, 4), (5, 6), (4, 8), (6, 9), (19, 29)]
        );
    }

    #[test]
    fn vecteur_vide() {
        assert_eq!(append_total(vec![]), vec![(0, 0)]);
    }

    #[test]
    fn un_seul_tuple_negatif() {
        assert_eq!(append_total(vec![(-3, 5)]), vec![(-3, 5), (-3, 5)]);
    }
}
