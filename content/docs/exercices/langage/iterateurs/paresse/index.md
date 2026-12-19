---
title: "VI.10.2 Le premier produit disponible"
weight: 2
---

# VI.10.2 Le premier produit disponible

*Reprend le chapitre [II.10 Les closures et les itérateurs](../../../../langage/iterateurs/) · paresse, `find`, closure en paramètre*

## L'énoncé

Écrire `premier_disponible(produits, prix_max, stock, appels) -> Option<&str>`, qui rend le premier produit sous le prix maximal dont le stock est positif. Consulter le stock coûte un appel à l'entrepôt : `stock` est une closure, et `appels` compte les consultations. L'entrepôt ne doit être consulté que pour les produits nécessaires.

## Les tests à faire passer

Ils sont dans [`src/vi10_iterateurs/paresse.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/exercices/src/vi10_iterateurs/paresse.rs), sous la solution : écrire sa propre version dans un projet à part, avec ces tests, puis `cargo test`.

```rust
#[cfg(test)]
mod tests {
    use super::*;

    const PRODUITS: [(&str, u64); 5] = [
        ("théière", 4590),
        ("tasse", 890),
        ("filtre", 390),
        ("moulin", 3490),
        ("bougie", 1890),
    ];

    fn stock(nom: &str) -> u32 {
        if nom == "tasse" { 0 } else { 3 }
    }

    #[test]
    fn s_arrete_au_premier() {
        let appels = Cell::new(0);
        assert_eq!(
            premier_disponible(&PRODUITS, 1000, stock, &appels),
            Some("filtre")
        );
        // « tasse » puis « filtre » : l'entrepôt n'est pas consulté pour les autres.
        assert_eq!(appels.get(), 2);
    }

    #[test]
    fn rien_sous_ce_prix() {
        let appels = Cell::new(0);
        assert_eq!(premier_disponible(&PRODUITS, 100, stock, &appels), None);
        assert_eq!(appels.get(), 0);
    }
}
```

{{% details title="Un indice" %}}
Le prix est connu sans appel : filtrer d'abord par prix. `find` arrête l'itération au premier élément qui satisfait la condition.
{{% /details %}}

{{% details title="La solution" %}}
```rust
use std::cell::Cell;

/// Le premier produit en stock sous un prix donné, en comptant les
/// consultations du stock, qui coûtent un appel à l'entrepôt.
pub fn premier_disponible<'a>(
    produits: &'a [(&'a str, u64)],
    prix_max: u64,
    stock: impl Fn(&str) -> u32,
    appels: &Cell<u32>,
) -> Option<&'a str> {
    produits
        .iter()
        .filter(|(_, prix)| *prix <= prix_max)
        .find(|(nom, _)| {
            appels.set(appels.get() + 1);
            stock(nom) > 0
        })
        .map(|(nom, _)| *nom)
}
```

La chaîne est paresseuse : `filter` et `find` traitent un produit à la fois, et `find` s'arrête dès qu'il trouve. Pour un prix maximal de 10 €, la théière est écartée par le prix sans appel ; la tasse coûte un appel, en rupture ; le filtre, un appel, disponible : fin. Les deux derniers produits ne sont jamais examinés. Placer le filtre de prix après la consultation du stock donnerait le même résultat, avec un appel de plus pour la théière : l'ordre des adaptateurs est un choix de coût. `impl Fn(&str) -> u32` accepte une fonction ou une closure, et les tests passent une fonction ordinaire.

Sortie du script [`demo.sh`](../chaine/demo.sh) : [`resultats.txt`](resultats.txt).

```text
-- cargo test vi10_iterateurs::paresse::
   test vi10_iterateurs::paresse::tests::rien_sous_ce_prix ... ok
   test vi10_iterateurs::paresse::tests::s_arrete_au_premier ... ok
   test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; … filtered out; finished in …s
```
{{% /details %}}
