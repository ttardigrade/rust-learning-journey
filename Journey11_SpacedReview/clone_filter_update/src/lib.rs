// PROBLÈME (RareCode — Journey 11, problème 13, « Filtering and Transforming Tuple Vectors »)
//
// Écris une fonction  clone_filter_update  qui prend une RÉFÉRENCE vers un vecteur de
// tuples (i32, bool) et renvoie un nouveau vecteur de tuples (i32, bool) :
//   - on garde seulement les tuples dont le premier élément est pair ;
//   - dans ceux qu'on garde, le second élément devient true.
// Le second élément reçu vaut toujours false. Vecteur vide, ou aucun nombre pair : on
// renvoie un vecteur vide.
// Consigne de l'énoncé RareCode : boucler sur un clone de l'entrée, pas sur l'entrée.
//
// Exemples :
//   [(2, false), (3, false), (4, false)]  -> [(2, true), (4, true)]
//   [(1, false), (5, false)]              -> []
//
// (écris ta fonction ici, puis dans ce dossier : cargo test)

pub fn clone_filter_update(v: &Vec<(i32, bool)>) -> Vec<(i32, bool)> {
    let a = v.clone(); // &()
    let mut b = vec![];

    for (c, _) in a.into_iter() {
        if c % 2 == 0 {
            b.push((c, true));
        }
    }
    b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exemple_rarecode_1() {
        let v = vec![(2, false), (3, false), (4, false)];
        assert_eq!(clone_filter_update(&v), vec![(2, true), (4, true)]);
    }

    #[test]
    fn aucun_pair() {
        let v = vec![(1, false), (5, false)];
        assert_eq!(clone_filter_update(&v), vec![]);
    }

    #[test]
    fn vecteur_vide() {
        let v: Vec<(i32, bool)> = vec![];
        assert_eq!(clone_filter_update(&v), vec![]);
    }

    #[test]
    fn negatifs_et_zero() {
        let v = vec![(-2, false), (0, false), (-3, false)];
        assert_eq!(clone_filter_update(&v), vec![(-2, true), (0, true)]);
    }

    #[test]
    fn original_intact() {
        let v = vec![(2, false), (3, false)];
        let _ = clone_filter_update(&v);
        assert_eq!(v, vec![(2, false), (3, false)]);
    }
}
