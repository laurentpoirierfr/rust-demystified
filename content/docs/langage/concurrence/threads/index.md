---
title: "II.13.1 Lancer des threads"
weight: 1
---

# II.13.1 Lancer des threads

## `spawn` et `move`

`thread::spawn` lance un thread du système d'exploitation, et rend un
`JoinHandle` dont `join()` attend la fin et rend le résultat. Un thread lancé
ainsi peut vivre plus longtemps que la fonction qui l'a lancé : il ne peut
donc rien emprunter à cette fonction. Sortie du script [`demo.sh`](demo.sh) :
[`resultats.txt`](resultats.txt).

```text
-- rustc --edition 2024 refus/emprunt_thread.rs
error[E0373]: closure may outlive the current function, but it borrows `commandes`, which is owned by the current function
 --> refus/emprunt_thread.rs:7:27
  |
7 |     let t = thread::spawn(|| commandes.iter().sum::<u32>());
  |                           ^^ --------- `commandes` is borrowed here
  |                           |
  |                           may outlive borrowed value `commandes`
  |
note: function requires argument type to outlive `'static`
 --> refus/emprunt_thread.rs:7:13
  |
7 |     let t = thread::spawn(|| commandes.iter().sum::<u32>());
  |             ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: to force the closure to take ownership of `commandes` (and any other referenced variables), use the `move` keyword
```

La contrainte `'static` du chapitre II.5 : ce que reçoit le thread doit
pouvoir vivre aussi longtemps que lui, sans limite. `move` donne au thread
la propriété des variables capturées (chapitre II.10). En Go, une goroutine
qui capture une variable la partage avec la fonction, et le ramasse-miettes
la garde en vie ; deux goroutines peuvent alors l'écrire en même temps.

## `thread::scope` : des threads qui empruntent

Souvent, on veut paralléliser un calcul et attendre tous les threads avant
de continuer. `thread::scope` le garantit : tous les threads lancés dans le
bloc sont terminés à sa sortie. Ils peuvent donc **emprunter** les données
de la fonction
([`src/bin/threads.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/concurrence/src/bin/threads.rs)) :

```rust
    // scope : les threads finissent avant la fin du bloc, ils peuvent
    // emprunter.
    let (moitie_a, moitie_b) = commandes.split_at(commandes.len() / 2);
    let (a, b) = thread::scope(|s| {
        let a = s.spawn(|| moitie_a.iter().sum::<u32>());
        let b = s.spawn(|| moitie_b.iter().sum::<u32>());
        (a.join().unwrap(), b.join().unwrap())
    });
    println!("-- scope : {a} + {b} = {}", a + b);
```

Les règles d'emprunt s'appliquent entre threads comme dans un seul : deux
threads peuvent lire la même donnée, et un seul peut l'écrire.
`split_at_mut` découpe un emprunt mutable en deux parts disjointes : chaque
thread écrit dans la sienne, sans verrou, et le compilateur sait qu'elles ne
se chevauchent pas.

```rust
    let mut prix = commandes.clone();
    let (debut, fin) = prix.split_at_mut(3);
    thread::scope(|s| {
        s.spawn(|| debut.iter_mut().for_each(|p| *p = *p * 9 / 10));
        s.spawn(|| fin.iter_mut().for_each(|p| *p = *p * 8 / 10));
    });
```

```text
== 1. lancer des threads
-- cargo run --release --bin threads
-- spawn + move : total 16030 centimes
-- scope : 6730 + 9300 = 16030
-- scope + split_at_mut : [3141, 711, 2205, 16, 6392, 1032]
-- threads matériels disponibles : 16
```

Un thread Rust est un thread du système : quelques kilo-octets de pile
réservés, un changement de contexte par le noyau. Pour des milliers de
tâches qui attendent le réseau, le chapitre II.14 présente les tâches
asynchrones, plus proches des goroutines.
