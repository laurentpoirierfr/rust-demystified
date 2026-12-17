---
title: "II.12.1 Box et les types récursifs"
weight: 1
---

# II.12.1 `Box` et les types récursifs

## Une règle de promotion composée

Les promotions de la boutique se combinent : 10 % de remise, puis 5 % de
plus sous 50 €. Une règle peut contenir d'autres règles. Écrit directement,
le type se contient lui-même. Sortie du script [`demo.sh`](demo.sh) :
[`resultats.txt`](resultats.txt).

```text
-- rustc --edition 2024 refus/recursif.rs
error[E0072]: recursive type `Regle` has infinite size
 --> refus/recursif.rs:2:1
  |
2 | enum Regle {
  | ^^^^^^^^^^
3 |     Remise(u32),
4 |     Cumul(Regle, Regle),
  |           ----- recursive without indirection
  |
help: insert some indirection (e.g., a `Box`, `Rc`, or `&`) to break the cycle
  |
4 |     Cumul(Box<Regle>, Regle),
  |           ++++     +
```

Rust range une énumération **en ligne** : la taille de `Regle` est celle de
sa plus grande variante. Si `Cumul` contient deux `Regle`, sa taille est
deux fois celle de `Regle`, qui contient `Cumul`… Le calcul ne termine pas.
En Java, le problème n'existe pas : tout objet est une référence vers le
tas, de taille fixe. Rust demande de le dire, là où c'est nécessaire.

## `Box` : une valeur sur le tas

`Box<T>` alloue un `T` sur le tas et garde un pointeur. Il en est le seul
propriétaire : quand la boîte est détruite, la valeur l'est aussi. Un
pointeur a une taille fixe, et le type devient calculable
([`src/bin/boite.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/pointeurs/src/bin/boite.rs)) :

```rust
enum Regle {
    Remise(u32),
    Seuil { minimum: u32, sinon: Box<Regle> },
    Cumul(Box<Regle>, Box<Regle>),
}
```

```text
== 1. Box et les types récursifs
-- cargo run --release --bin boite
-- Cumul(Remise(10), Seuil { minimum: 5000, sinon: Remise(5) })
   3490 → 2984
   7990 → 7191
-- tailles : Regle 24 octets, Box<Regle> 8 octets, Option<Box<Regle>> 8 octets
```

- `Regle` pèse 24 octets : deux pointeurs pour `Cumul`, plus la marque de
  la variante.
- `Box<Regle>` pèse 8 octets : un pointeur, rien d'autre. Pas de compteur,
  pas d'en-tête d'objet.
- `Option<Box<Regle>>` pèse aussi 8 octets : une boîte n'est jamais nulle,
  et le compilateur utilise l'adresse 0 pour coder `None`. C'est le
  remplaçant de `null`, sans surcoût.

Le filtrage voit à travers la boîte : dans `applique`, `sinon` est un
`&Box<Regle>`, et `applique(sinon, centimes)` le convertit en `&Regle`.

## Les autres usages de `Box`

- **Un objet trait possédé** : `Box<dyn MoyenDePaiement>`, au
  [chapitre II.8](../../traits/dynamique/).
- **Une grande valeur qu'on déplace souvent** : déplacer une boîte copie
  8 octets, pas la valeur.
- **Une erreur de n'importe quel type** : `Box<dyn Error>`, au
  chapitre II.7.

`Box` ne partage pas : elle a un seul propriétaire, comme une valeur
ordinaire. Pour partager, il faut `Rc`.
