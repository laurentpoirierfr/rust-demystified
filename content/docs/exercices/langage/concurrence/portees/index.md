---
title: "VI.13.1 Le total en parallèle"
weight: 1
---

# VI.13.1 Le total en parallèle

*Reprend le chapitre [II.13 La concurrence](../../../../langage/concurrence/) · `thread::scope`, E0521, `chunks`*

## L'énoncé

Additionner les ventes sur deux fils, avec une moitié du tableau chacun. `thread::spawn` refuse l'emprunt :

```text
-- rustc --edition 2024 refus/vi13_portees.rs
error[E0521]: borrowed data escapes outside of function
   --> refus/vi13_portees.rs:6:13
    |
  4 | fn total_parallele(ventes: &[u64]) -> u64 {
    |                    ------  - let's call the lifetime of this reference `'1`
    |                    |
    |                    `ventes` is only valid in the function body
  5 |     let (gauche, droite) = ventes.split_at(ventes.len() / 2);
  6 |     let t = thread::spawn(|| gauche.iter().sum::<u64>());
    |             ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    |             |
    |             `ventes` escapes the function body here
    |             argument requires that `'1` must outlive `'static`
    |
note: `'static` lifetime requirement from `spawn` introduced here
   --> ~/.rustup/toolchains/stable-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/thread/functions.rs:128:15
    |
125 | pub fn spawn<F, T>(f: F) -> JoinHandle<T>
...
128 |     F: Send + 'static,
    |               ^^^^^^^ lifetime requirement introduced here
129 |     T: Send + 'static,
    |               ^^^^^^^ lifetime requirement introduced here
```

Écrire `total_parallele(ventes: &[u64], fils: usize) -> u64`, qui découpe le tableau en `fils` morceaux, les additionne en parallèle sans copier les ventes, et rend le même total qu'une somme séquentielle, y compris pour un tableau vide ou plus de fils que de ventes.

## Les tests à faire passer

Ils sont dans [`src/vi13_concurrence/portees.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/exercices/src/vi13_concurrence/portees.rs), sous la solution : écrire sa propre version dans un projet à part, avec ces tests, puis `cargo test`.

```rust
#[cfg(test)]
mod tests {
    use super::total_parallele;

    #[test]
    fn meme_total_que_sequentiel() {
        let ventes: Vec<u64> = (1..=10_000).collect();
        let attendu: u64 = ventes.iter().sum();
        for fils in [1, 3, 8, 20_000] {
            assert_eq!(total_parallele(&ventes, fils), attendu);
        }
        assert_eq!(total_parallele(&[], 4), 0);
    }
}
```

{{% details title="Un indice" %}}
`thread::scope(|s| …)` rend la main quand tous les fils lancés par `s.spawn` ont fini. `chunks(taille)` découpe une tranche en morceaux d'au plus `taille` éléments, sans copie.
{{% /details %}}

{{% details title="La solution" %}}
```rust
use std::thread;

/// Le total des ventes, réparti sur `fils` fils d'exécution.
pub fn total_parallele(ventes: &[u64], fils: usize) -> u64 {
    let taille = ventes.len().div_ceil(fils.max(1)).max(1);
    thread::scope(|s| {
        let taches: Vec<_> = ventes
            .chunks(taille)
            .map(|morceau| s.spawn(move || morceau.iter().sum::<u64>()))
            .collect();
        taches
            .into_iter()
            .map(|t| t.join().expect("un fil a paniqué"))
            .sum()
    })
}
```

`thread::spawn` lance un fil qui peut vivre plus longtemps que la fonction : il ne peut emprunter que des données `'static`, et le compilateur refuse `gauche`. `thread::scope` attend tous ses fils avant de rendre la main : les morceaux empruntés vivent forcément assez longtemps. `div_ceil` arrondit la taille des morceaux vers le haut, et les deux `max(1)` évitent un découpage par zéro pour un tableau vide ou zéro fil. Le test vérifie quatre répartitions, dont 20 000 fils pour 10 000 ventes.

Sortie du script [`demo.sh`](demo.sh) : [`resultats.txt`](resultats.txt).

```text
-- cargo test vi13_concurrence::portees::
   test vi13_concurrence::portees::tests::meme_total_que_sequentiel ... ok
   test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; … filtered out; finished in …s
```
{{% /details %}}
