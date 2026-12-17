---
title: "II.14.3 Threads ou tâches"
weight: 3
---

# II.14.3 Threads ou tâches

## 10 000 attentes, mesurées

Le programme
[`src/bin/charge.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/asynchrone/src/bin/charge.rs)
lance 10 000 attentes de 100 ms : en threads du système
(`thread::spawn` et `thread::sleep`), ou en tâches Tokio (`JoinSet::spawn`
et `tokio::time::sleep`). Il mesure le temps total et la mémoire résidente
maximale du processus (`VmHWM`, lue dans `/proc/self/status`). Deux
exécutions de chaque. Sortie du script [`demo.sh`](../futures/demo.sh) :
[`resultats.txt`](resultats.txt).

```text
== 3. threads ou tâches
-- cargo run --release --bin charge -- threads
   10000 threads ·  361 ms · mémoire max  93204 Kio (+90408 Kio)
-- cargo run --release --bin charge -- taches
   10000 taches  ·  124 ms · mémoire max   6816 Kio (+3980 Kio)
-- cargo run --release --bin charge -- threads
   10000 threads ·  379 ms · mémoire max  93180 Kio (+90340 Kio)
-- cargo run --release --bin charge -- taches
   10000 taches  ·  125 ms · mémoire max   6968 Kio (+4196 Kio)
```

| 10 000 attentes de 100 ms | Temps | Mémoire ajoutée | Par attente |
|---|---|---|---|
| threads | 361 à 379 ms | 90 Mio | ≈ 9 Kio |
| tâches Tokio | 124 à 125 ms | 4 Mio | ≈ 0,4 Kio |

- **La mémoire** : chaque thread réserve une pile (2 Mio d'espace
  d'adresses par défaut pour un thread Rust), dont quelques pages sont
  réellement touchées, plus les structures du noyau. Une tâche est une
  future : une structure de la taille exacte de son état, ici quelques
  centaines d'octets.
- **Le temps** : 100 ms d'attente, plus le coût de création. Créer 10 000
  threads et les faire planifier par le noyau coûte 260 à 280 ms ; créer
  10 000 tâches, moins de 25 ms.

À 100 000 attentes, les threads atteindraient les limites du système
(nombre de threads, mémoire) ; les tâches tiennent sans peine. C'est
pour cela que les serveurs web Rust (axum, actix) sont asynchrones.

## Quand préférer les threads

L'asynchrone sert à **attendre** beaucoup de choses à la fois. Il
n'accélère pas un **calcul** : une tâche qui calcule sans `.await` pendant
une seconde occupe un thread de Tokio pendant une seconde, et bloque les
autres tâches de ce thread. Pour du calcul, les threads (chapitre II.13),
ou `tokio::task::spawn_blocking`, qui confie le travail à un groupe de
threads à part.

| Travail | Outil |
|---|---|
| des milliers de connexions, d'appels réseau, d'attentes | tâches asynchrones |
| un calcul à répartir sur les cœurs | threads, `scope`, ou la crate `rayon` |
| un programme en ligne de commande qui fait trois appels | du code synchrone suffit souvent |

L'asynchrone a un coût de complexité : une bibliothèque d'exécution à
choisir, deux mondes (synchrone et asynchrone) qui ne se mélangent pas
librement, et des messages d'erreur plus longs. Go n'a pas ce partage : tout
y est goroutine.

## Un verrou à travers un `.await`

Tokio répartit les tâches sur plusieurs threads, et une tâche peut être
reprise sur un autre thread après un `.await`. `tokio::spawn` exige donc
une future `Send`. Une garde de `std::sync::Mutex` ne l'est pas : un verrou
du système doit être rendu par le thread qui l'a pris. La garder pendant
un `.await` rend toute la future non `Send` :

```text
-- rustc --edition 2024 refus/garde_await.rs
error: future cannot be sent between threads safely
  --> refus/garde_await.rs:14:5
   |
14 | /     lancer(async {
15 | |         let mut stock = STOCK.lock().unwrap();
16 | |         payer().await;
17 | |         *stock -= 1;
18 | |     });
   | |______^ future created by async block is not `Send`
   |
   = help: within `{async block@refus/garde_await.rs:14:12: 14:17}`, the trait `Send` is not implemented for `std::sync::MutexGuard<'_, i64>`
note: future is not `Send` as this value is used across an await
  --> refus/garde_await.rs:16:17
   |
15 |         let mut stock = STOCK.lock().unwrap();
   |             --------- has type `std::sync::MutexGuard<'_, i64>` which is not `Send`
16 |         payer().await;
   |                 ^^^^^ await occurs here, with `mut stock` maybe used later
```

Le compilateur évite ici deux erreurs à la fois : un verrou rendu par le
mauvais thread, et un verrou tenu pendant une attente, qui bloquerait toutes
les tâches qui le demandent. Deux solutions : rendre le verrou avant le
`.await` (dans un bloc `{ }`), ou utiliser `tokio::sync::Mutex`, conçu pour
être tenu à travers un `.await`.

## Ce qu'il faut retenir du chapitre

- **Une future ne fait rien seule** : l'appel construit une structure, un
  exécuteur la fait avancer par `poll`.
- **Une fonction `async` devient une machine à états**, de la taille de ce
  qu'elle garde entre deux `.await` : 8 octets ici.
- **`.await` dans une boucle reste séquentiel** : 2,1 s pour 100 e-mails.
  **Des tâches** les mènent de front : 24 ms pour 1 000.
- **`join!` attend tout, `select!` garde le premier** et abandonne les
  autres, au milieu de leur exécution.
- **Les tâches coûtent peu** : 4 Mio pour 10 000, contre 90 Mio en threads,
  et trois fois moins de temps.
- **L'asynchrone sert à attendre, pas à calculer.**
- **Pas de verrou `std` à travers un `.await`** : la future n'est plus
  `Send`, et le compilateur le dit.
