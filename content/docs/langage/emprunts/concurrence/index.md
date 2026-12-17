---
title: "II.4.3 Le data race"
weight: 3
---

# II.4.3 Le data race

## Le stock partagé, en Go

Un **data race** se produit quand deux fils d'exécution accèdent à la même
mémoire en même temps, que l'un des deux écrit, et que rien ne les
synchronise. Huit goroutines retirent chacune 12 500 articles d'un stock de
100 000
([`go/cmd/stock/main.go`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/emprunts/go/cmd/stock/main.go)) :

```go
stock := 100_000
var wg sync.WaitGroup
for range 8 {
	wg.Go(func() {
		for range 12_500 {
			stock--
		}
	})
}
wg.Wait()
```

Le compilateur Go l'accepte. Le script [`demo.sh`](../references/demo.sh)
le lance cinq fois. Sortie : [`resultats.txt`](resultats.txt).

```text
== 3. le data race : Go, puis Rust
-- Go : go run ./cmd/stock (100 000 - 8 × 12 500, attendu : 0)
   essai 1 : stock final 47355
   essai 2 : stock final 60949
   essai 3 : stock final 54797
   essai 4 : stock final 39572
   essai 5 : stock final 56859
```

Il devrait rester 0 article ; il en reste entre 39 572 et 60 949, un nombre
différent à chaque essai. `stock--` lit la valeur, retire 1, puis écrit le
résultat. Deux goroutines qui lisent la même valeur écrivent le même
résultat, et l'un des deux retraits est perdu. Dans la boutique, ce sont des
articles vendus que le stock croit encore avoir.

Avec une `map` partagée, le runtime de Go s'en aperçoit parfois, et arrête
tout le programme
([`go/cmd/panier/main.go`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/emprunts/go/cmd/panier/main.go)) :

```text
-- Go : go run ./cmd/panier (8 goroutines, une map)
   exécution 1 : fatal error: concurrent map writes
   exécution 2 : fatal error: concurrent map writes
   exécution 3 : fatal error: concurrent map writes
```

Go fournit un détecteur, `-race`, qui instrumente chaque accès à la mémoire :

```text
-- Go : go run -race ./cmd/stock
==================
WARNING: DATA RACE
Read at 0x… by goroutine …:
  main.main.func1()
      ~/Projects/rust-demystified/exemples/emprunts/go/cmd/stock/main.go:17 +0x…
…
Found 2 data race(s)
(code de sortie : 66)
```

Il trouve le bug, mais **à l'exécution**, et seulement sur les chemins que
l'exécution a parcourus. Il ralentit aussi le programme : on le lance en
test, rarement en production. Un data race dans une branche que les tests
n'atteignent pas reste invisible.

## Le même code, en Rust

La même boucle, en Rust, avec des fils d'exécution qui empruntent le stock
([`refus/fils.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/emprunts/refus/fils.rs)) :

```rust
let mut stock: u32 = 100_000;
thread::scope(|s| {
    for _ in 0..8 {
        s.spawn(|| {
            for _ in 0..12_500 {
                stock -= 1;
            }
        });
    }
});
```

```text
-- Rust : la même boucle, sans protection
-- rustc --edition 2024 refus/fils.rs
error[E0499]: cannot borrow `stock` as mutable more than once at a time
   --> refus/fils.rs:8:21
…
  8 |               s.spawn(|| {
    |               -       ^^ `stock` was mutably borrowed here in the previous iteration of the loop
…
 10 | |                     stock -= 1;
    | |                     ----- borrows occur due to use of `stock` in closure
```

C'est la même erreur que deux `&mut` sur un panier, à la page précédente.
Chaque fil d'exécution veut un emprunt exclusif du stock, et il y en a huit en
même temps. Rust n'a pas de règle spéciale pour la concurrence : la règle des
emprunts suffit à interdire le data race, **à la compilation**, sur tous les
chemins du programme, testés ou non.

Pour partager une valeur modifiable entre fils d'exécution, il faut un type
fait pour : un **compteur atomique**, ou un `Mutex` (chapitre II.13). Ces
types se modifient à travers une référence partagée `&`, parce qu'ils
synchronisent eux-mêmes les accès
([`src/bin/stock.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/emprunts/src/bin/stock.rs)) :

```rust
let stock = AtomicU32::new(100_000);
thread::scope(|s| {
    for _ in 0..8 {
        s.spawn(|| {
            for _ in 0..12_500 {
                stock.fetch_sub(1, Ordering::Relaxed);
            }
        });
    }
});
```

```text
-- Rust : avec un compteur atomique
-- cargo run --bin stock
   essai 1 : stock final 0
   essai 2 : stock final 0
   essai 3 : stock final 0
   essai 4 : stock final 0
   essai 5 : stock final 0
```

> [!WARNING]
> Rust interdit les data races, pas toutes les **situations de concurrence**
> (*race conditions*). Lire le stock, vérifier qu'il en reste, puis le
> décrémenter en deux opérations atomiques séparées laisse deux clients
> acheter le dernier moulin : chaque accès est synchronisé, mais la décision,
> non. Un interblocage entre deux `Mutex` reste possible, lui aussi. Le
> compilateur garantit que la mémoire n'est pas corrompue ; la logique reste
> à la charge du programmeur.

## Ce qu'il faut retenir du chapitre

- **Emprunter, c'est prêter sans donner.** `&T` pour lire, `&mut T` pour
  modifier ; le `&` se voit dans la signature et à l'appel.
- **Une référence est une adresse**, jamais nulle, toujours vers une valeur
  vivante, sans aucun coût à l'exécution.
- **Plusieurs lecteurs ou un seul écrivain.** Cette règle refuse de modifier
  une collection pendant qu'on la parcourt (E0502) et deux écritures
  simultanées (E0499).
- **Un emprunt finit à sa dernière utilisation**, pas à la fin du bloc.
- **La même règle interdit le data race**, à la compilation et sur tous les
  chemins. En Go, le même code compile, perd des retraits de stock, et
  `-race` ne le voit qu'à l'exécution.
- **Elle n'interdit pas les erreurs de logique concurrente** : une
  vérification et une modification séparées restent un bug.
