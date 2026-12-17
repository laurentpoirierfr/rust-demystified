---
title: "II.10.2 Des itérateurs paresseux"
weight: 2
---

# II.10.2 Des itérateurs paresseux

## Adaptateurs et consommateurs

Un itérateur est un type qui implémente le trait `Iterator`, et sa seule
méthode obligatoire, `next()`, qui rend `Some(valeur)` ou `None` à la fin.
Toutes les autres (plus de soixante-dix) sont fournies par défaut.

- Les **adaptateurs** rendent un nouvel itérateur : `map`, `filter`,
  `take`, `skip`, `enumerate`, `zip`, `chain`, `rev`…
- Les **consommateurs** parcourent l'itérateur et rendent un résultat :
  `sum`, `count`, `collect`, `fold`, `max_by_key`, `any`, `find`,
  `for_each`…

Un adaptateur ne fait **rien** quand on l'appelle : il construit une
structure qui garde l'itérateur source et la fermeture. Le travail commence
quand un consommateur réclame des valeurs, et s'arrête dès qu'il n'en veut
plus ([`src/bin/paresse.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/iterateurs/src/bin/paresse.rs)) :

```rust
    let chaine = prix.iter().map(|p| {
        println!("   map {p}");
        p * 2
    });
    println!("-- consommation par take(2).collect()");
```

Sortie du script [`demo.sh`](../fermetures/demo.sh) :
[`resultats.txt`](resultats.txt).

```text
== 2. des itérateurs paresseux
-- cargo run --release --bin paresse
-- construction de la chaîne
-- consommation par take(2).collect()
   map 3490
   map 20
   résultat [6980, 40]
```

Rien n'est affiché à la construction ; à la consommation, `map` n'est appelé
que deux fois sur quatre prix, car `take(2)` s'arrête après deux valeurs. Il
n'y a pas de tableau intermédiaire : chaque valeur traverse toute la chaîne
avant que la suivante ne soit lue.

Une chaîne jamais consommée n'a donc aucun effet. Le compilateur le signale,
par un avertissement et non une erreur :

```text
-- rustc --edition 2024 refus/paresseux.rs
warning: `Iterator::map` call that discard the iterator's values
 --> refus/paresseux.rs:5:22
  |
5 |     stock.iter_mut().map(|s| *s -= 1);
…
  = note: `Iterator::map`, like many of the methods on `Iterator`, gets executed lazily, meaning that its effects won't be visible until it is iterated
…
help: you might have meant to use `Iterator::for_each`
  |
5 -     stock.iter_mut().map(|s| *s -= 1);
5 +     stock.iter_mut().for_each(|s| *s -= 1);
```

Le stock n'est jamais décrémenté. Pour un effet de bord, `for_each`, ou plus
simplement une boucle `for`.

## Le chiffre d'affaires en un passage

`fold` est le consommateur le plus général : il part d'un accumulateur et le
fait évoluer à chaque valeur. Les huit chiffres d'affaires se calculent en
un seul parcours
([`src/lib.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/iterateurs/src/lib.rs)) :

```rust
pub fn ca_par_categorie(ventes: &[Vente]) -> [u64; 8] {
    ventes
        .iter()
        .filter(|v| !v.remboursee)
        .fold([0; 8], |mut totaux, v| {
            totaux[v.categorie as usize] += v.quantite as u64 * v.centimes as u64;
            totaux
        })
}
```

```text
-- chiffre d'affaires par catégorie, 1 000 000 de ventes
   catégorie 0 :    927633100 centimes
   catégorie 1 :    929513495 centimes
   catégorie 2 :    928788362 centimes
   catégorie 3 :    920356522 centimes
   catégorie 4 :    925090540 centimes
   catégorie 5 :    929982282 centimes
   catégorie 6 :    927216643 centimes
   catégorie 7 :    931354800 centimes
   meilleure catégorie : Some(7)
   ventes remboursées : 49802
```

`max_by_key` rend un `Option` : il n'y a pas de maximum dans une liste vide.
Les ventes sont tirées par un générateur à graine fixe : les chiffres sont
les mêmes à chaque exécution.

## `iter`, `iter_mut`, `into_iter`

Un vecteur se parcourt de trois façons, selon ce qu'on veut en faire, et la
possession du [chapitre II.3](../../possession/) décide :

| Méthode | Produit | Le vecteur après |
|---|---|---|
| `iter()` | `&T` | intact |
| `iter_mut()` | `&mut T` | modifié sur place |
| `into_iter()` | `T` | consommé, plus utilisable |

`for x in &v` appelle `iter()`, `for x in &mut v` appelle `iter_mut()`, et
`for x in v` appelle `into_iter()`.
