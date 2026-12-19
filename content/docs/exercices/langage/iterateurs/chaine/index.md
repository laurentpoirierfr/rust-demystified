---
title: "VI.10.1 Le chiffre d'affaires d'une catégorie"
weight: 1
---

# VI.10.1 Le chiffre d'affaires d'une catégorie

*Reprend le chapitre [II.10 Les closures et les itérateurs](../../../../langage/iterateurs/) · `filter`, `map`, `sum`, `collect`*

## L'énoncé

Écrire `chiffre_affaires(ventes: &[Vente], categorie: &str) -> u64`, hors ventes remboursées, puis `podium(ventes, categorie) -> Vec<u64>`, les trois plus gros totaux de ligne de la catégorie, du plus gros au plus petit. Sans boucle `for` ni variable modifiable pour le premier.

## Les tests à faire passer

Ils sont dans [`src/vi10_iterateurs/chaine.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/exercices/src/vi10_iterateurs/chaine.rs), sous la solution : écrire sa propre version dans un projet à part, avec ces tests, puis `cargo test`.

```rust
#[cfg(test)]
mod tests {
    use super::*;

    fn vente(
        categorie: &'static str,
        prix_centimes: u64,
        quantite: u32,
        remboursee: bool,
    ) -> Vente {
        Vente {
            categorie,
            prix_centimes,
            quantite,
            remboursee,
        }
    }

    fn ventes() -> Vec<Vente> {
        vec![
            vente("thé", 890, 5, false),
            vente("café", 3490, 1, false),
            vente("thé", 4590, 1, true),
            vente("thé", 1290, 2, false),
            vente("thé", 690, 1, false),
            vente("thé", 2990, 1, false),
        ]
    }

    #[test]
    fn hors_remboursements() {
        assert_eq!(chiffre_affaires(&ventes(), "thé"), 4450 + 2580 + 690 + 2990);
        assert_eq!(chiffre_affaires(&ventes(), "épices"), 0);
    }

    #[test]
    fn les_trois_premieres() {
        assert_eq!(podium(&ventes(), "thé"), [4450, 2990, 2580]);
    }
}
```

{{% details title="Un indice" %}}
`sum()` a besoin de connaître le type du résultat : ici, la signature le donne. Pour le podium, `collect` dans un vecteur, puis `sort_unstable_by` et `truncate(3)`.
{{% /details %}}

{{% details title="La solution" %}}
```rust
/// Une ligne de vente.
pub struct Vente {
    pub categorie: &'static str,
    pub prix_centimes: u64,
    pub quantite: u32,
    pub remboursee: bool,
}

/// Le chiffre d'affaires d'une catégorie, hors ventes remboursées.
pub fn chiffre_affaires(ventes: &[Vente], categorie: &str) -> u64 {
    ventes
        .iter()
        .filter(|v| v.categorie == categorie && !v.remboursee)
        .map(|v| v.prix_centimes * v.quantite as u64)
        .sum()
}

/// Les trois plus grosses ventes d'une catégorie, en centimes, de la plus grosse
/// à la plus petite.
pub fn podium(ventes: &[Vente], categorie: &str) -> Vec<u64> {
    let mut totaux: Vec<u64> = ventes
        .iter()
        .filter(|v| v.categorie == categorie && !v.remboursee)
        .map(|v| v.prix_centimes * v.quantite as u64)
        .collect();
    totaux.sort_unstable_by(|a, b| b.cmp(a));
    totaux.truncate(3);
    totaux
}
```

Chaque adaptateur dit une étape de la règle : garder la catégorie sans les remboursements, calculer le total de la ligne, additionner. Aucun vecteur intermédiaire n'est créé : les éléments passent un par un dans la chaîne, que le compilateur réduit à une boucle. Le podium, lui, doit trier : il faut matérialiser les totaux avec `collect`. `b.cmp(a)` inverse l'ordre ; `sort_unstable` suffit, puisque l'ordre entre deux totaux égaux importe peu.

Sortie du script [`demo.sh`](demo.sh) : [`resultats.txt`](resultats.txt).

```text
-- cargo test vi10_iterateurs::chaine::
   test vi10_iterateurs::chaine::tests::hors_remboursements ... ok
   test vi10_iterateurs::chaine::tests::les_trois_premieres ... ok
   test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; … filtered out; finished in …s
```
{{% /details %}}
