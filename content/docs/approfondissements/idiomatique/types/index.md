---
title: "V.1.1 Des nouveaux types"
weight: 1
---

# V.1.1 Des nouveaux types

## Un `u64` n'est pas un prix

Dans une boutique, presque tout est un nombre : un prix en centimes, une
quantité, un numéro de commande, un identifiant de client. Si tous sont des
`u64`, rien n'empêche d'additionner un prix et une quantité, ou de passer un
numéro de commande là où l'on attend un numéro de client. Le compilateur ne
voit que des `u64`.

Un **nouveau type** (*newtype*) est une structure-tuple à un seul champ :

```rust
/// Un montant en centimes. Un nouveau type sur `u64` : même taille, autre sens.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct Centimes(u64);

/// Une quantité d'articles.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Quantite(u32);
```

On ne lui donne que les opérations qui ont un sens : `Centimes + Centimes`
(en implémentant `Add`), `Centimes × Quantite` (une méthode `fois`), et
rien d'autre
([`src/types.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/idiomatique/src/types.rs)).
Sortie du script [`demo.sh`](demo.sh) : [`resultats.txt`](resultats.txt).

```text
== 1. des nouveaux types
-- cargo run --bin types
-- un nouveau type ne coûte rien
   u64 : 8 octets ; Centimes : 8 octets ; Option<Centimes> : 16 octets
   String : 24 octets ; Reference : 24 octets ; Option<Reference> : 24 octets
```

Un nouveau type a **la taille de ce qu'il enveloppe** : la structure
disparaît à la compilation. `Option<Reference>` garde même la niche de
`String` (un pointeur jamais nul, chapitre V.9) et tient en 24 octets ;
`Option<Centimes>` ne trouve pas de niche dans un `u64`, où toutes les
valeurs sont permises, et en prend 16.

L'addition interdite :

```rust
    let prix = Centimes::new(3490);
    let q = Quantite::from(2);
    let _ = prix + q;
```

```text
-- cargo build --features demonstrations --example quantite_prix
error[E0308]: mismatched types
 --> idiomatique/demonstrations/quantite_prix.rs:7:20
  |
7 |     let _ = prix + q;
  |             ----   ^ expected `Centimes`, found `Quantite`
  |             |
  |             expected because this is `Centimes`
```

> **En Go** : `type Centimes uint64` crée aussi un type distinct, mais il
> hérite de toutes les opérations arithmétiques, et une constante non typée
> s'y convertit en silence. En Rust, un nouveau type n'a que ce qu'on lui
> donne.

## Valider à la construction

Une référence produit a un format : trois majuscules, un tiret, quatre
chiffres. Si `Reference` a un champ privé et qu'on ne peut la construire
que par `TryFrom`, qui vérifie, alors **toute** `Reference` du programme est
valide. Les fonctions qui en reçoivent une n'ont plus à vérifier : c'est le
principe « *parse, don't validate* », analyser une fois à l'entrée plutôt que
vérifier partout.

```rust
impl TryFrom<&str> for Reference {
    type Error = ReferenceInvalide;

    fn try_from(texte: &str) -> Result<Self, Self::Error> {
        let b = texte.as_bytes();
        let valide = b.len() == 8
            && b[..3].iter().all(u8::is_ascii_uppercase)
            && b[3] == b'-'
            && b[4..].iter().all(u8::is_ascii_digit);
```

```text
-- une référence se construit en vérifiant
   CAF-0042   Ok, rayon CAF
   caf-0042   Err : référence invalide : "caf-0042"
   CAF-42     Err : référence invalide : "CAF-42"
   CAF-00421  Err : référence invalide : "CAF-00421"
```

`rayon()` découpe les trois premiers octets sans vérifier : il le peut, parce
que le type garantit le format.

## Les conversions : `From`, `TryFrom`, `AsRef`

Les traits de conversion de la bibliothèque standard sont la façon
idiomatique de construire un type à partir d'un autre :

| Trait | Quand | Ici |
|---|---|---|
| `From<T>` | la conversion ne peut pas échouer | `Quantite::from(2)`, ou `2.into()` |
| `TryFrom<T>` | elle peut échouer, avec une erreur typée | `Reference::try_from("CAF-0042")` |
| `AsRef<T>` | prêter une vue, sans copie | `AsRef<str>` pour `Reference` |
| `Display` | l'affichage pour un humain | `Centimes` affiché `34,90 €` |

Implémenter `From` donne `Into` gratuitement. Une fonction peut alors
accepter `impl Into<Quantite>`, et l'appelant passer un simple entier :

```text
-- des montants qui s'additionnent, et se multiplient par une quantité
   2 × 34,90 € + 10 × 2,00 € = 89,80 €
```

Les conventions de nom vont avec : `as_` pour une vue bon marché (`as_str`),
`to_` pour une conversion qui alloue (`to_string`), `into_` pour une
conversion qui consomme (`into_bytes`) ; `new` pour le constructeur
principal, `with_` pour une variante (`with_capacity`).
