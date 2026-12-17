---
title: "II.11.1 Le catalogue dans une HashMap"
weight: 1
---

# II.11.1 Le catalogue dans une `HashMap`

## Insérer, chercher, regrouper

Le programme
[`src/bin/catalogue.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/collections/src/bin/catalogue.rs)
indexe douze produits par référence, puis additionne le stock de chaque
catégorie. `get` rend un `Option` : une référence inconnue n'est pas une
exception, c'est `None`. Sortie du script [`demo.sh`](demo.sh) :
[`resultats.txt`](resultats.txt).

```text
== 1. le catalogue dans une HashMap
-- cargo run --release --bin catalogue
-- 12 produits indexés par référence
   REF-000003 : Produit 3 à 1140 centimes
   REF-999999 : None
```

Pour regrouper, l'**API `entry`** cherche la clé une seule fois, et rend une
place où lire ou écrire, que la clé existe déjà ou non :

```rust
    let mut stock_par_categorie: HashMap<&str, u32> = HashMap::new();
    for p in &produits {
        *stock_par_categorie.entry(&p.categorie).or_insert(0) += p.stock;
    }
```

En Go, il faudrait `m[k] += v` (qui marche grâce à la valeur zéro) ; en
Java, `merge` ou `getOrDefault` puis `put`, deux recherches.

## L'ordre d'itération

```text
-- stock par catégorie, HashMap : ordre arbitraire
   thé       18
   filtres  136
   moulins   99
   café      87
-- la même, en BTreeMap : ordre des clés
   café      87
   filtres  136
   moulins   99
   thé       18
```

Une `HashMap` ne garantit aucun ordre, et l'ordre **change d'une exécution
à l'autre** : la fonction de hachage par défaut, SipHash, tire une clé au
hasard au démarrage du programme. C'est voulu : un attaquant qui connaîtrait
la fonction pourrait envoyer des milliers de clés qui tombent dans la même
case, et transformer chaque recherche en parcours. Go fait de même ; Java
ne le fait pas.

Une `BTreeMap` est un arbre équilibré : ses clés sont toujours parcourues
dans l'ordre. Elle permet aussi les recherches par intervalle
(`range("REF-000100".."REF-000200")`).

## Les clés empruntées

L'index du programme a pour clés des `&str` empruntés aux produits : aucune
chaîne n'est copiée. Le compilateur garantit alors que le catalogue vit et
ne change pas tant que l'index sert :

```text
-- rustc --edition 2024 refus/cle_emprunt.rs
error[E0502]: cannot borrow `catalogue` as mutable because it is also borrowed as immutable
  --> refus/cle_emprunt.rs:11:5
   |
 8 |     for (i, r) in catalogue.iter().enumerate() {
   |                   --------- immutable borrow occurs here
...
11 |     catalogue.clear();
   |     ^^^^^^^^^^^^^^^^^ mutable borrow occurs here
12 |     println!("{:?}", index.get("REF-000001"));
   |                      ----- immutable borrow later used here
```

En Java, l'index garderait les chaînes en vie, et donnerait des résultats
pour un catalogue vidé. Ici, il faut choisir : des clés `String` copiées,
indépendantes du catalogue, ou des clés empruntées et un catalogue figé.

## Chercher une référence : cinq façons, mesurées

Le programme
[`src/bin/recherche.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/collections/src/bin/recherche.rs)
cherche 1 000 références existantes (100 pour le parcours, trop lent) dans
des catalogues de 100, 10 000 et 1 000 000 de produits, meilleur de 5
passages. La cinquième façon remplace SipHash par FNV, une fonction de
hachage plus simple, écrite en vingt lignes dans
[`src/lib.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/collections/src/lib.rs) :

```rust
pub type FnvMap<K, V> = HashMap<K, V, BuildHasherDefault<Fnv>>;
```

Deux exécutions :

```text
-- cargo run --release --bin recherche
-- 100 produits
   Vec, parcours            100 trouvés ·     190.3 ns par recherche
   Vec trié, dichotomie    1000 trouvés ·      71.5 ns par recherche
   HashMap (SipHash)       1000 trouvés ·      24.6 ns par recherche
   HashMap (FNV)           1000 trouvés ·      18.2 ns par recherche
   BTreeMap                1000 trouvés ·      59.6 ns par recherche
-- 10000 produits
   Vec, parcours            100 trouvés ·   17700.0 ns par recherche
   Vec trié, dichotomie    1000 trouvés ·     241.0 ns par recherche
   HashMap (SipHash)       1000 trouvés ·      35.4 ns par recherche
   HashMap (FNV)           1000 trouvés ·      21.6 ns par recherche
   BTreeMap                1000 trouvés ·     166.4 ns par recherche
-- 1000000 produits
   Vec, parcours            100 trouvés · 2932549.2 ns par recherche
   Vec trié, dichotomie    1000 trouvés ·     536.6 ns par recherche
   HashMap (SipHash)       1000 trouvés ·      66.8 ns par recherche
   HashMap (FNV)           1000 trouvés ·      38.0 ns par recherche
   BTreeMap                1000 trouvés ·     293.1 ns par recherche
```

| ns par recherche | 100 | 10 000 | 1 000 000 |
|---|---|---|---|
| `Vec`, parcours | 161 à 190 | 16 000 à 17 700 | 2 770 000 à 2 930 000 |
| `Vec` trié, dichotomie | 61 à 72 | 213 à 241 | 532 à 537 |
| `BTreeMap` | 51 à 60 | 147 à 166 | 293 à 300 |
| `HashMap` (SipHash) | 20 à 25 | 31 à 35 | 67 à 68 |
| `HashMap` (FNV) | 16 à 18 | 19 à 22 | 38 |

- Le **parcours** grandit avec la taille : cent fois plus de produits, cent
  fois plus long. À un million, 3 ms par recherche.
- La **dichotomie** et la **`BTreeMap`** grandissent avec le logarithme :
  de 100 à un million de produits, le temps est multiplié par 6 à 8, pas par
  10 000.
- La **`HashMap`** reste presque constante. Le temps triple tout de même à un
  million : la table (des dizaines de mégaoctets) ne tient plus dans les
  caches du processeur.
- **FNV** gagne 25 à 45 % sur SipHash, pour des clés courtes. Elle n'est
  pas protégée contre les clés choisies : à réserver aux clés qui ne viennent
  pas de l'extérieur. Des crates comme `rustc-hash` ou `ahash` font ce choix
  pour vous.

Même à 100 produits, la `HashMap` est huit fois plus rapide que le parcours.
Le `Vec` trié garde un avantage que la mesure ne montre pas : moins de
mémoire, et un parcours dans l'ordre.
