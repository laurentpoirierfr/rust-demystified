---
title: "II.11.3 String, &str et UTF-8"
weight: 3
---

# II.11.3 `String`, `&str` et UTF-8

## Deux types de chaînes

- **`String`** possède son texte : un tampon sur le tas, qui peut grandir.
  Trois mots : pointeur, longueur, capacité. C'est le `Vec<u8>` des chaînes.
- **`&str`** emprunte une tranche de texte qui vit ailleurs : dans une
  `String`, ou dans le binaire pour un littéral (`"Moulin"` est un
  `&'static str`). Deux mots : pointeur et longueur.

Les deux garantissent un contenu **UTF-8 valide**. Sortie du script
[`demo.sh`](../catalogue/demo.sh) : [`resultats.txt`](resultats.txt).

```text
== 3. String, &str et UTF-8
-- cargo run --release --bin chaines
-- « Théière en fonte »
   len() = 18 octets, chars().count() = 16 caractères
   octets : [84, 104, 195, 169, 105, 195]
   caractères : ['T', 'h', 'é', 'i', 'è']
   tailles : &str 16 octets, String 24 octets
```

`len()` compte les **octets** : « é » et « è » en prennent deux chacun.
Compter les caractères demande de parcourir le texte (`chars().count()`).

## L'indexation refusée

Puisqu'un caractère peut faire de un à quatre octets, « le caractère
numéro 3 » ne se trouve pas sans parcourir le texte depuis le début. Plutôt
que de cacher ce parcours derrière `nom[3]`, ou de rendre un octet qui
serait un demi-caractère, Rust refuse l'indexation par entier :

```text
-- rustc --edition 2024 refus/index_chaine.rs
error[E0277]: the type `str` cannot be indexed by `{integer}`
   --> refus/index_chaine.rs:4:24
    |
  4 |     let initiale = nom[0];
    |                        ^ string indices are ranges of `usize`
    |
    = help: the trait `SliceIndex<str>` is not implemented for `{integer}`
    = note: you can use `.chars().nth()` or `.bytes().nth()`
```

Le compilateur propose les deux sens possibles : `chars().nth(0)`, le
premier caractère, ou `bytes().nth(0)`, le premier octet. À chacun de dire
lequel il veut. Java (`charAt`) rend une unité UTF-16, qui n'est pas un
caractère au-delà du plan de base (un émoji en prend deux) ; Go (`s[0]`)
rend un octet.

## Les tranches

Une tranche par **intervalle d'octets** reste permise, car elle est en temps
constant : `&nom[0..4]`. Mais elle doit tomber sur une frontière de
caractère.

```text
-- tranches
   &nom[0..2] = "Th"
   &nom[0..4] = "Thé"
   nom.get(0..3) = None
   premier mot : Some("Théière")
```

```text
-- tranche coupée au milieu d'un caractère

thread 'main' (…) panicked at collections/src/bin/chaines.rs:90:17:
end byte index 3 is not a char boundary; it is inside 'é' (bytes 2..4 of string)
```

`&nom[0..3]` couperait le « é » en deux : le programme s'arrête net
(chapitre II.7), plutôt que de produire une chaîne invalide. `get(0..3)`
rend `None` au lieu de s'arrêter. Le plus sûr reste de ne pas calculer de
positions à la main : `split_whitespace`, `find`, `char_indices` rendent des
positions qui tombent toujours juste.

## `&str` en paramètre

Une fonction qui lit un texte sans le garder prend un `&str`. Elle accepte
alors une `String` (par `&nom`, converti automatiquement), un littéral, ou
une tranche, sans copie. Une fonction qui prend une `String` force
l'appelant à en céder une, ou à en fabriquer une :

```rust
fn est_un_moulin(nom: &str) -> bool {
    nom.get(..6)
        .is_some_and(|debut| debut.eq_ignore_ascii_case("moulin"))
}
```

`est_un_moulin_string` a le même corps, avec `nom: String`. Un allocateur
compteur, comme au [chapitre II.5](../../durees-de-vie/), compte les
allocations de 1 000 appels :

```text
-- 1000 appels
   est_un_moulin(&String)                       0 allocations
   est_un_moulin("littéral")                    0 allocations
   est_un_moulin_string(n.clone())              1000 allocations
   est_un_moulin_string("littéral".to_string()) 1000 allocations
```

La règle : **`&str` en paramètre, `String` dans les structures** qui
possèdent leurs données, et en retour quand la fonction fabrique un texte
nouveau.

## Ce qu'il faut retenir du chapitre

- **`HashMap` pour chercher, `BTreeMap` pour parcourir dans l'ordre**. Ici,
  sur un million de produits : 67 ns contre 300 ns, et 2,9 ms pour un
  parcours de `Vec`.
- **L'API `entry`** lit ou insère en une seule recherche.
- **L'ordre d'une `HashMap` change à chaque exécution** : SipHash est
  initialisé au hasard, contre les clés choisies par un attaquant. FNV est
  presque deux fois plus rapide, sans cette protection.
- **Des clés empruntées figent la collection d'origine** (E0502).
- **Les tris sont stables** ; `then_with` et `Reverse` combinent les
  critères ; `sort_by_cached_key` pour une clé coûteuse.
- **Les chaînes se comparent octet par octet** : « Éthiopie » après
  « Tasse ».
- **`String` possède, `&str` emprunte, les deux sont en UTF-8.** `len()`
  compte les octets ; `nom[0]` est refusé (E0277) ; une tranche coupée dans
  un caractère arrête le programme.
- **`&str` en paramètre** : 0 allocation, contre une par appel avec
  `String`.
