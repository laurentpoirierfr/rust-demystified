---
title: "II.13.2 Partager l'état : le dernier moulin"
weight: 2
---

# II.13.2 Partager l'état : le dernier moulin

## `Arc` et `Mutex`

Pour que huit threads lancés par `spawn` accèdent au même stock, il faut
deux choses :

- **plusieurs propriétaires** : `Arc<T>`, le `Rc` du
  [chapitre II.12](../../pointeurs/partage/) avec un compteur atomique ;
- **un accès en écriture partagé** : `Mutex<T>`, un verrou qui **contient**
  la donnée. `lock()` rend une garde qui donne accès à la valeur, et rend le
  verrou quand elle est détruite.

`Arc` seul ne donne qu'un accès en lecture. Sortie du script
[`demo.sh`](../threads/demo.sh) : [`resultats.txt`](resultats.txt).

```text
-- rustc --edition 2024 refus/arc_mutable.rs
error[E0594]: cannot assign to data in an `Arc`
 --> refus/arc_mutable.rs:9:9
  |
9 |         *copie -= 1;
  |         ^^^^^^^^^^^ cannot assign
  |
  = help: trait `DerefMut` is required to modify through a dereference, but it is not implemented for `Arc<i64>`
```

En Java ou en Go, le verrou et la donnée sont deux objets séparés, et rien
n'oblige à prendre l'un avant de toucher l'autre. En Rust, la donnée est
**dans** le verrou : on ne peut pas l'atteindre sans le prendre, ni le
rendre en gardant une référence vers elle.

## Le moulin vendu huit fois

Chaque client lit le stock ; s'il reste un moulin, il vérifie son paiement
(20 ms), puis décrémente le stock. Première version : le verrou est pris
pour lire, rendu, puis repris pour écrire
([`src/lib.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/concurrence/src/lib.rs)) :

```rust
            thread::spawn(move || {
                depart.wait();
                let disponible = *stock.lock().unwrap() > 0;
                if disponible {
                    thread::sleep(PAIEMENT);
                    *stock.lock().unwrap() -= 1;
                }
                disponible
            })
```

Une `Barrier` fait partir les huit threads ensemble. Le programme compile ;
chaque accès au stock est protégé ; il n'y a aucune course aux données.

```text
-- cargo run --release --bin moulin
-- 8 clients, 1 moulin en stock, paiement de 20 ms
   verrou par accès        : 8 moulins vendus, stock final -7
   verrou par accès        : 8 moulins vendus, stock final -7
   verrou par accès        : 8 moulins vendus, stock final -7
```

Huit moulins vendus, stock à −7, à chaque exécution. Les huit clients ont lu
« 1 » avant que le premier n'ait écrit « 0 ». C'est une **condition de
course** (*race condition*) : une erreur de logique, où le résultat dépend
de l'ordre des opérations. Le compilateur ne peut pas la voir : il ne sait
pas que la lecture et l'écriture forment une seule transaction.

La correction : garder le verrou de la lecture jusqu'à l'écriture.

```rust
            thread::spawn(move || {
                depart.wait();
                let mut stock = stock.lock().unwrap();
                if *stock > 0 {
                    thread::sleep(PAIEMENT);
                    *stock -= 1;
                    true
                } else {
                    false
                }
            })
```

```text
   verrou par transaction  : 1 moulin vendu, stock final 0 · 20 ms
   verrou par transaction  : 1 moulin vendu, stock final 0 · 20 ms
   verrou par transaction  : 1 moulin vendu, stock final 0 · 20 ms
```

Le premier client prend le verrou, paie, décrémente ; les sept autres
attendent, puis lisent 0. Le tout prend 20 ms : un seul paiement a lieu.
C'est le même problème, et la même solution, qu'une base de données
(`SELECT … FOR UPDATE`) : la portée du verrou doit couvrir toute la
transaction. Le garder pendant un appel lent, comme ici, bloque les autres :
dans une vraie boutique, on réserverait le moulin, puis on paierait hors du
verrou.

> [!IMPORTANT]
> Rust empêche les **courses aux données** : deux accès simultanés à la même
> mémoire, dont un en écriture. Il n'empêche ni les **conditions de
> course** (une transaction coupée en deux), ni les **interblocages** (deux
> threads qui attendent chacun le verrou de l'autre). Ceux-là restent
> l'affaire de la conception.

## `Send` et `Sync`

Comment le compilateur sait-il qu'un `Rc` ne peut pas changer de thread,
et qu'un `Arc<Mutex<T>>` le peut ? Par deux traits marqueurs, sans méthode,
que le compilateur implémente seul pour chaque type d'après ses champs :

- **`Send`** : une valeur de ce type peut être **déplacée** vers un autre
  thread. `Rc` ne l'est pas, à cause de son compteur non atomique.
- **`Sync`** : une valeur de ce type peut être **partagée** par référence
  entre threads. `RefCell` ne l'est pas, à cause de son compteur d'emprunts
  non atomique ; `Mutex` l'est.

`thread::spawn` exige que sa fermeture soit `Send`. Tout le reste en
découle : l'erreur du [chapitre II.12](../../pointeurs/partage/) sur `Rc`
vient de cette contrainte, pas d'une règle spéciale pour les threads.
