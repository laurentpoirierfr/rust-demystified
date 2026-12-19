---
title: "VI.6.3 Le code promo"
weight: 3
---

# VI.6.3 Le code promo

*Reprend le chapitre [II.6 Structures, énumérations et filtrage par motif](../../../../langage/enumerations/) · `let … else`, `@`, motifs alternatifs*

## L'énoncé

Écrire `analyser(code: &str) -> Result<Promo, String>` pour les codes « PCT20 » (un pourcentage de 1 à 50), « EUR5 » (un montant de 1 à 100 €) et « PORT » (livraison offerte), sans tenir compte de la casse ni des espaces. Chaque refus dit pourquoi.

## Les tests à faire passer

Ils sont dans [`src/vi06_enumerations/promo.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/exercices/src/vi06_enumerations/promo.rs), sous la solution : écrire sa propre version dans un projet à part, avec ces tests, puis `cargo test`.

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn les_trois_sortes() {
        assert_eq!(analyser("PCT20"), Ok(Promo::Pourcentage(20)));
        assert_eq!(analyser(" eur5 "), Ok(Promo::Montant(5)));
        assert_eq!(analyser("port"), Ok(Promo::LivraisonOfferte));
    }

    #[test]
    fn les_refus_disent_pourquoi() {
        assert_eq!(analyser("PCT80"), Err("valeur hors limites : PCT80".into()));
        assert_eq!(analyser("PC"), Err("code trop court : PC".into()));
        assert_eq!(analyser("EURxx"), Err("nombre illisible : EURXX".into()));
        assert_eq!(analyser("BON10"), Err("code inconnu : BON10".into()));
    }
}
```

{{% details title="Un indice" %}}
`split_at_checked(3)` coupe après trois octets, ou rend `None`. Un `match` sur le tuple `(prefixe, n)` avec `p @ 1..=50` filtre l'intervalle et lie la valeur.
{{% /details %}}

{{% details title="La solution" %}}
```rust
/// Ce qu'un code promo accorde.
#[derive(Debug, PartialEq)]
pub enum Promo {
    /// Un pourcentage, de 1 à 50.
    Pourcentage(u8),
    /// Un montant en euros, de 1 à 100.
    Montant(u32),
    LivraisonOfferte,
}

/// « PCT20 », « EUR5 » ou « PORT », en majuscules ou non.
pub fn analyser(code: &str) -> Result<Promo, String> {
    let code = code.trim().to_uppercase();
    if code == "PORT" {
        return Ok(Promo::LivraisonOfferte);
    }
    let Some((prefixe, nombre)) = code.split_at_checked(3) else {
        return Err(format!("code trop court : {code}"));
    };
    let Ok(n) = nombre.parse::<u32>() else {
        return Err(format!("nombre illisible : {code}"));
    };
    match (prefixe, n) {
        ("PCT", p @ 1..=50) => Ok(Promo::Pourcentage(p as u8)),
        ("EUR", e @ 1..=100) => Ok(Promo::Montant(e)),
        ("PCT" | "EUR", _) => Err(format!("valeur hors limites : {code}")),
        _ => Err(format!("code inconnu : {code}")),
    }
}
```

Les deux `let … else` traitent les cas d'échec d'abord, et laissent le chemin normal sans imbrication : après eux, `prefixe`, `nombre` et `n` sont des variables ordinaires. Le `match` final lit comme la règle : `p @ 1..=50` vérifie l'intervalle **et** donne la valeur, `"PCT" | "EUR"` réunit deux préfixes dans un même bras pour le message « hors limites ». La conversion `p as u8` est sûre ici : l'intervalle garantit que la valeur tient.

Sortie du script [`demo.sh`](../montants/demo.sh) : [`resultats.txt`](resultats.txt).

```text
-- cargo test vi06_enumerations::promo::
   test vi06_enumerations::promo::tests::les_refus_disent_pourquoi ... ok
   test vi06_enumerations::promo::tests::les_trois_sortes ... ok
   test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; … filtered out; finished in …s
```
{{% /details %}}

## Ce qu'il faut retenir du chapitre

- Un type par notion (`Centimes`, `Quantite`) : le compilateur refuse de les confondre, pour un coût nul à l'exécution.
- Une énumération dont chaque variante porte ses propres données rend les états impossibles inexprimables ; une transition prend `self` et rend le nouvel état, ou l'ancien en erreur.
- `let … else` sort tôt quand un motif ne correspond pas ; `@` lie une valeur tout en la filtrant par intervalle ; `matches!` teste un motif sans le décomposer.
