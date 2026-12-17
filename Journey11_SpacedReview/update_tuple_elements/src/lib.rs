// PROBLÈME (RareCode — Journey 11, problème 12, « Creating a New Tuple from a Reference »)
//
// On te donne un tuple de la forme (Vec<i32>, bool, i32).
// Écris une fonction  update_tuple_elements  qui prend ce tuple PAR RÉFÉRENCE et renvoie
// un NOUVEAU tuple de même forme où :
//   - le vecteur a reçu l'entier 1 à la fin ;
//   - le booléen est inversé (true devient false, false devient true) ;
//   - l'i32 est augmenté de 1.
// Le tuple d'origine ne doit pas changer.
//
// Exemple :
//   ([10, 20], true, 5)  -> ([10, 20, 1], false, 6)
//
// (écris ta fonction ici, puis dans ce dossier : cargo test)

pub fn update_tuple_elements((x, y, z): &(Vec<i32>, bool, i32)) -> (Vec<i32>, bool, i32) {
    let mut a = x.clone();
    a.push(1);
    let b = !y;
    let c = z + 1;
    (a, b, c)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exemple_rarecode() {
        let t = (vec![10, 20], true, 5);
        assert_eq!(update_tuple_elements(&t), (vec![10, 20, 1], false, 6));
    }

    #[test]
    fn original_intact() {
        let t = (vec![10, 20], true, 5);
        let _ = update_tuple_elements(&t);
        assert_eq!(t, (vec![10, 20], true, 5));
    }

    #[test]
    fn vecteur_vide_false_negatif() {
        let t = (vec![], false, -1);
        assert_eq!(update_tuple_elements(&t), (vec![1], true, 0));
    }
}
