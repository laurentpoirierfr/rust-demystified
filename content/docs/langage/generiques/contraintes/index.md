---
title: "II.9.2 Contraintes, where et types fantômes"
weight: 2
---

# II.9.2 Contraintes, `where` et types fantômes

## Ce que `Depot` demande

```rust
pub trait Entite {
    /// Le nom de la sorte d'entité, pour les messages.
    const SORTE: &'static str;
    fn id(&self) -> Id<Self>
    where
        Self: Sized;
}
```

Un trait peut déclarer des **constantes associées** (`SORTE`) en plus des
méthodes : `T::SORTE` donne « produit » ou « client » dans les messages
d'erreur du dépôt. Un type qui ne remplit pas le contrat ne peut pas être
rangé. Sortie du script [`demo.sh`](../fonctions/demo.sh) :
[`resultats.txt`](resultats.txt).

```text
-- rustc --edition 2024 refus/contrainte_absente.rs
error[E0277]: the trait bound `f64: Entite` is not satisfied
  --> refus/contrainte_absente.rs:11:16
   |
11 |     let depot: Depot<f64> = Depot { elements: vec![] };
   |                ^^^^^^^^^^ the trait `Entite` is not implemented for `f64`
```

## `where` et plusieurs contraintes

Les contraintes s'écrivent dans les chevrons, `<T: Entite + fmt::Debug>`,
ou, quand elles s'allongent, dans une clause `where` après la signature :

```rust
pub fn filtrer<F>(&self, critere: F) -> Vec<&T>
where
    F: Fn(&T) -> bool,
{
    self.elements.values().filter(|e| critere(e)).collect()
}
```

Une contrainte peut aussi porter sur un **bloc `impl`** entier. Les méthodes
de ce bloc n'existent que pour les types qui la satisfont :

```rust
impl<T: Entite + fmt::Debug> Depot<T> {
    pub fn inventaire(&self) -> String {
        self.elements
            .values()
            .map(|e| format!("{e:?}"))
            .collect::<Vec<_>>()
            .join("\n   ")
    }
}
```

Un dépôt d'entités non affichables reste utilisable ; il n'a simplement pas
de méthode `inventaire`. La bibliothèque standard en use partout :
`Vec<T>` n'a `sort()` que si `T: Ord`, et `contains()` que si
`T: PartialEq`.

```text
-- inventaire des clients :
   Client { id: 1, nom: "Alice", ville: "Lyon" }
   Client { id: 2, nom: "Bruno", ville: "Lille" }
```

## Les identifiants typés

Un produit et un client ont tous deux un numéro. Si les deux sont des `u32`,
rien n'empêche de chercher le client 3 avec le numéro du produit 3. Un
paramètre de type qui n'est stocké nulle part, un **type fantôme**, les
distingue :

```rust
pub struct Id<T> {
    pub valeur: u32,
    type_: PhantomData<T>,
}
```

`PhantomData<T>` n'occupe aucune place ; il dit seulement au compilateur que
`Id` « parle » de `T`.

```text
-- taille : Id<Produit> 4 octets, u32 4 octets
```

```text
-- rustc --edition 2024 refus/ids_melanges.rs
error[E0308]: mismatched types
  --> refus/ids_melanges.rs:17:35
   |
17 |     println!("{}", trouver_client(moulin));
   |                    -------------- ^^^^^^ expected `Id<Client>`, found `Id<Produit>`
   |                    |
   |                    arguments to this function are incorrect
```

Le même `u32` en mémoire, deux types pour le compilateur : c'est le nouveau
type du [chapitre II.6](../../enumerations/structures/), décliné par un
paramètre.

> [!NOTE]
> Les traits `Clone`, `Copy`, `PartialEq` et `Ord` d'`Id<T>` sont écrits à
> la main dans [`src/lib.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/generiques/src/lib.rs).
> Un `#[derive(Clone)]` ajouterait la contrainte `T: Clone`, sans raison :
> on copie l'identifiant, pas le produit.
