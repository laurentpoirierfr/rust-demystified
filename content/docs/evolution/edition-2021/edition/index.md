---
title: "IV.3.1 L'édition 2021"
weight: 1
---

# IV.3.1 L'édition 2021

## Un tableau itéré par valeur

En 2015 et 2018, un tableau n'implémentait pas `IntoIterator` par valeur :
`tableau.into_iter()` passait, par déréférencement automatique, par la
tranche, et donnait des **références**. Rust 1.53 a ajouté l'implémentation
par valeur ; mais l'utiliser pour `.into_iter()` aurait changé le type
d'éléments de code existant, sans erreur. D'où une règle propre à
l'édition
([`temoins/tableau.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/evolution/temoins/tableau.rs)).
Sortie du script [`demo.sh`](demo.sh) : [`resultats.txt`](resultats.txt).

```text
== 1. l'édition 2021
-- rustc +stable --edition 2018 temoins/tableau.rs
warning: this method call resolves to `<&[T; N] as IntoIterator>::into_iter` (due to backwards compatibility), but will resolve to `<[T; N] as IntoIterator>::into_iter` in Rust 2021
…
-- ./prog
[3490, 200, 4900] : alloc::vec::Vec<&i32>
-- rustc +stable --edition 2021 temoins/tableau.rs
-- ./prog
[3490, 200, 4900] : alloc::vec::Vec<i32>
```

Le même code, deux types. C'est le seul genre de changement qu'une édition
s'autorise : un sens différent, annoncé par un avertissement dans l'édition
précédente (« this changes meaning in Rust 2021 »), et corrigé par l'outil
de migration.

## Des closures qui capturent des champs

Avant 2021, une closure qui utilise `c.lignes` capture **toute** la variable
`c`. Ici, la closure emprunte `c` mutablement ; lire `c.client` pendant ce
temps est refusé
([`temoins/capture.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/evolution/temoins/capture.rs)) :

```text
-- rustc +stable --edition 2018 temoins/capture.rs
error[E0502]: cannot borrow `c.client` as immutable because it is also borrowed as mutable
  --> temoins/capture.rs:10:15
   |
 9 |     let mut ajouter = |prix| c.lignes.push(prix);
   |                       ------ -------- first borrow occurs due to use of `c` in closure
   |                       |
   |                       mutable borrow occurs here
10 |     let nom = &c.client;
   |               ^^^^^^^^^ immutable borrow occurs here
…
-- rustc +stable --edition 2021 temoins/capture.rs
-- ./prog
c-17 : [3490, 200, 4900]
```

En 2021, la closure capture le **chemin** qu'elle utilise, `c.lignes`, et
rien d'autre : les deux emprunts portent sur des champs différents, comme
sans closure (chapitre II.4). Cela accepte plus de programmes, mais peut
changer le **moment** où une valeur capturée par `move` est détruite : c'est
pour cela que le changement est lié à l'édition. Quand l'ordre de
destruction compte, `cargo fix` ajoute un `let _ = &c;` qui force l'ancienne
capture.

## Des avertissements devenus erreurs, et la migration

Deux formes annoncées comme dépréciées deviennent des erreurs en 2021 : les
objets traits sans `dyn` (IV.2.1), et les motifs d'intervalle `0...9`,
remplacés par `0..=9`. Une crate de 2018 qui les utilise
([`temoins/migration2018.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/evolution/temoins/migration2018.rs)) :

```text
-- cargo run (édition 2018)
warning: `...` range patterns are deprecated
  --> src/main.rs:16:10
   |
16 |         0...9 => "détail",
   |          ^^^ help: use `..=` for an inclusive range
   |
   = warning: this is accepted in the current edition (Rust 2018) but is a hard error in Rust 2021!
…
[2792, 160, 3920] ; détail ; gros
-- cargo fix --edition
--- avant
+++ après
…
-        0...9 => "détail",
+        0..=9 => "détail",
…
-    let remise: Box<Remise> = Box::new(Soldes);
+    let remise: Box<dyn Remise> = Box::new(Soldes);
     let prix = [3490, 200, 4900];
-    let remises: Vec<u32> = prix.into_iter().map(|p| remise.appliquer(*p)).collect();
+    let remises: Vec<u32> = prix.iter().map(|p| remise.appliquer(*p)).collect();
…
-- cargo run (édition 2021)
[2792, 160, 3920] ; détail ; gros
```

`cargo fix` remplace `into_iter()` par `iter()` : il **préserve** le sens de
2018 (des références), plutôt que d'adopter celui de 2021. En édition 2021,
la crate compile sans un avertissement et produit la même sortie.

Le reste de l'édition 2021 : `TryFrom`, `TryInto` et `FromIterator` dans le
prélude ; `panic!` qui exige toujours une chaîne de format ; des préfixes
réservés devant les littéraux (`f"…"`, pour un usage futur) ; et le résolveur
de fonctionnalités de Cargo en version 2, qui n'unifie plus les
fonctionnalités des dépendances de compilation et de celles du programme.
