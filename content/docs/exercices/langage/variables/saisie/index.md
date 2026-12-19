---
title: "VI.1.3 Nettoyer une saisie"
weight: 3
---

# VI.1.3 Nettoyer une saisie

*Reprend le chapitre [II.1 Variables, mutabilité et types](../../../../langage/variables/) · masquage, `let`, `mut`, E0384*

## L'énoncé

Ce programme lit la quantité tapée dans le panier, mais ne compile pas :

```text
-- rustc --edition 2024 refus/vi01_saisie.rs
error[E0384]: cannot assign twice to immutable variable `saisie`
 --> refus/vi01_saisie.rs:4:5
  |
3 |     let saisie = " 12 ";
  |         ------ first assignment to `saisie`
4 |     saisie = saisie.trim();
  |     ^^^^^^^^^^^^^^^^^^^^^^ cannot assign twice to immutable variable
  |
help: consider making this binding mutable
  |
3 |     let mut saisie = " 12 ";
  |         +++
```

Le compilateur propose `let mut`. Écrire plutôt `lire_quantite(saisie: &str) -> Option<u32>` sans `mut`, en gardant le nom `saisie` d'une étape à l'autre : le texte, le texte nettoyé, puis le nombre. Une saisie vide, négative, non numérique ou nulle rend `None`.

## Les tests à faire passer

Ils sont dans [`src/vi01_variables/saisie.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/exercices/src/vi01_variables/saisie.rs), sous la solution : écrire sa propre version dans un projet à part, avec ces tests, puis `cargo test`.

```rust
#[cfg(test)]
mod tests {
    use super::lire_quantite;

    #[test]
    fn espaces_acceptes() {
        assert_eq!(lire_quantite(" 12 "), Some(12));
    }

    #[test]
    fn zero_et_texte_refuses() {
        assert_eq!(lire_quantite("0"), None);
        assert_eq!(lire_quantite("douze"), None);
        assert_eq!(lire_quantite("-3"), None);
    }
}
```

{{% details title="Un indice" %}}
Un nouveau `let saisie = …` crée une nouvelle variable qui masque l'ancienne, et peut avoir un autre type.
{{% /details %}}

{{% details title="La solution" %}}
```rust
/// La quantité tapée dans le formulaire du panier : espaces autour acceptés,
/// zéro refusé. Chaque étape masque la précédente, sous le même nom.
pub fn lire_quantite(saisie: &str) -> Option<u32> {
    let saisie = saisie.trim();
    let saisie: u32 = saisie.parse().ok()?;
    if saisie == 0 { None } else { Some(saisie) }
}
```

Chaque `let saisie` masque la précédente : la première est un `&str` nettoyé, la seconde un `u32`. Avec `let mut`, le nettoyage passerait, mais pas la dernière étape : une variable mutable garde son type, et `saisie = saisie.parse()` serait refusé (E0308). Le masquage est aussi plus sûr : la saisie brute n'est plus accessible, on ne peut pas l'utiliser par erreur après l'avoir nettoyée. `?` sur `parse().ok()` rend `None` dès qu'une étape échoue.

Sortie du script [`demo.sh`](../quantite/demo.sh) : [`resultats.txt`](resultats.txt).

```text
-- cargo test vi01_variables::saisie::
   test vi01_variables::saisie::tests::espaces_acceptes ... ok
   test vi01_variables::saisie::tests::zero_et_texte_refuses ... ok
   test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; … filtered out; finished in …s
```
{{% /details %}}

## Ce qu'il faut retenir du chapitre

- `TryFrom` refuse ce que `as` tronquerait en silence.
- `checked_` rend le débordement visible (`None`), `saturating_` l'arrête à la borne : choisir selon le métier.
- Le masquage (`let` sous le même nom) change la valeur **et le type** ; `mut` ne change que la valeur.
