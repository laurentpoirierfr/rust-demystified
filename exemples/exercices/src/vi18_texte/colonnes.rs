//! VI.18.2 : un bon de préparation en colonnes, quels que soient les libellés.

use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthStr;

/// Le libellé tenu dans `largeur` colonnes d'écran : complété par des espaces,
/// ou coupé entre deux graphèmes et terminé par « … ».
pub fn cadrer(libelle: &str, largeur: usize) -> String {
    if libelle.width() <= largeur {
        return format!("{libelle}{}", " ".repeat(largeur - libelle.width()));
    }
    let mut sortie = String::new();
    let mut occupe = 0;
    for g in libelle.graphemes(true) {
        let w = g.width();
        if occupe + w + 1 > largeur {
            break;
        }
        sortie.push_str(g);
        occupe += w;
    }
    sortie.push('…');
    occupe += 1;
    sortie + &" ".repeat(largeur - occupe)
}

/// Une ligne du bon : libellé sur 12 colonnes, puis la quantité.
pub fn ligne(libelle: &str, quantite: u32) -> String {
    format!("{} | {quantite:>3}", cadrer(libelle, 12))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toutes_les_lignes_ont_la_meme_largeur() {
        let lignes = [
            ligne("Moulin", 1),
            ligne("Théière", 2),
            ligne("急須 (théière)", 3),
            ligne("Thé 🍵 vert sencha", 10),
        ];
        assert_eq!(lignes[1], "Théière      |   2");
        assert_eq!(lignes[2], "急須 (théiè… |   3");
        assert_eq!(lignes[3], "Thé 🍵 vert… |  10");
        assert!(lignes.iter().all(|l| l.width() == 18));
        // Un idéogramme qui ne tiendrait qu'à moitié est laissé, et remplacé par une espace.
        assert_eq!(cadrer("急須急須急須", 8), "急須急… ");
        // `format!("{:<12}")` compte des caractères, pas des colonnes :
        assert_eq!(format!("{:<12}|", "急須").width(), 15);
    }
}
