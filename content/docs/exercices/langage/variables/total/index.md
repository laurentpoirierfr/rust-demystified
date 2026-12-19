---
title: "VI.1.2 Le total qui déborde"
weight: 2
---

# VI.1.2 Le total qui déborde

*Reprend le chapitre [II.1 Variables, mutabilité et types](../../../../langage/variables/) · `checked_mul`, `checked_sub`, `saturating_sub`*

## L'énoncé

Écrire trois fonctions sur des `u32` : `total_ligne(prix, quantite) -> Option<u32>`, qui rend `None` si le total ne tient pas ; `prix_remise(prix, remise) -> u32`, qui ne rend jamais un prix négatif ; `retirer(stock, quantite) -> Option<u32>`, qui refuse de vendre plus que le stock.

## Les tests à faire passer

Ils sont dans [`src/vi01_variables/total.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/exercices/src/vi01_variables/total.rs), sous la solution : écrire sa propre version dans un projet à part, avec ces tests, puis `cargo test`.

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn total_ordinaire() {
        assert_eq!(total_ligne(3490, 3), Some(10470));
    }

    #[test]
    fn total_trop_grand() {
        // 4 milliards de centimes : 40 millions d'euros, au-delà d'un u32.
        assert_eq!(total_ligne(1_000_000, 5_000), None);
    }

    #[test]
    fn une_remise_ne_rend_pas_un_prix_negatif() {
        assert_eq!(prix_remise(3490, 500), 2990);
        assert_eq!(prix_remise(300, 500), 0);
    }

    #[test]
    fn le_dernier_moulin_ne_se_vend_pas_deux_fois() {
        assert_eq!(retirer(1, 1), Some(0));
        assert_eq!(retirer(0, 1), None);
    }
}
```

{{% details title="Un indice" %}}
Pour chaque fonction, se demander ce que veut le métier quand la borne est atteinte : une erreur à traiter (`checked_`), ou une valeur qui s'arrête à la borne (`saturating_`) ?
{{% /details %}}

{{% details title="La solution" %}}
```rust
/// Le total d'une ligne en centimes, ou `None` s'il ne tient pas dans un `u32`.
pub fn total_ligne(prix_centimes: u32, quantite: u32) -> Option<u32> {
    prix_centimes.checked_mul(quantite)
}

/// Le prix après une remise en centimes : jamais négatif.
pub fn prix_remise(prix_centimes: u32, remise_centimes: u32) -> u32 {
    prix_centimes.saturating_sub(remise_centimes)
}

/// Le stock après une commande, ou `None` s'il ne suffit pas.
pub fn retirer(stock: u32, quantite: u32) -> Option<u32> {
    stock.checked_sub(quantite)
}
```

Le total et le retrait doivent **signaler** le débordement : un total faux ou un stock de 4 milliards de moulins sont des bogues, `checked_` les rend visibles. La remise, elle, a une réponse métier à la borne : un prix ne descend pas sous zéro, `saturating_sub` le dit en un mot. Avec `-` et `*`, le profil `dev` paniquerait et le profil `release` donnerait un résultat faux (chapitre II.1).

Sortie du script [`demo.sh`](../quantite/demo.sh) : [`resultats.txt`](resultats.txt).

```text
-- cargo test vi01_variables::total::
   test vi01_variables::total::tests::le_dernier_moulin_ne_se_vend_pas_deux_fois ... ok
   test vi01_variables::total::tests::total_ordinaire ... ok
   test vi01_variables::total::tests::total_trop_grand ... ok
   test vi01_variables::total::tests::une_remise_ne_rend_pas_un_prix_negatif ... ok
   test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; … filtered out; finished in …s
```
{{% /details %}}
