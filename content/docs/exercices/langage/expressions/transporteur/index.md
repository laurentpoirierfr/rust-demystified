---
title: "VI.2.2 Le choix du transporteur"
weight: 2
---

# VI.2.2 Le choix du transporteur

*Reprend le chapitre [II.2 Expressions et contrôle de flux](../../../../langage/expressions/) · `match` sur un tuple, intervalles, gardes*

## L'énoncé

Écrire `transporteur(poids_grammes: u32, fragile: bool) -> &'static str` avec un seul `match` : un colis fragile de plus de 20 kg part en « transporteur spécial », les autres fragiles en « colis protégé » ; un colis ordinaire jusqu'à 500 g part en « lettre suivie », jusqu'à 30 kg en « colis », au-delà en « transporteur spécial ».

## Les tests à faire passer

Ils sont dans [`src/vi02_expressions/transporteur.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/exercices/src/vi02_expressions/transporteur.rs), sous la solution : écrire sa propre version dans un projet à part, avec ces tests, puis `cargo test`.

```rust
#[cfg(test)]
mod tests {
    use super::transporteur;

    #[test]
    fn selon_le_poids() {
        assert_eq!(transporteur(500, false), "lettre suivie");
        assert_eq!(transporteur(501, false), "colis");
        assert_eq!(transporteur(30_000, false), "colis");
        assert_eq!(transporteur(30_001, false), "transporteur spécial");
    }

    #[test]
    fn le_fragile_d_abord() {
        assert_eq!(transporteur(200, true), "colis protégé");
        assert_eq!(transporteur(20_000, true), "colis protégé");
        assert_eq!(transporteur(20_001, true), "transporteur spécial");
    }
}
```

{{% details title="Un indice" %}}
Filtrer sur le tuple `(poids_grammes, fragile)`. Une garde `if` exprime « plus de 20 kg » ; les intervalles `0..=500` et `501..=30_000` le reste. Mettre les cas les plus précis d'abord.
{{% /details %}}

{{% details title="La solution" %}}
```rust
/// Le transporteur selon le poids en grammes et la fragilité.
pub fn transporteur(poids_grammes: u32, fragile: bool) -> &'static str {
    match (poids_grammes, fragile) {
        (p, true) if p > 20_000 => "transporteur spécial",
        (_, true) => "colis protégé",
        (0..=500, false) => "lettre suivie",
        (501..=30_000, false) => "colis",
        (_, false) => "transporteur spécial",
    }
}
```

Le `match` sur le tuple lit comme la règle : une ligne par cas. Le premier bras qui correspond gagne, d'où le fragile lourd placé avant le fragile ordinaire. Le dernier bras, `(_, false)`, est obligatoire : sans lui, le compilateur refuse le `match` (E0004), car les poids au-delà de 30 000 ne seraient pas couverts. Les tests vérifient les bornes, là où se cachent les erreurs de `<` et `<=`.

Sortie du script [`demo.sh`](../frais/demo.sh) : [`resultats.txt`](resultats.txt).

```text
-- cargo test vi02_expressions::transporteur::
   test vi02_expressions::transporteur::tests::le_fragile_d_abord ... ok
   test vi02_expressions::transporteur::tests::selon_le_poids ... ok
   test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; … filtered out; finished in …s
```
{{% /details %}}
