---
title: "II.8.3 Les traits de la bibliothèque standard"
weight: 3
---

# II.8.3 Les traits de la bibliothèque standard

## `derive` : laisser le compilateur écrire

La plupart des traits standard s'implémentent par `#[derive(…)]` : le
compilateur écrit l'implémentation évidente, champ par champ
([`src/bin/standard.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/traits/src/bin/standard.rs)) :

```rust
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
struct Ligne {
    produit: String,
    quantite: u32,
    prix: Centimes,
}
```

| Trait | Ce qu'il donne | `derive` |
|---|---|---|
| `Debug` | `{:?}` : un affichage pour le développeur | oui |
| `Display` | `{}` : un affichage pour l'utilisateur | non, à écrire |
| `Clone`, `Copy` | `.clone()`, la copie implicite (chapitre II.3) | oui |
| `PartialEq`, `Eq` | `==` ; `Eq` promet que toute valeur est égale à elle-même | oui |
| `PartialOrd`, `Ord` | `<`, `sort()` ; `Ord` promet un ordre total | oui, champ par champ dans l'ordre de déclaration |
| `Hash` | clé de `HashMap` et `HashSet`, avec `Eq` | oui |
| `Default` | `Type::default()`, une valeur de départ | oui |
| `From`, `Into` | conversions : `Ligne::from(…)`, `.into()` | non, à écrire |

`Display` n'a pas de `derive` : il n'y a pas d'affichage évident pour
l'utilisateur. Il s'écrit à la main :

```rust
impl fmt::Display for Ligne {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{} × {} à {}", self.quantite, self.produit, self.prix)
    }
}
```

Implémenter `From<(&str, u32, u32)>` donne aussi `Into` gratuitement, dans
l'autre sens : `("Filtre", 10, 20).into()`.

Sortie du script [`demo.sh`](../definir/demo.sh) :
[`resultats.txt`](resultats.txt).

```text
== 3. les traits de la bibliothèque standard
-- cargo run --release --bin standard
-- Display : 1 × Moulin à 34,90 €
-- Debug   : Ligne { produit: "Filtre", quantite: 10, prix: Centimes(20) }
-- PartialEq : moulin == moulin.clone() → true
-- Ord : ["Café", "Filtre", "Moulin"]
-- par prix décroissant : ["Moulin", "Café", "Filtre"]
-- Hash + Eq : 2 lignes distinctes sur 3
-- Default : Reglages { frais_de_port: Centimes(0), livraison_offerte: false, message: "Bienvenue" }
   port 0,00 €, offerte false, message « Bienvenue »
```

- `Ord` dérivé compare d'abord le premier champ, `produit` : le tri est
  alphabétique. Pour un autre ordre, `sort_by_key` prend la clé voulue ;
  `Reverse` l'inverse.
- Deux moulins identiques ne comptent qu'une fois dans le `HashSet`.
- `..Default::default()` complète une structure avec les valeurs par défaut
  des champs non donnés.

## Ce que les traits promettent

Un trait n'est pas qu'une liste de méthodes : certains portent une
**promesse**, que le compilateur fait respecter là où il le peut. `Eq`
promet que `a == a` pour toute valeur. Un `f64` ne peut pas la tenir, car
`NaN != NaN` ; il n'est donc que `PartialEq`, et une structure qui contient
un `f64` ne peut pas dériver `Eq`. Pour la même raison, un vecteur de `f64`
ne se trie pas avec `sort()`, qui exige un ordre total, `Ord` :

```text
-- rustc --edition 2024 refus/flottant_eq.rs
error[E0277]: the trait bound `f64: Eq` is not satisfied
   --> refus/flottant_eq.rs:6:5
    |
  3 | #[derive(PartialEq, Eq)]
    |                     -- in this derive macro expansion
...
  6 |     prix: f64,
    |     ^^^^^^^^^ the trait `Eq` is not implemented for `f64`
…
error[E0277]: the trait bound `f64: Ord` is not satisfied
   --> refus/flottant_eq.rs:11:10
    |
 11 |     prix.sort();
    |          ^^^^ the trait `Ord` is not implemented for `f64`
```

En Java ou en Go, trier des flottants contenant `NaN` donne un ordre
arbitraire, sans erreur. En Rust, il faut dire comment traiter `NaN` :
`sort_by(f64::total_cmp)` le range après tous les nombres. Une raison de
plus de garder les prix en entiers, comme `Centimes`.

## Ce qu'il faut retenir du chapitre

- **Un trait décrit un comportement ; `impl Trait for Type` l'ajoute à un
  type**, à part de sa définition, avec des méthodes par défaut.
- **La règle de l'orphelin** : le trait ou le type doit appartenir à la
  crate. Sinon, un nouveau type.
- **Générique, énumération ou `dyn`** : le générique est le plus rapide pour
  un seul type ; l'énumération pour un ensemble fermé ; `dyn` pour un
  ensemble ouvert. Ici, `dyn` est deux à trois fois plus lent, à cause de
  l'appel indirect et des allocations séparées.
- **Un objet trait est un pointeur large** : la valeur et sa vtable. Les
  méthodes qui rendent `Self` ou sont génériques n'y ont pas place (E0038).
- **`derive` écrit les traits évidents** ; `Display` et `From` s'écrivent à
  la main.
- **Les traits portent des promesses** : `Eq` et `Ord` sont refusés aux
  flottants, à cause de `NaN`.
