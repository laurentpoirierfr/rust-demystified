---
title: "IV.2.1 Les chemins et la migration"
weight: 1
---

# IV.2.1 Les chemins et la migration

## Des chemins qui se comprennent

En édition 2015, un chemin dans `use` part de la **racine de la crate**,
mais un chemin dans le code part du **module courant**. Les dépendances
doivent être déclarées par `extern crate serde;` à la racine, et
`::serde::…` ne fonctionne qu'à certains endroits. C'était la première
source de confusion des débutants.

L'édition 2018 unifie : un chemin commence par le nom d'une crate externe
(`serde::`), par `crate::` (la racine de la crate courante), `self::` ou
`super::`. `extern crate` n'est plus nécessaire : Cargo passe les
dépendances au compilateur, qui les connaît
([`temoins/chemins.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/evolution/temoins/chemins.rs)).
Sortie du script [`demo.sh`](demo.sh) : [`resultats.txt`](resultats.txt).

```text
== 1. les chemins et la migration
-- rustc +stable --edition 2015 temoins/chemins.rs
-- ./prog
Moulin à café
-- rustc +stable --edition 2018 temoins/chemins.rs
error[E0432]: unresolved import `catalogue`
  --> temoins/chemins.rs:10:9
   |
10 |     use catalogue::Produit;
   |         ^^^^^^^^^
   |
   = note: `use` statements changed in Rust 2018; read more at <https://doc.rust-lang.org/edition-guide/rust-2018/module-system/path-clarity.html>
help: a similar path exists
   |
10 |     use crate::catalogue::Produit;
   |         +++++++
```

Le même compilateur accepte le fichier en 2015 et le refuse en 2018, avec la
correction. C'est le cas typique d'un changement d'édition : la nouvelle
règle casserait du code existant, donc elle n'existe que pour qui la choisit.

## `cargo fix --edition`

Une crate de 2015 avec quatre usages devenus impossibles : un chemin depuis
la racine, un paramètre de trait sans nom, `try!`, et une variable appelée
`async`
([`temoins/migration.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/evolution/temoins/migration.rs)).
En 2015, le compilateur les accepte et prévient :

```text
-- cargo run (édition 2015)
warning: anonymous parameters are deprecated and will be removed in the next edition
  --> src/main.rs:20:25
   |
20 |     fn appliquer(&self, u32) -> u32;
   |                         ^^^ help: try naming the parameter or explicitly ignoring it: `_: u32`
   |
   = warning: this is accepted in the current edition (Rust 2015) but is a hard error in Rust 2018!
…
Moulin à café : 3490 → 2792
Ok(3)
```

`cargo fix --edition` applique toutes les corrections des lints de
compatibilité de l'édition suivante :

```text
-- cargo fix --edition
--- avant
+++ après
…
 mod stock {
-    use catalogue::Produit;
+    use crate::catalogue::Produit;
…
 trait Remise {
-    fn appliquer(&self, u32) -> u32;
+    fn appliquer(&self, _: u32) -> u32;
 }
…
 fn quantite(saisie: &str) -> Result<u32, ParseIntError> {
-    let async = try!(saisie.parse::<u32>());
-    Ok(async)
+    let r#async = r#try!(saisie.parse::<u32>());
+    Ok(r#async)
 }
```

La migration est **mécanique et sûre** : le code obtenu fait exactement la
même chose, en 2015 comme en 2018. `async` devient l'identifiant brut
`r#async`, pas un autre nom : l'outil ne devine pas, il préserve. Reste à
changer `edition = "2018"` dans `Cargo.toml` :

```text
-- cargo run (édition 2018)
warning: use of deprecated macro `r#try`: use the `?` operator instead
…
warning: trait objects without an explicit `dyn` are deprecated
  --> src/main.rs:38:21
   |
38 |     let remise: Box<Remise> = Box::new(Soldes);
   |                     ^^^^^^
   |
   = warning: this is accepted in the current edition (Rust 2018) but is a hard error in Rust 2021!
…
Moulin à café : 3490 → 2792
Ok(3)
```

La crate compile en 2018 et fait la même chose. Les avertissements restants
relèvent du style (`?` plutôt que `r#try!`), que l'on corrige quand on veut,
ou annoncent l'édition suivante : `Box<Remise>` devra s'écrire
`Box<dyn Remise>` en 2021 (chapitre IV.3). Une migration se fait donc par
étapes : `cargo fix --edition`, changer l'édition, compiler, tester, puis
nettoyer.
