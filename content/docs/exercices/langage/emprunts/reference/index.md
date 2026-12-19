---
title: "VI.4.2 La ligne la plus chère"
weight: 2
---

# VI.4.2 La ligne la plus chère

*Reprend le chapitre [II.4 Les emprunts](../../../../langage/emprunts/) · référence rendue, `iter_mut`*

## L'énoncé

Écrire `plus_chere(lignes: &[Ligne]) -> Option<&Ligne>`, qui rend la ligne au plus gros total sans rien copier, et `augmenter(lignes: &mut [Ligne], pourcent: u32)`, qui augmente tous les prix en place.

## Les tests à faire passer

Ils sont dans [`src/vi04_emprunts/reference.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/exercices/src/vi04_emprunts/reference.rs), sous la solution : écrire sa propre version dans un projet à part, avec ces tests, puis `cargo test`.

```rust
#[cfg(test)]
mod tests {
    use super::*;

    fn panier() -> Vec<Ligne> {
        vec![
            Ligne {
                reference: "CAF-0042",
                prix_centimes: 3490,
                quantite: 1,
            },
            Ligne {
                reference: "THE-0031",
                prix_centimes: 890,
                quantite: 5,
            },
        ]
    }

    #[test]
    fn la_plus_chere_est_une_reference_dans_le_panier() {
        let lignes = panier();
        let ligne = plus_chere(&lignes).expect("panier non vide");
        assert_eq!(ligne.reference, "THE-0031");
        assert!(std::ptr::eq(ligne, &lignes[1]));
        assert_eq!(plus_chere(&[]), None);
    }

    #[test]
    fn augmenter_en_place() {
        let mut lignes = panier();
        augmenter(&mut lignes, 10);
        assert_eq!(lignes[0].prix_centimes, 3839);
        assert_eq!(lignes[1].prix_centimes, 979);
    }
}
```

{{% details title="Un indice" %}}
`iter()` donne des `&Ligne`, `max_by_key` en garde une. `iter_mut()` donne des `&mut Ligne`, qu'on modifie par leurs champs.
{{% /details %}}

{{% details title="La solution" %}}
```rust
/// Une ligne du panier, avec son prix unitaire.
#[derive(Debug, PartialEq)]
pub struct Ligne {
    pub reference: &'static str,
    pub prix_centimes: u32,
    pub quantite: u32,
}

/// La ligne qui coûte le plus cher au total, sans rien copier.
pub fn plus_chere(lignes: &[Ligne]) -> Option<&Ligne> {
    lignes.iter().max_by_key(|l| l.prix_centimes * l.quantite)
}

/// Augmente tous les prix de `pourcent`, en place.
pub fn augmenter(lignes: &mut [Ligne], pourcent: u32) {
    for ligne in lignes.iter_mut() {
        ligne.prix_centimes += ligne.prix_centimes * pourcent / 100;
    }
}
```

`plus_chere` rend une référence vers un élément du tableau emprunté : le test le vérifie avec `std::ptr::eq`, c'est la même adresse, pas une copie. La signature, sans annotation, dit que le résultat vit aussi longtemps que `lignes` (règles d'élision, chapitre II.5) : impossible de le garder après avoir libéré le panier. `augmenter` prend `&mut [Ligne]` plutôt que `&mut Vec<Ligne>` : elle modifie les lignes, pas leur nombre, et accepte aussi un tableau ou une tranche.

Sortie du script [`demo.sh`](../cadeau/demo.sh) : [`resultats.txt`](resultats.txt).

```text
-- cargo test vi04_emprunts::reference::
   test vi04_emprunts::reference::tests::augmenter_en_place ... ok
   test vi04_emprunts::reference::tests::la_plus_chere_est_une_reference_dans_le_panier ... ok
   test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; … filtered out; finished in …s
```
{{% /details %}}
