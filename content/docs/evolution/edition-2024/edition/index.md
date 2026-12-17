---
title: "IV.4.1 unsafe là où il faut, et la portée des temporaires"
weight: 1
---

# IV.4.1 `unsafe` là où il faut, et la portée des temporaires

## Trois `unsafe` cachés

Le chapitre II.17 a montré qu'`unsafe` marque les endroits où le programmeur
garantit ce que le compilateur ne peut pas vérifier. Trois de ces endroits
échappaient au mot-clé
([`temoins/externe.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/evolution/temoins/externe.rs)) :

- un bloc `extern "C"` **affirme** la signature d'une fonction C ; si elle
  est fausse, tout appel est un comportement indéfini, mais seul l'appel
  était marqué `unsafe` ;
- `#[no_mangle]` exporte un symbole sous son nom brut, qui peut en écraser
  un autre au moment de l'édition des liens ;
- `std::env::set_var` modifie l'environnement du processus, que la
  bibliothèque C peut lire en même temps depuis un autre thread : sur Linux,
  c'est une course de données dans `getenv`.

Sortie du script [`demo.sh`](demo.sh) : [`resultats.txt`](resultats.txt).

```text
== 1. unsafe là où il faut, et la portée des temporaires
-- rustc +stable --edition 2021 temoins/externe.rs
-- ./prog
écart 150 ; devise EUR ; total 3690
-- rustc +stable --edition 2024 temoins/externe.rs
error: extern blocks must be unsafe
 --> temoins/externe.rs:2:1
…
error: unsafe attribute used without unsafe
 --> temoins/externe.rs:6:3
…
error[E0133]: call to unsafe function `set_var` is unsafe and requires unsafe block
  --> temoins/externe.rs:12:5
```

`set_var` est un cas rare : une fonction de la bibliothèque standard
**devenue** `unsafe`, parce qu'on a compris qu'elle ne pouvait pas être sûre.
La promesse de stabilité interdit de casser l'appel en 2015, 2018 ou 2021 ;
l'édition 2024 le peut.

## La migration

```text
-- cargo fix --edition
--- avant
+++ après
@@ -1,15 +1,16 @@
 // Une fonction C, une variable d'environnement, un symbole exporté.
-extern "C" {
+unsafe extern "C" {
     fn abs(x: i32) -> i32;
 }
 
-#[no_mangle]
+#[unsafe(no_mangle)]
 pub extern "C" fn total_centimes(a: u32, b: u32) -> u32 {
     a + b
 }
 
 fn main() {
-    std::env::set_var("BOUTIQUE_DEVISE", "EUR");
+    // FIXME: Audit that the environment access only happens in single-threaded code.
+    unsafe { std::env::set_var("BOUTIQUE_DEVISE", "EUR") };
```

L'outil écrit les `unsafe`, et laisse un **FIXME** : il ne peut pas savoir si
le programme a déjà des threads quand il modifie l'environnement. C'est à
l'équipe de vérifier, et c'est tout l'intérêt : l'endroit à auditer est
maintenant visible, et `grep unsafe` le trouve. La réponse ici : lire la
configuration au démarrage et la passer aux fonctions, plutôt que de modifier
l'environnement.

## Un verrou tenu dans le `else`

Le stock est dans un `Mutex`. On le lit dans un `if let`, et, s'il est vide,
on réapprovisionne dans le `else`
([`temoins/verrou.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/evolution/temoins/verrou.rs)) :

```rust
    if let Some(n) = *stock.lock().unwrap() {
        println!("{} en stock", n);
    } else {
        // Réapprovisionner : il faut reprendre le verrou.
        match stock.try_lock() {
```

`stock.lock()` crée une **valeur temporaire**, le `MutexGuard`, qui tient le
verrou jusqu'à sa destruction. Jusqu'en 2021, les temporaires de la
condition d'un `if let` vivaient jusqu'à la fin de **tout** l'`if`, `else`
compris :

```text
-- rustc +stable --edition 2021 temoins/verrou.rs
-- ./prog
verrou encore tenu : un lock() ici bloquerait pour toujours
fin de la commande
-- rustc +stable --edition 2024 temoins/verrou.rs
-- ./prog
réapprovisionné : verrou obtenu
fin de la commande
```

En 2021, le `else` s'exécute pendant que le verrou est tenu : avec `lock()`
au lieu de `try_lock()`, le thread s'attendrait lui-même, pour toujours.
C'était l'un des interblocages les plus fréquents en Rust, et des plus
difficiles à voir à la lecture. En 2024, le temporaire est détruit avant le
`else`. Une règle voisine raccourcit la vie des temporaires de l'expression
finale d'un bloc ; sans l'instruction `println!` finale, ce programme est
d'ailleurs refusé en 2021 (E0597) pour cette raison.

Le changement touche l'ordre des destructions, donc le sens de programmes
existants : il ne pouvait venir qu'avec une édition.
