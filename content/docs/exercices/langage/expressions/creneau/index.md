---
title: "VI.2.3 Le premier créneau libre"
weight: 3
---

# VI.2.3 Le premier créneau libre

*Reprend le chapitre [II.2 Expressions et contrôle de flux](../../../../langage/expressions/) · boucles imbriquées, `break` étiqueté avec une valeur*

## L'énoncé

Le planning de livraison est un tableau de jours, chacun de quatre créneaux (`true` s'il est libre). Écrire `premier_libre(planning: &[[bool; 4]]) -> Option<(usize, usize)>`, qui rend le premier créneau libre (jour, créneau), sans variable mutable pour mémoriser le résultat.

## Les tests à faire passer

Ils sont dans [`src/vi02_expressions/creneau.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/exercices/src/vi02_expressions/creneau.rs), sous la solution : écrire sa propre version dans un projet à part, avec ces tests, puis `cargo test`.

```rust
#[cfg(test)]
mod tests {
    use super::premier_libre;

    #[test]
    fn le_premier_dans_l_ordre() {
        let planning = [
            [false, false, false, false],
            [false, false, true, true],
            [true, true, true, true],
        ];
        assert_eq!(premier_libre(&planning), Some((1, 2)));
    }

    #[test]
    fn tout_est_pris() {
        assert_eq!(premier_libre(&[[false; 4]; 3]), None);
        assert_eq!(premier_libre(&[]), None);
    }
}
```

{{% details title="Un indice" %}}
Un bloc peut porter une étiquette, comme une boucle : `'recherche: { … }`. `break 'recherche valeur` en sort, et le bloc vaut `valeur`.
{{% /details %}}

{{% details title="La solution" %}}
```rust
/// Le premier créneau libre (jour, créneau), en parcourant les jours dans
/// l'ordre puis les créneaux de chaque jour ; `None` si tout est pris.
pub fn premier_libre(planning: &[[bool; 4]]) -> Option<(usize, usize)> {
    'recherche: {
        for (jour, creneaux) in planning.iter().enumerate() {
            for (creneau, &libre) in creneaux.iter().enumerate() {
                if libre {
                    break 'recherche Some((jour, creneau));
                }
            }
        }
        None
    }
}
```

Le bloc étiqueté `'recherche` vaut soit la valeur du `break` qui en sort, soit sa dernière expression, `None`, si les boucles se terminent sans trouver. Un `break` simple ne sortirait que de la boucle intérieure, et il faudrait un drapeau mutable pour arrêter l'autre. `iter().enumerate()` donne l'indice et la valeur, sans `planning[jour][creneau]` ni risque de dépasser.

Sortie du script [`demo.sh`](../frais/demo.sh) : [`resultats.txt`](resultats.txt).

```text
-- cargo test vi02_expressions::creneau::
   test vi02_expressions::creneau::tests::le_premier_dans_l_ordre ... ok
   test vi02_expressions::creneau::tests::tout_est_pris ... ok
   test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; … filtered out; finished in …s
```
{{% /details %}}

## Ce qu'il faut retenir du chapitre

- Un `if`, un `match` ou un bloc rendent la valeur de leur dernière expression ; un `;` de trop la remplace par `()`.
- Un `match` sur un tuple, avec intervalles et gardes, remplace une cascade de `if` ; l'ordre des bras compte, et le compilateur vérifie qu'aucun cas n'est oublié.
- `break 'etiquette valeur` sort de plusieurs boucles à la fois en rendant un résultat, sans variable mutable.
