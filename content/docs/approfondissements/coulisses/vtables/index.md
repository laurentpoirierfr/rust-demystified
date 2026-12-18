---
title: "V.9.2 Pointeurs larges et vtables"
weight: 2
---

# V.9.2 Pointeurs larges et vtables

## Deux mots au lieu d'un

Le chapitre II.8 a présenté les objets trait : un `&dyn Paiement` peut
désigner une carte, des espèces ou un virement, et l'appel de méthode est
choisi à l'exécution. Pour cela, le pointeur porte deux adresses
([`src/bin/vtables.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/coulisses/src/bin/vtables.rs)). Sortie du script
[`demo.sh`](../memoire/demo.sh) : [`resultats.txt`](resultats.txt).

```text
-- tailles des pointeurs
   &Carte 8, &dyn Paiement 16, Box<dyn Paiement> 16, &[u8] 16, &str 16
```

Un pointeur vers un type de taille inconnue à la compilation est un
**pointeur large** : l'adresse, plus une **métadonnée**. Pour une tranche
ou un `str`, la métadonnée est la longueur ; pour un objet trait, c'est
l'adresse d'une **vtable**, une table générée par le compilateur pour
chaque couple (type, trait).

## Lire une vtable

Le programme découpe le pointeur en deux mots, puis lit la vtable :

```rust
fn mots(p: &dyn Paiement) -> [usize; 2] {
    // Une observation, pas une garantie : la disposition d'un pointeur large et
    // d'une vtable n'est pas stabilisée.
    unsafe { std::mem::transmute::<&dyn Paiement, [usize; 2]>(p) }
}
```

```text
-- &dyn Paiement vers Carte
   mot 1, la valeur : l'adresse de la valeur
   vtable[0] destructeur : aucun (pointeur nul)
   vtable[1] taille      : 18 (size_of : 18)
   vtable[2] alignement  : 2 (align_of : 2)
   vtable[3] payer       : true
   vtable[4] nom         : true
```

La vtable commence par trois entrées communes à tous les traits : le
**destructeur**, la **taille** et l'**alignement** du type réel. C'est ce
qui permet à un `Box<dyn Paiement>` de libérer sa valeur sans connaître
son type : appeler le destructeur, puis rendre `taille` octets à
l'allocateur. Viennent ensuite les méthodes du trait, dans l'ordre de
déclaration : `vtable[3]` est bien l'adresse de `<Carte as
Paiement>::payer`.

Les trois types se distinguent par leurs vtables :

```text
-- &dyn Paiement vers Especes
…
   vtable[1] taille      : 0 (size_of : 0)
   vtable[2] alignement  : 1 (align_of : 1)
…
-- &dyn Paiement vers Virement
…
   vtable[0] destructeur : une fonction
   vtable[1] taille      : 24 (size_of : 24)
```

`Especes` est un type **de taille nulle** : rien à stocker, rien à
libérer. `Virement` contient un `String` : son destructeur libère
l'IBAN. `Carte`, faite d'octets et d'un entier, n'a rien à libérer : le
compilateur met un pointeur nul plutôt qu'une fonction vide.

## Un appel dynamique, à la main

`p.payer(4990)` sur un `&dyn Paiement` se compile en : lire l'entrée 3
de la vtable, et l'appeler avec l'adresse de la valeur. On peut le faire
soi-même :

```rust
    let payer: fn(*const (), u64) -> String = unsafe { std::mem::transmute(entrees[3]) };
```

```text
   appel à la main par vtable[3] : 4990 centimes sur la carte …4242 (1228)
   appel normal p.payer(4990)    : 4990 centimes sur la carte …4242 (1228)
```

Un appel dynamique coûte donc deux lectures en mémoire et un saut
indirect, que le processeur prédit bien quand c'est souvent le même type.
Le vrai coût est ailleurs : le compilateur ne peut pas **intégrer** la
méthode dans l'appelant, ni optimiser à travers. C'est l'arbitrage du
chapitre II.9 entre générique (code copié pour chaque type, appels
directs) et `dyn` (un seul code, appels indirects).

## Vers un trait parent

```rust
trait Moyen: Paiement + Debug {}
```

```rust
    let paiement: &dyn Paiement = moyen; // conversion vers un trait parent (Rust 1.86)
```

```text
-- &dyn Moyen vers &dyn Paiement : carte, Carte(…4242)
   vtable : celle de &dyn Paiement direct ? false
   vtable : celle de &dyn Moyen ? true
```

Depuis Rust 1.86, un `&dyn Moyen` se convertit en `&dyn Paiement`. La
vtable de `Moyen` contient les méthodes de ses deux parents ; celles de
`Paiement` viennent en premier, à la même place que dans une vtable de
`Paiement`. La conversion garde donc **la même vtable** : celle de
`Moyen`, lue comme une vtable de `Paiement`. Il y a ainsi plusieurs
vtables pour le même couple (type, trait), et comparer deux pointeurs
`dyn` par leur vtable n'a pas de sens : le compilateur le signale
(avertissement `ambiguous_wide_pointer_comparisons`).
