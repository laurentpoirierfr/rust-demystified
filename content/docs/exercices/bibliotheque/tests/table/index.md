---
title: "VI.25.1 Les frais de port"
weight: 1
---

# VI.25.1 Les frais de port

*Reprend le chapitre [III.8 Les tests](../../../../bibliotheque/tests/) · table de cas, bornes, message d'échec*

## L'énoncé

Écrire `frais_de_port(pays, poids_grammes, montant_centimes) -> Option<u64>` : 4,90 € par kilogramme entamé en France, offerts dès 50 € ; 8,90 € par kilogramme en Belgique, au Luxembourg et en Allemagne ; `None` pour un pays non desservi, un poids nul ou supérieur à 30 kg. La tester par une table de cas nommés, bornes comprises.

## Les tests à faire passer

Ils sont dans [`src/vi25_tests/table.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/exercices/src/vi25_tests/table.rs), sous la solution : écrire sa propre version dans un projet à part, avec ces tests, puis `cargo test`.

```rust
#[cfg(test)]
mod tests {
    use super::frais_de_port;

    #[test]
    fn table_des_cas() {
        // (nom du cas, pays, poids, montant, attendu)
        let cas = [
            ("France, 1 kg", "FR", 1000, 2000, Some(490)),
            ("France, 1 kg et 1 g", "FR", 1001, 2000, Some(980)),
            ("France, port offert à 50 €", "FR", 1000, 5000, Some(0)),
            ("France, 49,99 €", "FR", 1000, 4999, Some(490)),
            ("Belgique, pas de port offert", "BE", 500, 9000, Some(890)),
            ("poids nul", "DE", 0, 2000, None),
            ("au-delà de 30 kg", "BE", 30_001, 2000, None),
            ("exactement 30 kg", "BE", 30_000, 2000, Some(26_700)),
            ("pays non desservi", "JP", 1000, 2000, None),
        ];
        for (nom, pays, poids, montant, attendu) in cas {
            assert_eq!(
                frais_de_port(pays, poids, montant),
                attendu,
                "cas « {nom} »"
            );
        }
    }
}
```

{{% details title="Un indice" %}}
Un tableau de tuples `(nom, pays, poids, montant, attendu)` et une boucle ; le troisième argument d'`assert_eq!` est un message formaté, affiché en cas d'échec.
{{% /details %}}

{{% details title="La solution" %}}
```rust
/// Les frais de port en centimes : selon la zone et le poids, offerts dès
/// 50 € en France métropolitaine.
pub fn frais_de_port(pays: &str, poids_grammes: u32, montant_centimes: u64) -> Option<u64> {
    let par_tranche = match pays {
        "FR" if montant_centimes >= 5000 => return Some(0),
        "FR" => 490,
        "BE" | "LU" | "DE" => 890,
        _ => return None,
    };
    if poids_grammes == 0 || poids_grammes > 30_000 {
        return None;
    }
    // Une tranche par kilogramme entamé.
    Some(par_tranche * poids_grammes.div_ceil(1000) as u64)
}
```

La table met les cas limites côte à côte, là où une série de fonctions de test les disperse : 1 000 g et 1 001 g, 49,99 € et 50 €, 30 000 g et 30 001 g. Ajouter un cas coûte une ligne. Le nom du cas dans le message d'échec dit lequel a cassé, puisque toute la table est un seul test. L'ordre des bras de `match` est une règle métier : le port offert est testé avant le tarif français, et la Belgique n'en a pas, ce que la table vérifie aussi. `div_ceil` arrondit le poids au kilogramme supérieur.

Sortie du script [`demo.sh`](demo.sh) : [`resultats.txt`](resultats.txt).

```text
-- cargo test vi25_tests::table::
   test vi25_tests::table::tests::table_des_cas ... ok
   test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; … filtered out; finished in …s
```
{{% /details %}}
