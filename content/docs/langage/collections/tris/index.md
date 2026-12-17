---
title: "II.11.2 Les ordres de tri"
weight: 2
---

# II.11.2 Les ordres de tri

## Trier par une clé

Un `Vec` se trie sur place. `sort()` utilise l'ordre naturel du type
(`Ord`, chapitre II.8) ; `sort_by_key` trie selon une clé extraite de chaque
élément ; `sort_by` prend une fonction de comparaison complète
([`src/bin/tris.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/collections/src/bin/tris.rs)).
Sortie du script [`demo.sh`](../catalogue/demo.sh) :
[`resultats.txt`](resultats.txt).

```text
== 2. les ordres de tri
-- cargo run --release --bin tris
-- par prix croissant : ["Filtre papier", "Brésil 250 g", "Éthiopie 250 g", "Tasse", "Filtre inox", "Moulin manuel", "Moulin électrique"]
   à 8,90 € : ["Éthiopie 250 g", "Tasse"]
```

`sort` et `sort_by_key` sont **stables** : deux éléments égaux pour la clé
gardent leur ordre d'avant. Le café d'Éthiopie était avant la tasse dans la
liste de départ ; il le reste. `sort_unstable` ne le garantit pas, mais va
plus vite et n'alloue pas.

## Plusieurs critères

Par catégorie, puis par prix décroissant dans chaque catégorie : `cmp` rend
un `Ordering`, et `then_with` ne départage que les égalités.

```rust
    lignes.sort_by(|a, b| {
        a.categorie
            .cmp(b.categorie)
            .then_with(|| b.centimes.cmp(&a.centimes))
    });
```

Inverser `a` et `b` dans la seconde comparaison donne l'ordre décroissant.

```text
-- par catégorie, puis prix décroissant :
   café     Éthiopie 250 g       890
   café     Brésil 250 g         690
   filtres  Filtre inox         1290
   filtres  Filtre papier        290
   moulins  Moulin électrique   7990
   moulins  Moulin manuel       3490
   tasses   Tasse                890
```

La même chose s'écrit avec une clé : un tuple se compare élément par
élément, et `Reverse` inverse l'ordre d'un élément.

```rust
    lignes.sort_by_key(|l| (Reverse(l.centimes), l.nom));
```

```text
-- par prix décroissant, puis nom : ["Moulin électrique", "Moulin manuel", "Filtre inox", "Tasse", "Éthiopie 250 g", "Brésil 250 g", "Filtre papier"]
```

À 8,90 €, « Tasse » passe avant « Éthiopie ». Ce n'est pas l'ordre
alphabétique d'un lecteur.

## Trier des noms

```text
-- par nom, ordre des octets : ["Brésil 250 g", "Filtre inox", "Filtre papier", "Moulin manuel", "Moulin électrique", "Tasse", "Éthiopie 250 g"]
-- par nom, accents ramenés : ["Brésil 250 g", "Éthiopie 250 g", "Filtre inox", "Filtre papier", "Moulin électrique", "Moulin manuel", "Tasse"]
```

Comparer deux `str` compare leurs **octets** UTF-8. « É » s'écrit `C3 89`,
après toutes les lettres sans accent (`41` à `7A`) : « Éthiopie » se range
après « Tasse », et « Moulin électrique » après « Moulin manuel ». Comme en
Go, et comme `String.compareTo` en Java.

La seconde ligne passe les noms en minuscules et ramène les « é » à « e » :

```rust
    lignes.sort_by_cached_key(|l| l.nom.to_lowercase().replace(['É', 'é'], "e"));
```

`sort_by_cached_key` calcule la clé **une fois par élément**. `sort_by_key`
la recalculerait à chaque comparaison, soit une allocation de chaîne
plusieurs fois par élément.

> [!NOTE]
> Ramener les accents à la main ne suffit pas pour une vraie application :
> l'ordre alphabétique dépend de la langue (« ch » en tchèque, « ä » en
> suédois). La bibliothèque standard ne le gère pas ; la crate `icu_collator`
> le fait, selon les règles Unicode de chaque langue.
