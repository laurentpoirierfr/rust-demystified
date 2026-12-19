---
title: "VI.18.2 Le bon de préparation en colonnes"
weight: 2
---

# VI.18.2 Le bon de préparation en colonnes

*Reprend le chapitre [III.1 Le texte](../../../../bibliotheque/texte/) · `unicode-width`, graphèmes, troncature*

## L'énoncé

Écrire `cadrer(libelle, largeur) -> String`, qui fait tenir un libellé dans `largeur` colonnes d'écran, complété par des espaces ou coupé et terminé par « … », puis `ligne(libelle, quantite)`, une ligne du bon de préparation. Toutes les lignes doivent avoir la même largeur, y compris avec un libellé japonais ou un émoji.

## Les tests à faire passer

Ils sont dans [`src/vi18_texte/colonnes.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/exercices/src/vi18_texte/colonnes.rs), sous la solution : écrire sa propre version dans un projet à part, avec ces tests, puis `cargo test`.

```rust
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
```

{{% details title="Un indice" %}}
`width()` de unicode-width compte deux colonnes pour un idéogramme ou un émoji. `graphemes(true)` de unicode-segmentation découpe en caractères perçus : couper entre deux graphèmes ne sépare jamais une lettre de son accent.
{{% /details %}}

{{% details title="La solution" %}}
```rust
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
```

`format!("{:<12}")` complète jusqu'à 12 **caractères** : deux idéogrammes y comptent pour deux, alors qu'ils occupent quatre colonnes, et la ligne déborde, comme le montre la dernière assertion. `cadrer` mesure en colonnes et complète lui-même. Pour couper, il avance graphème par graphème en gardant une colonne pour « … » ; un idéogramme qui ne tiendrait qu'à moitié est laissé, et l'espace manquant est complété. Un graphème peut faire plusieurs points de code (une lettre et son accent, un drapeau) : le couper au milieu afficherait un caractère cassé.

Sortie du script [`demo.sh`](../comparer/demo.sh) : [`resultats.txt`](resultats.txt).

```text
-- cargo test vi18_texte::colonnes::
   test vi18_texte::colonnes::tests::toutes_les_lignes_ont_la_meme_largeur ... ok
   test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; … filtered out; finished in …s
```
{{% /details %}}
