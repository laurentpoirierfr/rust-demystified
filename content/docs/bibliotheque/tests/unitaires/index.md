---
title: "III.8.1 Tests unitaires et doctests"
weight: 1
---

# III.8.1 Tests unitaires et doctests

## Les tests à côté du code

Les tests unitaires vivent dans le fichier qu'ils testent, dans un module
compilé seulement pour les tests
([`src/lib.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/tests-boutique/src/lib.rs)) :

```rust
#[cfg(test)]
mod tests {
    use super::*;
```

Le module voit les fonctions privées du fichier : on teste une fonction
interne sans l'exposer. Les tests qui n'utilisent que l'API publique, comme
le ferait un autre paquet, vont dans le dossier `tests/` : chaque fichier y
est un programme de test à part (page suivante).

## Une table de cas

Les frais de port ont des seuils : 2 kg, 30 kg, 50 € de commande, la liste
des pays livrés. Plutôt qu'un test par cas, une **table** :

```rust
    #[test]
    fn frais_de_port_table() {
        // (cas, poids en g, pays, total en centimes, attendu)
        let cas = [
            ("colis léger", 500, "FR", 3_490, Some(490)),
            ("2 kg pile", 2_000, "FR", 3_490, Some(490)),
            ("2 kg et 1 g", 2_001, "FR", 3_490, Some(790)),
            ("franco à 50 €", 12_000, "FR", 5_000, Some(0)),
            ("49,99 €", 500, "FR", 4_999, Some(490)),
            ("trop lourd, même franco", 30_001, "FR", 90_000, None),
            ("Belgique", 500, "BE", 3_490, Some(990)),
            ("hors UE", 500, "CH", 3_490, None),
            ("pays vide", 500, "", 3_490, None),
        ];
        for (nom, poids, pays, total, attendu) in cas {
            assert_eq!(
                frais_de_port(poids, pays, total),
                attendu,
                "cas « {nom} »"
            );
        }
    }
```

Chaque seuil est testé **des deux côtés** (2 000 g et 2 001 g, 49,99 € et
50 €) : c'est là que se cachent les `<` qui auraient dû être des `<=`. Le
nom du cas, dans le message d'`assert_eq!`, dit lequel échoue. C'est le
« table-driven test » de Go ; `rstest` en fait une macro, qui donne un test
par cas.

## Les exemples de la documentation sont des tests

```rust
/// ```
/// use tests_boutique::{Ligne, total};
///
/// let panier = [
///     Ligne { prix_centimes: 3490, quantite: 1 },
///     Ligne { prix_centimes: 10, quantite: 20 },
/// ];
/// assert_eq!(total(&panier, 0), Ok(3690));
/// assert_eq!(total(&panier, 10), Ok(3321));
/// ```
```

Le bloc de code d'un commentaire `///` est compilé et exécuté par
`cargo test` comme un programme à part, qui utilise la bibliothèque de
l'extérieur. Une ligne qui commence par `#` est exécutée mais masquée dans
la documentation. Une documentation dont l'exemple ne compile plus fait
échouer les tests : elle ne peut pas mentir longtemps.

Sortie du script [`demo.sh`](demo.sh) : [`resultats.txt`](resultats.txt).

```text
== 1. tests unitaires et doctests
-- cargo test --lib -- --test-threads=1
running 3 tests
test tests::frais_de_port_table ... ok
test tests::panier_vide ... ok
test tests::remise_totale ... ok
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in …s
-- cargo test --doc
running 2 tests
test tests-boutique/src/lib.rs - total (line 19) ... ok
test tests-boutique/src/lib.rs - total (line 32) ... ok
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in …s
```

Les tests s'exécutent en parallèle, un thread chacun ; `--test-threads=1`
fixe ici l'ordre de la sortie. Une conséquence : deux tests ne doivent pas
partager d'état (un fichier, une variable globale, une table), sans quoi ils
échouent au hasard.

> [!NOTE]
> Le script masque la durée (`finished in …s`), qui varie d'une exécution à
> l'autre.
