---
title: "VI.17.1 L'enveloppe sûre"
weight: 1
---

# VI.17.1 L'enveloppe sûre

*Reprend le chapitre [II.17 FFI, unsafe et Miri](../../../../langage/ffi/) · `unsafe`, E0133, `SAFETY`*

## L'énoncé

Pour additionner une fenêtre de jours de ventes sans vérifier les bornes à chaque accès, un développeur utilise `get_unchecked` :

```text
-- rustc --edition 2024 refus/vi17_enveloppe.rs
error[E0133]: call to unsafe function `core::slice::<impl [T]>::get_unchecked` is unsafe and requires unsafe block
 --> refus/vi17_enveloppe.rs:3:33
  |
3 |     (debut..debut + n).map(|i| *ventes.get_unchecked(i)).sum()
  |                                 ^^^^^^^^^^^^^^^^^^^^^^^ call to unsafe function
  |
  = note: consult the function's documentation for information on how to avoid undefined behavior
```

Écrire `total_fenetre(ventes: &[u64], debut: usize, n: usize) -> Option<u64>`, une fonction **sûre** qui utilise `get_unchecked` dans un bloc `unsafe`, après avoir vérifié une fois que la fenêtre tient dans le tableau, débordement compris.

## Les tests à faire passer

Ils sont dans [`src/vi17_ffi/enveloppe.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/exercices/src/vi17_ffi/enveloppe.rs), sous la solution : écrire sa propre version dans un projet à part, avec ces tests, puis `cargo test`.

```rust
#[cfg(test)]
mod tests {
    use super::total_fenetre;

    #[test]
    fn dans_le_tableau() {
        let ventes = [120, 340, 90, 410, 200];
        assert_eq!(total_fenetre(&ventes, 1, 3), Some(840));
        assert_eq!(total_fenetre(&ventes, 5, 0), Some(0));
    }

    #[test]
    fn hors_du_tableau() {
        let ventes = [120, 340, 90];
        assert_eq!(total_fenetre(&ventes, 2, 2), None);
        assert_eq!(total_fenetre(&ventes, usize::MAX, 2), None);
    }
}
```

{{% details title="Un indice" %}}
`get_unchecked(i)` exige `i < ventes.len()`, sinon le comportement est indéfini. Vérifier `debut + n <= ventes.len()` avant la boucle suffit, à condition que l'addition ne déborde pas : `checked_add`.
{{% /details %}}

{{% details title="La solution" %}}
```rust
/// Le total des ventes de `n` jours à partir du jour `debut`, ou `None`
/// si la fenêtre sort du tableau.
pub fn total_fenetre(ventes: &[u64], debut: usize, n: usize) -> Option<u64> {
    let fin = debut.checked_add(n)?;
    if fin > ventes.len() {
        return None;
    }
    let mut total = 0;
    for i in debut..fin {
        // SAFETY : `debut <= i < fin <= ventes.len()`, vérifié juste au-dessus.
        total += unsafe { *ventes.get_unchecked(i) };
    }
    Some(total)
}
```

Le bloc `unsafe` dit au compilateur : « la condition est garantie, par moi ». Le commentaire `SAFETY` dit laquelle, et pourquoi elle tient. La fonction reste sûre : aucune entrée ne permet à l'appelant de lire hors du tableau, ce que le second test vérifie avec `debut = usize::MAX`, où une addition non vérifiée aurait débordé vers une petite valeur. En pratique, `ventes[debut..fin].iter().sum()` fait la même chose sans `unsafe`, et l'optimiseur retire déjà les vérifications : on ne recourt à `get_unchecked` qu'après une mesure. Miri, l'interpréteur du chapitre II.17, exécute ces tests sans signaler de comportement indéfini (`cargo +nightly miri test -p exercices vi17_ffi::enveloppe`).

Sortie du script [`demo.sh`](demo.sh) : [`resultats.txt`](resultats.txt).

```text
-- cargo test vi17_ffi::enveloppe::
   test vi17_ffi::enveloppe::tests::dans_le_tableau ... ok
   test vi17_ffi::enveloppe::tests::hors_du_tableau ... ok
   test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; … filtered out; finished in …s
```
{{% /details %}}
