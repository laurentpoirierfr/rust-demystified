---
title: "II.17.3 Miri"
weight: 3
---

# II.17.3 Miri

## Quatre défauts qui semblent marcher

Le programme
[`src/bin/defauts.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/ffi/src/bin/defauts.rs)
contient quatre erreurs dans des blocs `unsafe`. Toutes compilent, sans
avertissement.

```rust
fn pointeur_perime() {
    let mut stock = vec![3490_u32, 790, 2450];
    let premier = stock.as_ptr();
    stock.push(20); // peut déplacer le tableau : `premier` pointe dans le vide
    let lu = unsafe { *premier };
    println!("   lu {lu} par un pointeur pris avant push");
}
```

```rust
fn hors_bornes() {
    let stock = [3490_u32, 790, 2450];
    let lu = unsafe { *stock.as_ptr().add(3) };
    println!("   lu {lu} à la position 3 d'un tableau de 3");
}
```

```rust
fn deux_mut() {
    let mut stock = 1_i32;
    let p = &mut stock as *mut i32;
    let a = unsafe { &mut *p };
    let b = unsafe { &mut *p }; // deux &mut vers la même valeur
    *a -= 1;
    *b -= 1;
    println!("   stock {stock} après deux ventes par deux &mut");
}
```

La quatrième, `sans_verification`, lit `stock.get_unchecked(3)`. Le
script lance chacune en release, en debug, puis sous **Miri** :
`cargo +nightly miri run`. Miri exécute le programme instruction par
instruction dans un interpréteur qui suit chaque allocation, chaque
pointeur et chaque emprunt, et s'arrête au premier comportement indéfini.
Il s'installe avec `rustup +nightly component add miri`. Sortie du script
[`demo.sh`](../appeler-c/demo.sh) : [`resultats.txt`](resultats.txt).

## Le pointeur périmé

```text
-- defauts pointeur
   release : lu 3490 par un pointeur pris avant push
   debug   : lu 3490 par un pointeur pris avant push
   Miri    :
error: Undefined Behavior: memory access failed: allocN has been freed, so this pointer is dangling
 --> ffi/src/bin/defauts.rs:9:23
  |
9 |     let lu = unsafe { *premier };
  |                       ^^^^^^^^ Undefined Behavior occurred here
…
help: allocN was allocated here:
 --> ffi/src/bin/defauts.rs:6:21
…
help: allocN was deallocated here:
 --> ffi/src/bin/defauts.rs:8:5
  |
8 |     stock.push(20); // peut déplacer le tableau : `premier` pointe dans le vide
  |     ^^^^^^^^^^^^^^
```

En release et en debug, le programme lit 3490, la bonne valeur : la mémoire
libérée n'a pas encore été réutilisée. C'est le pire cas, un défaut
invisible en test, qui lira autre chose le jour où l'allocateur réutilisera
cette mémoire. Miri dit où la mémoire a été allouée, où elle a été libérée
(par le `push`, qui a agrandi le tableau), et où elle est lue. C'est le
défaut que le contrôle d'emprunt interdit sans `unsafe` (chapitre II.4) :
`stock.push` pendant que `premier` emprunte `stock`.

## La lecture hors bornes

```text
-- defauts bornes
   release : lu 0 à la position 3 d'un tableau de 3
   debug   : lu 0 à la position 3 d'un tableau de 3
   Miri    :
error: Undefined Behavior: memory access failed: attempting to access 4 bytes, but got allocN+0xc which is at or beyond the end of the allocation of size 12 bytes
  --> ffi/src/bin/defauts.rs:15:23
   |
15 |     let lu = unsafe { *stock.as_ptr().add(3) };
   |                       ^^^^^^^^^^^^^^^^^^^^^^ Undefined Behavior occurred here
```

Le programme lit 0 : ce qui se trouvait sur la pile après le tableau.

## Deux `&mut` vers la même valeur

```text
-- defauts alias
   release : stock -1 après deux ventes par deux &mut
   debug   : stock -1 après deux ventes par deux &mut
   Miri    :
error: Undefined Behavior: attempting a read access using <N> at allocN[0x0], but that tag does not exist in the borrow stack for this location
  --> ffi/src/bin/defauts.rs:30:5
   |
30 |     *a -= 1;
   |     ^^^^^^^ this error occurs as part of an access at allocN[0x0..0x4]
   |
   = help: this indicates a potential bug in the program: it performed an invalid operation, but the Stacked Borrows rules it violated are still experimental
…
help: <N> was later invalidated at offsets [0x0..0x4] by a Unique retag
  --> ffi/src/bin/defauts.rs:29:22
```

Le résultat est juste, −1, et pourtant le programme est faux. Un `&mut`
promet au compilateur qu'il est le seul accès à la valeur ; l'optimiseur
s'en sert, par exemple pour garder la valeur dans un registre. Deux `&mut`
vers la même valeur rompent la promesse : ici sans conséquence visible,
ailleurs avec un résultat faux après une modification sans rapport. Miri
applique les règles d'alias du modèle *Stacked Borrows*, encore
expérimental : la création de `b` a invalidé `a`.

## Quand l'optimiseur s'en sert

```text
-- defauts sans-verification
   release : usage : defauts pointeur | bornes | alias | sans-verification
   debug   : thread 'main' (…) panicked at ffi/src/bin/defauts.rs:21:30:
   debug   : unsafe precondition(s) violated: slice::get_unchecked requires that the index is within the slice
   Miri    :
thread 'main' (…) panicked at ffi/src/bin/defauts.rs:21:30:
unsafe precondition(s) violated: slice::get_unchecked requires that the index is within the slice
```

En release, le programme lancé avec l'argument `sans-verification` affiche
le message d'usage, celui des arguments inconnus. Le comportement indéfini
n'a pas seulement lu une mauvaise valeur : il a fait disparaître toute une
branche. L'optimiseur a constaté que `get_unchecked(3)` sur un tableau de
3 est toujours indéfini ; il en a déduit que cette branche du `match` ne
pouvait jamais être prise, et l'a supprimée. Un comportement indéfini n'est
pas « une valeur fausse » : c'est un programme dont le compilateur n'a plus
à respecter le sens.

En debug, la bibliothèque standard vérifie la précondition de
`get_unchecked` et arrête le programme ; Miri, qui exécute la version de
debug, fait de même. Ces vérifications ne couvrent que certaines fonctions,
et disparaissent en release.

| Défaut | Release | Debug | Miri |
|---|---|---|---|
| pointeur périmé | lit 3490 | lit 3490 | détecté |
| hors bornes | lit 0 | lit 0 | détecté |
| deux `&mut` | −1 | −1 | détecté |
| `get_unchecked` hors bornes | branche supprimée | arrêt | arrêt |

## Ce que Miri ne fait pas

```text
-- cargo +nightly miri test --lib
test sur::tests::separer_puis_modifier ... ok
test sur::tests::sommes_identiques ... ok
test tests::le_c_et_le_rust_concordent ... error: unsupported operation: can't call foreign function `taxes_total_tva` on OS `linux`
  --> ffi/src/lib.rs:64:14
   = help: this means the program tried to do something Miri does not support; it does not indicate a bug in the program
```

- `separer_mut` et `get_unchecked` passent : les tests ne leur donnent que
  des positions valides.
- Miri **ne peut pas exécuter de C** : il interprète le langage
  intermédiaire de Rust, et le C n'en a pas. Pour le C, les outils sont
  ceux du C : les *sanitizers* de GCC et Clang (`-fsanitize=address`),
  Valgrind.
- Miri ne trouve que les défauts **exécutés** : il vérifie un chemin, pas
  tous. Et il est lent, de l'ordre de cent fois plus que le programme
  compilé : on le lance sur les tests qui touchent au code `unsafe`, pas sur
  toute l'application.

## Ce qu'il faut retenir du chapitre

- **`unsafe` autorise cinq opérations**, dont déréférencer un pointeur brut
  et appeler une fonction C ; le reste reste vérifié (E0133).
- **Les déclarations C sont des promesses** que le compilateur ne vérifie
  pas : `unsafe extern` depuis l'édition 2024, `#[repr(C)]`, `bindgen`.
- **Envelopper chaque appel dans une API sûre** : conversions (`CString`,
  `CStr`), codes d'erreur typés, mémoire C rendue au C, un commentaire
  `SAFETY` par bloc.
- **Un appel C n'est pas intégré** : 8,2 ms pour un appel sur 10 millions
  de montants, 22,7 ms pour un appel par montant.
- **`get_unchecked` gagne 5 %** ici : rarement une raison suffisante.
- **Un comportement indéfini peut sembler marcher** : trois défauts sur
  quatre donnent un résultat plausible, le quatrième supprime une branche.
  **Miri les a tous trouvés.** Il ne voit ni le C, ni les chemins non
  exécutés.
