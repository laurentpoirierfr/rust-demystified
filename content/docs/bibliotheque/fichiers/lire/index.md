---
title: "III.2.1 Lire un million de lignes"
weight: 1
---

# III.2.1 Lire un million de lignes

## Trois façons de lire

Le programme
[`src/bin/lire.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/fichiers/src/bin/lire.rs)
additionne les prix d'un catalogue d'un million de lignes (35 Mo), de trois
façons :

- **`fs::read_to_string`** charge tout le fichier dans une `String`, puis
  `lines()` le découpe sans copie ;
- **`BufReader::lines()`** lit par blocs de 8 Kio, et rend une nouvelle
  `String` par ligne ;
- **`BufReader::read_line`** lit par blocs aussi, mais remplit un tampon
  fourni par l'appelant, réutilisé d'une ligne à l'autre.

```rust
        "lines" => BufReader::new(File::open(&chemin).unwrap())
            .lines()
            .skip(1)
            .map(|l| analyser(&l.unwrap()).unwrap().centimes as u64)
            .sum(),
```

Deux exécutions de chaque, en cache chaud. Sortie du script
[`demo.sh`](demo.sh) : [`resultats.txt`](resultats.txt).

```text
== 1. lire un catalogue d'un million de lignes
-- cargo run --release --bin lire -- ~/tmp/catalogue.csv tout
   tout       total 5049039600 ·  101 ms · mémoire max  36012 Kio
-- cargo run --release --bin lire -- ~/tmp/catalogue.csv lines
   lines      total 5049039600 ·  115 ms · mémoire max   2360 Kio
-- cargo run --release --bin lire -- ~/tmp/catalogue.csv read_line
   read_line  total 5049039600 ·  105 ms · mémoire max   2372 Kio
-- cargo run --release --bin lire -- ~/tmp/catalogue.csv tout
   tout       total 5049039600 ·  107 ms · mémoire max  36200 Kio
-- cargo run --release --bin lire -- ~/tmp/catalogue.csv lines
   lines      total 5049039600 ·  118 ms · mémoire max   2360 Kio
-- cargo run --release --bin lire -- ~/tmp/catalogue.csv read_line
   read_line  total 5049039600 ·  110 ms · mémoire max   2352 Kio
```

- Le **temps** est presque le même : 101 à 118 ms. L'analyse des lignes
  (découpage, conversion du prix, deux `String` par produit) coûte plus que
  la lecture.
- La **mémoire** ne l'est pas : 36 Mo pour tout charger, 2,4 Mo ligne à
  ligne. Le fichier d'un gros fournisseur, à 2 Go, tiendrait ligne à ligne,
  pas d'un coup.
- `lines()` alloue une `String` par ligne ; `read_line`, avec son tampon
  réutilisé, n'en alloue qu'une. L'écart est de 5 à 10 %.

## Ce que fait le tampon

`strace` compte les appels système `read` faits sur le fichier :

```text
-- appels système read sur le fichier (strace)
   tout           15 appels read
   read_line    4262 appels read
```

`read_to_string` demande la taille du fichier et lit par très gros blocs :
15 appels. `BufReader` lit par blocs de 8 Kio : 35 Mo / 8 Kio ≈ 4 250
appels, quel que soit le nombre de lignes. Sans `BufReader`, `read_line`
n'existe pas : un `File` seul n'implémente que `Read`, qui lit des octets ;
c'est `BufRead` qui sait trouver une fin de ligne dans un tampon.

> [!TIP]
> Pour un vrai fichier CSV, avec des guillemets, des séparateurs dans les
> champs et des fins de ligne Windows, la crate `csv` (avec `serde`, au
> chapitre III.4) fait le découpage correctement, et aussi vite.
