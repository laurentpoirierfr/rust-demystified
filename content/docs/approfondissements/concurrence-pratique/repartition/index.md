---
title: "V.2.1 Répartir un calcul inégal"
weight: 1
---

# V.2.1 Répartir un calcul inégal

## Le calcul nocturne

Chaque nuit, la boutique recalcule les recommandations de ses 2 000
produits. Le coût d'un produit dépend de son nombre d'avis, et le catalogue
suit une loi de Zipf : le produit le plus populaire en a deux fois plus que
le deuxième, dix fois plus que le dixième
([`src/lib.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/concurrence-pratique/src/lib.rs)). Le calcul simulé est une boucle qui ne se
vectorise pas, que l'optimiseur ne peut pas supprimer.

Sortie du script [`demo.sh`](demo.sh) : [`resultats.txt`](resultats.txt).

```text
== 1. répartir un calcul inégal
-- cargo run --release --bin repartition
-- 2000 produits, 407 millions de tours ; le premier en demande 9.8 %, les 125 premiers 54.4 %
   machine : 16 threads matériels
-- séquentiel                      716.7 ms
   le premier produit seul          69.2 ms  ← borne : aucun découpage ne fait mieux
```

Un produit ne se découpe pas : le premier, à lui seul, fixe une borne de
69 ms. Avec 16 threads matériels, l'idéal est donc autour de 70 à 90 ms.

## Des tranches fixes

La solution évidente : couper le catalogue en 16 tranches de 125 produits,
un thread par tranche, avec `thread::scope` (chapitre II.13)
([`src/bin/repartition.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/concurrence-pratique/src/bin/repartition.rs)).

```text
-- 16 tranches fixes               392.4 ms  (× 1.8)
   tranche 1 :   391.5 ms ; tranche 2 :    70.0 ms ; tranche 16 :    19.9 ms
```

Quinze threads finissent en moins de 70 ms et attendent ; le premier, qui a
reçu 54 % du travail, en met 392. Le programme va aussi vite que sa tranche
la plus lourde. Couper en parts égales de **nombre d'éléments** ne donne des
parts égales de **travail** que si chaque élément coûte autant.

## Le vol de travail de rayon, et sa limite

rayon ne découpe pas d'avance : chaque thread a sa file de morceaux, et un
thread inactif **vole** la moitié d'un morceau dans la file d'un autre.

```text
-- rayon, par_iter                 280.8 ms  (× 2.6)
-- rayon, with_max_len(1)          122.1 ms  (× 5.9)
-- témoin : même travail, réparti également : séquentiel   962.6 ms, par_iter    78.2 ms  (× 12.3)
```

Le témoin montre que rayon sait faire : sur des éléments de même coût,
`par_iter` va 12 fois plus vite. Mais sur le catalogue, il ne fait guère
mieux que les tranches. La raison : pour ne pas payer le découpage d'un
million d'éléments, rayon **cesse de diviser** quand il pense avoir assez
de morceaux pour ses threads, et un morceau en cours de traitement ne se
divise plus. Le morceau qui contient les premiers produits reste trop gros.

`with_max_len(1)` lui dit de diviser jusqu'à l'élément :

```rust
    (0..PRODUITS)
        .into_par_iter()
        .with_max_len(1)
        .map(|i| travail(i as u64, cout(i)))
        .reduce(|| 0, |a, b| a ^ b)
```

C'est bon marché ici, parce que chaque élément coûte au moins 40 000 tours.
Sur un million d'éléments minuscules, le découpage coûterait plus que le
calcul (chapitre III.9) ; `with_min_len` fait alors l'inverse. Trier le
travail du plus lourd au plus léger aide aussi : les gros morceaux partent
en premier, et les petits comblent les trous à la fin.

## Ce qu'apportent les threads

```text
-- with_max_len(1) selon le nombre de threads
    1 threads    804.2 ms  (× 0.9)
    2 threads    430.6 ms  (× 1.7)
    4 threads    208.6 ms  (× 3.4)
    8 threads    127.4 ms  (× 5.6)
   12 threads    102.4 ms  (× 7.0)
   16 threads     88.1 ms  (× 8.1)
```

Le gain est presque proportionnel jusqu'à 4 threads, puis s'infléchit :
au-delà de 8, les threads se partagent les 8 cœurs physiques
(*hyperthreading*), et le processeur baisse sa fréquence quand tous ses
cœurs chauffent. À 16 threads, on atteint 88 ms, près de la borne du
premier produit.
