---
title: "V.1.3 La relecture"
weight: 3
---

# V.1.3 La relecture

## Ce que signale clippy

Un programme de cinquante lignes, qui compile et fonctionne, écrit avec des
habitudes venues d'autres langages
([`demonstrations/anti_motifs.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/idiomatique/demonstrations/anti_motifs.rs)).
Sortie du script [`demo.sh`](../types/demo.sh) :
[`resultats.txt`](resultats.txt).

```text
== 3. la relecture
-- cargo run --features demonstrations --example anti_motifs
8590 Moulin true ["CAF-0042"]
-- cargo clippy --features demonstrations --example anti_motifs
   anti_motifs.rs:13:5    needless_return          unneeded `return` statement
   anti_motifs.rs:7:16    ptr_arg                  writing `&Vec` instead of `&[_]` involves a new object where a slice will do
   anti_motifs.rs:10:14   needless_range_loop      the loop variable `i` is only used to index `prix`
   anti_motifs.rs:18:5    useless_format           useless use of `format!`
   anti_motifs.rs:23:5    needless_bool            this if-then-else expression returns a bool literal
   anti_motifs.rs:23:8    bool_comparison          equality checks against true are unnecessary
   anti_motifs.rs:23:27   len_zero                 length comparison to zero
   anti_motifs.rs:33:33   map_clone                you are using an explicit closure for cloning elements
   anti_motifs.rs:35:32   clone_on_copy            using `clone` on type `u32` which implements the `Copy` trait
   9 avertissement(s)
```

Neuf avertissements, chacun avec le nom de son lint (sa page de
documentation explique le pourquoi et le correctif). Combien `clippy`
en connaît-il ?

```text
-- clippy-driver -W help : lints par niveau par défaut
   832 lints : 67 deny, 428 warn, 337 allow
```

Ils sont rangés en groupes : `correctness` (du code faux, refusé par
défaut : les 67 `deny`), `suspicious`, `style`, `complexity`, `perf`
(avertissements) ; `pedantic`, `restriction`, `nursery` et `cargo`, à
activer soi-même (les 337 `allow`).

`-W clippy::pedantic` ajoute, sur le même programme, 3 avertissements, et
signale aussi la bibliothèque du chapitre, que l'on croyait idiomatique :

```text
-- cargo clippy … -- -W clippy::pedantic
   etats.rs:20:12         must_use_candidate       this method could have a `#[must_use]` attribute
   etats.rs:35:5          return_self_not_must_use missing `#[must_use]` attribute on a method returning `Self`
…
   types.rs:27:27         cast_lossless            casts from `u32` to `u64` can be expressed infallibly using `From`
…
   anti_motifs.rs:18:5    uninlined_format_args    variables can be used directly in the `format!` string
   anti_motifs.rs:23:25   nonminimal_bool          this boolean expression can be simplified
…
   30 avertissement(s)
```

Le groupe `pedantic` est exigeant, et il a raison sur `cast_lossless` :
`u64::from(q.0)` dit qu'une conversion ne perd rien, ce que `as u64` ne
garantit pas. Pour `must_use`, c'est un choix d'équipe. On l'active pour une
bibliothèque publiée, et on désactive lint par lint ce que l'équipe ne veut
pas, dans `Cargo.toml` (`[lints.clippy]`), plutôt que de l'ignorer en bloc.

## Ce que corrige `clippy --fix`

```text
-- cargo clippy --fix && cargo fmt
--- avant
+++ après
…
-    return somme;
+    somme
…
-    if payee == true && !(lignes.len() == 0) {
-        true
-    } else {
-        false
-    }
+    payee && !(lignes.is_empty())
…
-        .filter(|(_, n)| **n < seuil.clone())
+        .filter(|(_, n)| **n < seuil)
         .map(|(r, _)| r)
-        .map(|r| r.clone())
+        .cloned()
…
-- cargo clippy (après --fix)
   main.rs:7:16           ptr_arg                  writing `&Vec` instead of `&[_]` involves a new object where a slice will do
   main.rs:10:14          needless_range_loop      the loop variable `i` is only used to index `prix`
   2 avertissement(s)
-- cargo run
8590 Moulin true ["CAF-0042"]
```

Sept corrections sur neuf, et le programme donne le même résultat. Les deux
restantes changent une signature ou la forme d'une boucle : `clippy` les
signale mais laisse la décision. Corrigées à la main :

```rust
fn total(prix: &[u64]) -> u64 {
    prix.iter().sum()
}
```

Ce que `clippy` **ne voit pas** : `etiquette(nom: &String)` n'est pas
signalé, alors qu'un `&str` accepterait aussi une chaîne littérale. Un lint
manque parfois un cas, parce qu'il préfère se taire plutôt que d'être faux.
Et aucun lint ne dit qu'un `u64` devrait être un `Centimes`, ni qu'un état
devrait être un type : c'est le travail de la relecture.

## Une grille de relecture

| Question | Idiomatique | Signal d'alerte |
|---|---|---|
| Les valeurs ont-elles un sens ? | nouveaux types (`Centimes`, `Reference`) | des `u64` et `String` partout |
| Les règles sont-elles dans les types ? | `TryFrom` à l'entrée, état dans le type | des `assert!` et `if !valide` répétés |
| Les paramètres empruntent-ils au plus large ? | `&str`, `&[T]`, `impl AsRef<Path>` | `&String`, `&Vec<T>` |
| Les erreurs sont-elles typées ? | `Result<T, E>` et `?` (chapitre II.7) | `unwrap()` hors des tests et de `main` |
| Les `clone()` sont-ils voulus ? | un emprunt, ou un `Rc` assumé | un `clone()` pour faire taire le compilateur |
| Les boucles disent-elles ce qu'elles font ? | `iter().filter().map().sum()` | `for i in 0..v.len()` |
| La mutabilité partagée est-elle nécessaire ? | une valeur possédée, un message | `Rc<RefCell<…>>` pour contourner un emprunt |
| Le code passe-t-il les outils ? | `cargo fmt`, `cargo clippy -D warnings` en CI | des `#[allow]` sans commentaire |

Trois de ces lignes (emprunt au plus large, boucles, `clone` sur un `Copy`)
sont vérifiées par `clippy`. Les autres demandent un regard humain, et
d'abord celui de l'auteur.

## Ce qu'il faut retenir du chapitre

- **Mettre les règles dans les types** : ce que le type garantit n'a plus à
  être vérifié, ni testé, ni documenté.
- **Un nouveau type** donne un sens à une valeur sans coût : 8 octets pour
  `Centimes`, comme un `u64`, et `prix + quantite` refusé.
- **Analyser à l'entrée** (`TryFrom`), une fois, plutôt que vérifier
  partout : toute `Reference` du programme est valide.
- **L'état dans le type** : `Commande<Panier>` n'a pas de méthode
  `expedier`, et le compilateur indique où elle se trouve.
- **Le constructeur** remplace les paramètres nommés et les valeurs par
  défaut, et valide à la fin.
- **clippy** trouve 9 anti-motifs sur 50 lignes et en corrige 7 ; le groupe
  `pedantic` est un choix d'équipe, à régler lint par lint dans
  `[lints.clippy]`.
