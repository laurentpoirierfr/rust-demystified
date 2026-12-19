---
title: "VI.25.2 La remise répartie"
weight: 2
---

# VI.25.2 La remise répartie

*Reprend le chapitre [III.8 Les tests](../../../../bibliotheque/tests/) · proptest, propriétés, valeurs extrêmes*

## L'énoncé

Une remise de 1 € sur une commande de trois lignes doit être répartie sur les lignes, pour les factures et les remboursements partiels. Écrire `repartir(remise, lignes) -> Vec<u64>`, au prorata, en centimes, de façon que la somme des parts soit **exactement** la remise (plafonnée au total), et qu'aucune part ne dépasse sa ligne. Vérifier ces propriétés avec proptest.

## Les tests à faire passer

Ils sont dans [`src/vi25_tests/proprietes.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/exercices/src/vi25_tests/proprietes.rs), sous la solution : écrire sa propre version dans un projet à part, avec ces tests, puis `cargo test`.

```rust
#[cfg(test)]
mod tests {
    use super::repartir;
    use proptest::prelude::*;

    #[test]
    fn un_exemple() {
        assert_eq!(repartir(100, &[3490, 890, 4590]), [39, 10, 51]);
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(2000))]

        #[test]
        fn la_somme_est_exacte(lignes in prop::collection::vec(0u64..1_000_000, 0..20), remise in 0u64..5_000_000) {
            let parts = repartir(remise, &lignes);
            let total: u64 = lignes.iter().sum();
            prop_assert_eq!(parts.len(), lignes.len());
            prop_assert_eq!(parts.iter().sum::<u64>(), remise.min(total));
        }

        #[test]
        fn aucune_ligne_negative(lignes in prop::collection::vec(0u64..1_000_000, 1..20), remise in 0u64..5_000_000) {
            for (part, ligne) in repartir(remise, &lignes).iter().zip(&lignes) {
                prop_assert!(part <= ligne);
            }
        }

        #[test]
        fn valeurs_extremes(ligne in (u64::MAX / 4)..(u64::MAX / 2)) {
            prop_assert_eq!(repartir(u64::MAX, &[ligne, ligne]).iter().sum::<u64>(), 2 * ligne);
        }
    }
}
```

{{% details title="Un indice" %}}
L'arrondi par défaut perd quelques centimes : les redistribuer un par un aux premières lignes qui le peuvent. Pour les grands montants, calculer `remise * ligne` en `u128`.
{{% /details %}}

{{% details title="La solution" %}}
```rust
/// Répartit `remise` centimes sur les lignes, au prorata de leur montant.
/// Les centimes restants après l'arrondi vont aux premières lignes, si bien que
/// la somme est exacte.
pub fn repartir(remise: u64, lignes: &[u64]) -> Vec<u64> {
    let total: u64 = lignes.iter().sum();
    if total == 0 {
        return vec![0; lignes.len()];
    }
    let remise = remise.min(total);
    // u128 : `remise * ligne` peut dépasser u64 pour de grands montants.
    let mut parts: Vec<u64> = lignes
        .iter()
        .map(|&l| (remise as u128 * l as u128 / total as u128) as u64)
        .collect();
    let mut reste = remise - parts.iter().sum::<u64>();
    for (part, &ligne) in parts.iter_mut().zip(lignes) {
        if reste == 0 {
            break;
        }
        if *part < ligne {
            *part += 1;
            reste -= 1;
        }
    }
    parts
}
```

Le test par exemple vérifie un cas ; les propriétés vérifient une règle sur 2 000 entrées tirées au hasard, listes vides comprises. La première propriété a une valeur métier : un centime perdu par facture est un écart de caisse. La troisième essaie des montants proches de `u64::MAX`, où `remise * ligne` déborderait en `u64` : c'est pour elle que le calcul passe par `u128`. En cas d'échec, proptest réduit l'entrée au plus petit contre-exemple, comme le montre le chapitre III.8, et l'enregistre dans un dossier `proptest-regressions/` pour le rejouer aux exécutions suivantes.

Sortie du script [`demo.sh`](../table/demo.sh) : [`resultats.txt`](resultats.txt).

```text
-- cargo test vi25_tests::proprietes::
   test vi25_tests::proprietes::tests::aucune_ligne_negative ... ok
   test vi25_tests::proprietes::tests::la_somme_est_exacte ... ok
   test vi25_tests::proprietes::tests::un_exemple ... ok
   test vi25_tests::proprietes::tests::valeurs_extremes ... ok
   test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; … filtered out; finished in …s
```
{{% /details %}}
