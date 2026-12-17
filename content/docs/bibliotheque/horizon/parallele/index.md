---
title: "III.9.3 rand et rayon"
weight: 3
---

# III.9.3 rand et rayon

## rand : du hasard reproductible

Les démonstrations de ce livre tirent leurs données avec une **graine
fixe**, pour obtenir les mêmes chiffres à chaque exécution
([`src/lib.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/horizon/src/lib.rs)) :

```rust
    let mut rng = StdRng::seed_from_u64(graine);
    (0..n)
        .map(|_| {
            let nb = rng.random_range(1..=5);
            Commande {
                lignes: (0..nb)
                    .map(|_| (rng.random_range(10..=50_000), rng.random_range(1..=3)))
                    .collect(),
            }
        })
        .collect()
```

`rand::rng()` donne un générateur initialisé par le système, pour le
hasard de tous les jours. `StdRng::seed_from_u64` donne une suite
déterministe : la même graine, les mêmes commandes, sur toute machine (à
version de `rand` égale). Pour une clé ou un jeton de session, on utilise
`OsRng` ou `rand::rng()`, jamais une graine fixe.

## rayon : un mot à changer

**rayon** répartit le travail d'un itérateur sur un groupe de threads, un
par cœur logique. Pour s'en servir, `iter()` devient `par_iter()`
([`src/bin/parallele.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/horizon/src/bin/parallele.rs)) :

```rust
    let p: u64 = toutes.par_iter().map(|c| c.total()).sum();
```

```rust
    b.par_sort_unstable();
```

Le système de types fait la sécurité : la closure doit être `Send + Sync`
(chapitre II.13), si bien qu'un état partagé non protégé ne compile pas.
Sortie du script [`demo.sh`](../outils/demo.sh), deux exécutions :
[`resultats.txt`](resultats.txt).

```text
== 3. rand et rayon
-- cargo run --release --bin parallele
-- 5 000 000 commandes tirées avec la graine 2026 en 316 ms ; la première : [(15041, 1)]
   threads de rayon : 16
-- somme des totaux : 749992392048 (séquentiel) = 749992392048 (parallèle) : true
   iter       45.5 ms
   par_iter   15.4 ms  (× 3.0)
-- tri des 5 000 000 totaux
   sort_unstable       85.4 ms
   par_sort_unstable   24.3 ms  (× 3.5)
-- 1 000 commandes seulement, 1 000 fois
   iter        4.0 ms
   par_iter   23.3 ms  (× 0.2)
-- cargo run --release --bin parallele
…
   iter       46.7 ms
   par_iter   13.9 ms  (× 3.4)
…
   sort_unstable       87.7 ms
   par_sort_unstable   24.1 ms  (× 3.6)
…
   iter        3.4 ms
   par_iter   24.2 ms  (× 0.1)
```

- La même graine donne la même première commande et la même somme aux deux
  exécutions ; parallèle et séquentiel donnent la même somme.
- **× 3 à 3,6, pas × 16** : la machine a 8 cœurs physiques (16 threads), et
  la somme lit 5 millions de petits vecteurs dispersés en mémoire. Elle est
  limitée par la mémoire, pas par le calcul. Un calcul plus lourd par
  commande se paralléliserait mieux.
- **Sur 1 000 commandes, `par_iter` est 6 à 10 fois plus lent** : répartir
  le travail, réveiller les threads et réunir les résultats coûte quelques
  microsecondes, plus que le calcul lui-même (4 µs). Le parallélisme se
  mesure avant de s'adopter.

rayon est fait pour le **calcul** ; pour attendre le réseau ou la base,
c'est le rôle de Tokio (chapitre III.5). Dans un service Tokio, un gros
calcul parallèle s'envoie à rayon depuis `spawn_blocking`.

## Ce qu'il faut retenir du chapitre

- **Une petite bibliothèque standard, des crates de référence** : on ne
  réécrit ni un analyseur de ligne de commande, ni un moteur de regex.
- **clap** : la ligne de commande est un type ; aide, erreurs, suggestions
  et validation en sont dérivées.
- **uuid v7** pour les clés primaires : unique sans coordination, et trié
  dans l'ordre de création.
- **regex garantit un temps linéaire** : 4 ms pour un million de
  caractères là où un moteur à retour arrière prend 0,7 s pour 25. Elle
  refuse les références arrière et les assertions avant.
- **sqlx** : des lignes typées, des paramètres liés, des transactions annulées
  par `Drop` ; `query!` vérifie le SQL à la compilation.
- **rand avec une graine** pour des simulations reproductibles, jamais pour
  un secret.
- **rayon** : `par_iter()`, × 3 à 3,6 sur une somme limitée par la mémoire,
  et 6 à 10 fois plus lent sur un petit volume. Mesurer avant d'adopter.
