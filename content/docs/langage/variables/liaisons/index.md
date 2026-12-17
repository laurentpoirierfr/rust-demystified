---
title: "II.1.1 Les liaisons"
weight: 1
---

# II.1.1 Les liaisons

## `let` : immuable par défaut

`let` lie un nom à une valeur. Rust parle de **liaison** (*binding*) plutôt
que de variable, car par défaut la valeur ne change plus. La fiche du moulin
([`src/bin/fiche.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/variables/src/bin/fiche.rs)) :

```rust
/// Le taux de TVA, en pour cent : une constante, connue à la compilation.
const TVA_POURCENT: u32 = 20;

fn main() {
    let nom = "Moulin";
    let prix_ht_centimes: u32 = 2908; // immuable : le prix ne change pas ici
    let mut stock = 3; // mutable : il baisse à chaque vente
    stock -= 1;

    // La quantité arrive en texte depuis le formulaire, puis devient un
    // nombre : la même variable est redéfinie, avec un autre type.
    let quantite = " 2 ";
    let quantite: u32 = quantite.trim().parse().expect("quantité invalide");

    let prix_ttc = prix_ht_centimes * (100 + TVA_POURCENT) / 100;
    println!("{nom} : {prix_ttc} centimes TTC, {stock} en stock");
    println!("{quantite} moulins : {} centimes", quantite * prix_ttc);
}
```

Le script [`demo.sh`](demo.sh) lance les programmes du chapitre et fait
compiler ceux qui doivent être refusés. Sortie :
[`resultats.txt`](resultats.txt).

```text
== 1. liaisons : immuables, mut, masquage, const
-- cargo run --bin fiche
Moulin : 3489 centimes TTC, 2 en stock
2 moulins : 6978 centimes
```

Sans `mut`, le compilateur refuse toute modification
([`refus/immuable.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/variables/refus/immuable.rs)) :

```text
-- rustc --edition 2024 refus/immuable.rs
error[E0384]: cannot assign twice to immutable variable `stock`
 --> refus/immuable.rs:5:5
  |
3 |     let stock = 1;
  |         ----- first assignment to `stock`
4 |     println!("stock : {stock}");
5 |     stock = stock - 1;
  |     ^^^^^^^^^^^^^^^^^ cannot assign twice to immutable variable
  |
help: consider making this binding mutable
  |
3 |     let mut stock = 1;
  |         +++
```

Pourquoi ce défaut ? Parce que la plupart des valeurs d'un programme ne
changent pas après leur calcul. En lisant `let prix = …`, on sait que `prix`
garde cette valeur jusqu'à la fin du bloc ; seules les liaisons `mut`
demandent de suivre leurs modifications. Le compilateur signale d'ailleurs un
`mut` inutile par un avertissement. Le même choix revient, plus loin, pour
les références : `&` en lecture seule par défaut, `&mut` pour modifier
(chapitre II.4).

## Le masquage

`let quantite: u32 = quantite.trim().parse()…` ne modifie pas la première
`quantite` : il crée une **nouvelle** liaison du même nom, qui **masque**
l'ancienne (*shadowing*). Le texte saisi et le nombre lu sont deux valeurs de
types différents, mais une seule idée : la quantité. Le masquage évite de
nommer `quantite_texte` et `quantite_nombre`, et rend l'ancienne valeur
inaccessible, donc impossible à utiliser par erreur.

| | `let mut x` puis `x = …` | `let x` puis `let x = …` |
|---|---|---|
| ce qui change | la valeur, dans la même liaison | une nouvelle liaison remplace l'ancienne |
| le type | ne peut pas changer | peut changer |
| après | `x` reste modifiable | `x` est immuable, sauf `let mut` |

Le masquage vaut jusqu'à la fin du bloc : une liaison masquée dans un bloc
`{ … }` réapparaît à sa sortie.

## Les constantes

`const TVA_POURCENT: u32 = 20;` déclare une **constante** :

- son type est obligatoire, même là où il se devinerait ;
- sa valeur est calculée à la compilation, et recopiée partout où elle est
  utilisée ;
- son nom s'écrit en majuscules, par convention que le compilateur vérifie
  (avertissement sinon) ;
- elle peut être déclarée hors de toute fonction, contrairement à `let`.

`static` déclare aussi une valeur globale, mais à une adresse fixe en
mémoire, pour toute la durée du programme. Un `static mut` modifiable est
possible, mais chaque accès demande un bloc `unsafe` : deux fils d'exécution
pourraient le modifier en même temps (chapitre II.13). En pratique, `const`
suffit presque toujours.
