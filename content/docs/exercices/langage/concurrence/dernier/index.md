---
title: "VI.13.2 Le dernier moulin"
weight: 2
---

# VI.13.2 Le dernier moulin

*Reprend le chapitre [II.13 La concurrence](../../../../langage/concurrence/) · `Arc<Mutex<_>>`, section critique*

## L'énoncé

Il reste un moulin, et seize clients cliquent sur « Acheter » au même instant. Écrire `soldes(stock: u32, clients: u32) -> (u32, u32)`, qui lance un fil par client et rend le nombre d'achats réussis et le stock final. Il ne doit jamais y avoir plus d'achats que de stock, ni de stock négatif.

## Les tests à faire passer

Ils sont dans [`src/vi13_concurrence/dernier.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/exercices/src/vi13_concurrence/dernier.rs), sous la solution : écrire sa propre version dans un projet à part, avec ces tests, puis `cargo test`.

```rust
#[cfg(test)]
mod tests {
    use super::soldes;

    #[test]
    fn jamais_plus_que_le_stock() {
        for _ in 0..50 {
            assert_eq!(soldes(1, 16), (1, 0));
            assert_eq!(soldes(5, 16), (5, 0));
            assert_eq!(soldes(20, 16), (16, 4));
        }
    }
}
```

{{% details title="Un indice" %}}
`Arc` partage le verrou entre les fils, `Mutex` le protège. Le test et la décrémentation doivent se faire avec le même garde.
{{% /details %}}

{{% details title="La solution" %}}
```rust
use std::sync::{Arc, Mutex};
use std::thread;

/// Lance `clients` achats simultanés d'un article dont il reste `stock`
/// exemplaires, et rend le nombre d'achats réussis et le stock final.
pub fn soldes(stock: u32, clients: u32) -> (u32, u32) {
    let stock = Arc::new(Mutex::new(stock));
    let fils: Vec<_> = (0..clients)
        .map(|_| {
            let stock = Arc::clone(&stock);
            thread::spawn(move || {
                // Lire et décrémenter sous le même verrou : personne ne peut
                // passer entre les deux.
                let mut s = stock.lock().expect("verrou empoisonné");
                if *s > 0 {
                    *s -= 1;
                    true
                } else {
                    false
                }
            })
        })
        .collect();
    let reussis = fils
        .into_iter()
        .map(|f| f.join().expect("un fil a paniqué") as u32)
        .sum();
    let reste = *stock.lock().expect("verrou empoisonné");
    (reussis, reste)
}
```

Le garde rendu par `lock()` donne un accès exclusif au stock jusqu'à sa libération, à la fin de la closure : « reste-t-il un moulin ? » et « j'en prends un » se font sans que personne ne passe entre les deux. Lire le stock sous un premier verrou, le relâcher, puis décrémenter sous un second, compilerait, et vendrait parfois deux fois le dernier moulin : c'est la même course que le chapitre II.13 montre, et que Rust n'empêche pas, puisqu'elle est logique et non une course de données. Le test répète chaque scénario cinquante fois. `lock()` échoue seulement si un fil a paniqué en tenant le verrou : le stock est alors peut-être incohérent, d'où `expect`.

Sortie du script [`demo.sh`](../portees/demo.sh) : [`resultats.txt`](resultats.txt).

```text
-- cargo test vi13_concurrence::dernier::
   test vi13_concurrence::dernier::tests::jamais_plus_que_le_stock ... ok
   test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; … filtered out; finished in …s
```
{{% /details %}}
