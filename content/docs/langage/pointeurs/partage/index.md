---
title: "II.12.2 Rc et RefCell : partager et modifier"
weight: 2
---

# II.12.2 `Rc` et `RefCell` : partager et modifier

## Un produit dans deux catégories

Le moulin est rangé dans « Café » et dans « Cadeaux ». Aucune des deux
catégories n'en est la seule propriétaire : il doit vivre tant que l'une le
contient. `Rc<T>` (*reference counted*) compte ses propriétaires, et libère
la valeur quand le dernier disparaît. `Rc::clone` ne copie pas la valeur :
il incrémente le compteur
([`src/bin/partage.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/pointeurs/src/bin/partage.rs)).

Un `Rc` ne donne qu'un accès **partagé**, donc en lecture seule : deux
propriétaires qui modifieraient la même valeur, c'est exactement ce que
les règles d'emprunt interdisent. Sortie du script
[`demo.sh`](../boite/demo.sh) : [`resultats.txt`](resultats.txt).

```text
-- rustc --edition 2024 refus/rc_mutable.rs
error[E0594]: cannot assign to data in an `Rc`
  --> refus/rc_mutable.rs:11:5
   |
11 |     moulin.stock -= 1;
   |     ^^^^^^^^^^^^^^^^^ cannot assign
   |
   = help: trait `DerefMut` is required to modify through a dereference, but it is not implemented for `Rc<Produit>`
```

## `RefCell` : l'emprunt vérifié à l'exécution

`RefCell<T>` déplace la vérification des emprunts de la compilation à
l'exécution. `borrow()` rend un emprunt en lecture, `borrow_mut()` un
emprunt en écriture ; `RefCell` compte les emprunts en cours, et applique la
même règle que le compilateur : plusieurs lecteurs, ou un seul rédacteur.
C'est la **mutabilité intérieure**.

```text
== 2. Rc et RefCell : partager et modifier
-- cargo run --release --bin partage
-- Moulin : Rc::strong_count = 3
   tailles : Produit 32 octets, RefCell<Produit> 40 octets, Rc<…> 8 octets
-- vendu depuis « Café » ; vu depuis « Cadeaux » : Produit { nom: "Moulin", stock: 2 }
-- après drop(cafe) : strong_count = 2
```

- Trois propriétaires : la variable `moulin` et les deux catégories.
- Le stock est modifié par « Café », et le changement se voit depuis
  « Cadeaux » : c'est la même valeur.
- `RefCell` ajoute 8 octets, le compteur d'emprunts. `Rc` est un pointeur
  de 8 octets ; sur le tas, il ajoute deux compteurs (forts et faibles)
  devant la valeur.

Ce que le compilateur aurait refusé, `RefCell` le refuse à l'exécution :

```rust
    // Deux emprunts mutables en même temps : accepté par le compilateur,
    // refusé à l'exécution.
    println!("-- try_borrow_mut pendant un borrow_mut :");
    let garde = moulin.borrow_mut();
    println!("   {:?}", cadeaux[0].try_borrow_mut().map(|_| ()));
    drop(garde);
    println!("-- borrow_mut pendant un borrow :");
    let lecture = moulin.borrow();
    cadeaux[0].borrow_mut().stock -= 1;
    println!("   jamais affiché : {}", lecture.stock);
```

```text
-- try_borrow_mut pendant un borrow_mut :
   Err(BorrowMutError)
-- borrow_mut pendant un borrow :

thread 'main' (…) panicked at pointeurs/src/bin/partage.rs:54:16:
RefCell already borrowed
```

`try_borrow_mut` rend une erreur que l'on peut traiter ; `borrow_mut`
panique. Le programme s'arrête plutôt que de laisser modifier une valeur
pendant qu'on la lit. La garantie est la même qu'à la compilation, mais
l'erreur arrive plus tard, en production. **`RefCell` est un dernier
recours** : d'abord chercher une structure où le compilateur peut vérifier
seul (un propriétaire unique, des identifiants plutôt que des pointeurs).

## `Rc` reste dans son thread

Le compteur de `Rc` est un entier ordinaire, sans opération atomique : deux
threads qui le modifieraient en même temps le corrompraient. Le compilateur
refuse de l'envoyer à un autre thread :

```text
-- rustc --edition 2024 refus/rc_thread.rs
error[E0277]: `Rc<Vec<&str>>` cannot be sent between threads safely
   --> refus/rc_thread.rs:9:19
    |
  9 |     thread::spawn(move || println!("{}", copie.len())).join().unwrap();
    |     ------------- -------^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    |     |             |
    |     |             `Rc<Vec<&str>>` cannot be sent between threads safely
    |     |             within this `{closure@refus/rc_thread.rs:9:19: 9:26}`
    |     required by a bound introduced by this call
    |
    = help: within `{closure@refus/rc_thread.rs:9:19: 9:26}`, the trait `Send` is not implemented for `Rc<Vec<&str>>`
```

Leurs équivalents entre threads sont `Arc<T>` (compteur atomique) et
`Mutex<T>` ou `RwLock<T>` (verrou), au chapitre II.13. Le choix est fait
par le type, et vérifié : on ne paie l'atomique que là où il sert.
