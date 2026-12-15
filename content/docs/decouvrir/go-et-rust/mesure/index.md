---
title: "I.3.2 La même mesure"
weight: 2
---

# I.3.2 La même mesure

## Deux programmes, écrits deux fois

Comparer deux langages sur des programmes différents ne mesure que les
programmes. Ici, les deux programmes de la boutique sont écrits deux fois,
ligne pour ligne, avec les mêmes structures de données, sans optimisation
propre à l'un ou à l'autre :

| Programme | Ce qu'il fait | Rust | Go |
|---|---|---|---|
| agrégation | charge 5 millions de lignes de commande, puis calcule le chiffre d'affaires de chacun des 50 000 produits | [`agregation.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/go-et-rust/src/bin/agregation.rs) | [`agregation/main.go`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/go-et-rust/go/cmd/agregation/main.go) |
| cache | 10 millions d'opérations sur un cache d'un million de paniers, chacune chronométrée | [`cache.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/go-et-rust/src/bin/cache.rs) | [`cache/main.go`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/go-et-rust/go/cmd/cache/main.go) |

Les données viennent du même générateur pseudo-aléatoire, recopié dans les
deux langages. Un test de chaque côté vérifie qu'ils tirent la même suite.
Les deux versions calculent donc exactement les mêmes résultats, ce qui sert
de contrôle.

Le script [`demo.sh`](demo.sh) compile les deux versions, puis lance chaque
programme trois fois. Sortie complète : [`resultats.txt`](resultats.txt).
Conditions : un portable de 2019 sous Linux, rien d'autre en cours
d'exécution, Go 1.27.4 et Rust 1.100.1 avec leurs réglages par défaut
(`go build`, `cargo build --release`).

## Compiler

```text
== compilation (programme seul, bibliothèque standard déjà compilée)
Go   : 0.2 s
Rust : 0.4 s

== taille des binaires
agregation  Go  2334 Kio   Rust   467 Kio
cache       Go  2349 Kio   Rust   462 Kio
```

Go compile deux fois plus vite, sur ces programmes d'une centaine de lignes
sans dépendance. Sur un vrai projet, avec des dizaines de dépendances, des
génériques et des macros, l'écart se creuse nettement en faveur de Go : c'est
le reproche le plus fréquent fait à Rust. Ce point n'est pas mesuré ici.

Le binaire Rust est cinq fois plus petit, mais la comparaison n'est pas
équitable. Le binaire Go est **statique** : il contient tout, y compris son
environnement d'exécution et son ramasse-miettes. Le binaire Rust est lié
dynamiquement à la bibliothèque C du système (`libc`), qu'il ne contient pas.

## L'agrégation : Rust n'est pas toujours le plus léger

```text
== agregation, Go
lignes : 5000000, produits : 50000
P20755 : 250918.42 €
P41362 : 237503.90 €
P12848 : 234898.49 €
essai 1 : durée 1.09 s, mémoire max 244440 Kio
essai 2 : durée 1.13 s, mémoire max 244568 Kio
essai 3 : durée 1.26 s, mémoire max 244184 Kio

== agregation, Rust
lignes : 5000000, produits : 50000
P20755 : 250918.42 €
P41362 : 237503.90 €
P12848 : 234898.49 €
essai 1 : durée 1.18 s, mémoire max 356628 Kio
essai 2 : durée 1.18 s, mémoire max 356648 Kio
essai 3 : durée 1.10 s, mémoire max 356540 Kio
```

Mêmes résultats, même durée à la variabilité près. Mais Rust prend **près de
50 % de mémoire en plus**. Ce n'est pas le ramasse-miettes qui gagne ici :
c'est la représentation des chaînes. Chaque ligne garde le code de son
produit, une chaîne de six caractères comme `P20755`.

- En Rust, une `String` occupe 24 octets dans la structure (adresse, capacité,
  longueur), plus un bloc alloué à part. L'allocateur du système
  ne sert pas de bloc de moins de 32 octets, en-tête compris.
- En Go, une chaîne occupe 16 octets (adresse, longueur), et l'allocateur de
  Go range les petites chaînes, qui ne contiennent aucun pointeur, côte à côte
  dans des blocs de 16 octets.

À cinq millions de lignes, l'écart d'une trentaine d'octets par ligne fait les
100 Mio de différence. Ce calcul est une estimation, à partir des tailles
documentées des deux langages et de l'allocateur de la bibliothèque C.

> [!TIP]
> En Rust, la représentation est un choix du programmeur, et ce choix était
> mauvais : stocker un identifiant numérique (`u32`) au lieu d'une `String`
> par ligne, ou une `Box<str>` (16 octets), réduirait l'écart. Go pourrait
> faire de même. Ces variantes ne sont pas mesurées ici.

## Le cache : le ramasse-miettes se voit dans la mémoire

```text
== cache, Go
trouvés : 4692617 sur 10000000, contrôle : 18762804595334
essai 1 : durée 4.90 s, mémoire max 390596 Kio
          latence (ns) : p50 298  p99 834  p99.9 22045  p99.99 31227  max 299381
          ramasse-miettes : 7 passages, pause totale 0.5 ms
essai 2 : durée 4.90 s, mémoire max 388760 Kio
          latence (ns) : p50 299  p99 839  p99.9 22131  p99.99 31325  max 410105
          ramasse-miettes : 7 passages, pause totale 0.3 ms
essai 3 : durée 5.14 s, mémoire max 389060 Kio
          latence (ns) : p50 311  p99 888  p99.9 22514  p99.99 32389  max 490860
          ramasse-miettes : 7 passages, pause totale 0.4 ms

== cache, Rust
trouvés : 4692617 sur 10000000, contrôle : 18762804595334
essai 1 : durée 3.99 s, mémoire max 163624 Kio
          latence (ns) : p50 259  p99 772  p99.9 21100  p99.99 30452  max 255449
essai 2 : durée 3.69 s, mémoire max 163240 Kio
          latence (ns) : p50 236  p99 701  p99.9 20518  p99.99 29677  max 197936
essai 3 : durée 3.57 s, mémoire max 163496 Kio
          latence (ns) : p50 228  p99 657  p99.9 20747  p99.99 30099  max 226067
```

Trois constats :

1. **La mémoire** : Go occupe environ 380 Mio, Rust 160 Mio, 2,4 fois moins.
   C'est la marge de `GOGC` vue à la [page précédente](../memoire/) : le tas
   Go grossit avant que le ramasse-miettes ne passe. Rust rend chaque panier
   évincé tout de suite.
2. **Le débit** : Rust termine environ 25 % plus vite (3,7 s contre 4,9 s en
   médiane), et sa latence médiane est plus basse (236 ns contre 299 ns).
3. **La latence de queue** : elle est presque la même. Au 99,99ᵉ percentile,
   30 µs dans les deux langages. Le ramasse-miettes de Go est passé sept fois
   et a arrêté le programme moins d'une demi-milliseconde au total, sur cinq
   secondes. Les pics de Discord, en 2020, ne se reproduisent pas ici avec
   Go 1.27.

Les latences élevées des deux côtés (20 µs au 99,9ᵉ percentile, et le maximum)
viennent surtout de ce que les deux programmes partagent : un agrandissement
de la table, une page mémoire touchée pour la première fois, une interruption
du système. Le maximum varie du simple au double d'un essai à l'autre, il ne
départage pas les langages.

> [!WARNING]
> Ces chiffres valent pour ces deux programmes, sur cette machine. Un cache de
> plusieurs dizaines de gigaoctets, ou un service très allocateur, changerait
> l'équilibre. La conclusion générale est plus modeste : à code égal, Rust
> consomme en général moins de mémoire et un peu moins de processeur ; un Go
> moderne n'a plus de pauses visibles sur un tas de cette taille.

La [page suivante](../choisir/) élargit la comparaison au-delà de la mesure.
