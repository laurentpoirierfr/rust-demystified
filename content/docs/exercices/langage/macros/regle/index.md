---
title: "VI.16.3 La règle qui se cite"
weight: 3
---

# VI.16.3 La règle qui se cite

*Reprend le chapitre [II.16 Les macros](../../../../langage/macros/) · `stringify!`, `concat!`, hygiène, E0425*

## L'énoncé

Une première macro tente de déclarer une variable pour l'appelant :

```text
-- rustc --edition 2024 refus/vi16_regle.rs
error[E0425]: cannot find value `trop_lourd` in this scope
  --> refus/vi16_regle.rs:10:8
   |
 2 | macro_rules! verifier_poids {
...
10 |     if trop_lourd {
   |        ^^^^^^^^^^ not found in this scope
   |
help: an identifier with the same name is defined here, but is not accessible due to macro hygiene
  --> refus/vi16_regle.rs:4:13
   |
 4 |         let trop_lourd = $poids > 30_000;
   |             ^^^^^^^^^^
...
 9 |     verifier_poids!(31_000);
   |     ----------------------- in this macro invocation
```

Écrire plutôt une macro `regle!(condition)`, une expression qui rend `Ok(())` ou `Err("règle non respectée : <la condition telle qu'écrite>")`, et l'utiliser avec `?` dans `peut_partir(payee, poids_grammes)`.

## Les tests à faire passer

Ils sont dans [`src/vi16_macros/regle.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/exercices/src/vi16_macros/regle.rs), sous la solution : écrire sa propre version dans un projet à part, avec ces tests, puis `cargo test`.

```rust
#[cfg(test)]
mod tests {
    use super::peut_partir;

    #[test]
    fn le_message_cite_le_code() {
        assert_eq!(peut_partir(true, 1200), Ok(()));
        assert_eq!(peut_partir(false, 1200), Err("règle non respectée : payee"));
        assert_eq!(
            peut_partir(true, 31_000),
            Err("règle non respectée : poids_grammes <= 30_000")
        );
    }
}
```

{{% details title="Un indice" %}}
`stringify!($condition)` rend le texte de l'expression, et `concat!` le colle au début du message, le tout à la compilation : le type d'erreur peut être `&'static str`.
{{% /details %}}

{{% details title="La solution" %}}
```rust
/// `regle!(condition)` rend `Ok(())`, ou une erreur qui cite la condition
/// telle qu'elle est écrite dans le code.
#[macro_export]
macro_rules! regle {
    ($condition:expr) => {
        if $condition {
            Ok(())
        } else {
            Err(concat!("règle non respectée : ", stringify!($condition)))
        }
    };
}

/// Une commande peut partir si elle est payée et pèse moins de 30 kg.
pub fn peut_partir(payee: bool, poids_grammes: u32) -> Result<(), &'static str> {
    regle!(payee)?;
    regle!(poids_grammes <= 30_000)?;
    Ok(())
}
```

L'hygiène des macros donne aux noms déclarés dans l'expansion leur propre contexte : `trop_lourd` existe, mais n'est pas visible de l'appelant, qui ne peut donc pas être surpris par une variable sortie de nulle part, ni voir une de ses variables masquée par la macro. La bonne forme est une expression : la macro rend sa valeur, et l'appelant la nomme. `regle!` fait ce que fait `assert!` : `stringify!` cite le code source de la condition, et le message dit exactement quelle règle a échoué, sans rien écrire à la main.

Sortie du script [`demo.sh`](../catalogue/demo.sh) : [`resultats.txt`](resultats.txt).

```text
-- cargo test vi16_macros::regle::
   test vi16_macros::regle::tests::le_message_cite_le_code ... ok
   test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; … filtered out; finished in …s
```
{{% /details %}}

## Ce qu'il faut retenir du chapitre

- `$(…),+ $(,)?` répète un motif et admet la virgule finale ; un bloc `{{ … }}` fait de l'expansion une seule expression.
- Une macro écrit le code répétitif une fois : trois types d'unités, chacun avec son addition et son affichage, restent trois types distincts.
- `stringify!` et `concat!` fabriquent des messages à la compilation ; l'hygiène empêche une variable déclarée dans la macro de fuir chez l'appelant (E0425).
