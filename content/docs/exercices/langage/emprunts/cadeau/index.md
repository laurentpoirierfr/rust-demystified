---
title: "VI.4.1 Un cadeau dans le panier"
weight: 1
---

# VI.4.1 Un cadeau dans le panier

*Reprend le chapitre [II.4 Les emprunts](../../../../langage/emprunts/) · `&` et `&mut`, E0502*

## L'énoncé

La règle « un cadeau à partir de 10 articles d'une ligne » ne compile pas :

```text
-- rustc --edition 2024 refus/vi04_cadeau.rs
error[E0502]: cannot borrow `*panier` as mutable because it is also borrowed as immutable
  --> refus/vi04_cadeau.rs:10:13
   |
 8 |       for ligne in panier.iter() {
   |       -            -------------
   |       |            |
   |       |            immutable borrow occurs here
   |  _____|            immutable borrow later used here
   | |
 9 | |         if ligne.quantite >= 10 {
10 | |             panier.push(Ligne { reference: "CAD-0001".into(), quantite: 1 });
   | |             ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ mutable borrow occurs here
11 | |         }
12 | |     }
   | |_____- this for loop borrows `*panier` immutably, preventing mutation within its body
   |
   = help: consider using an index-based loop instead, or collecting modifications into a separate collection
```

Écrire `ajouter_cadeau(panier: &mut Vec<Ligne>)`, qui ajoute **une** ligne `CAD-0001` si au moins une ligne compte 10 articles ou plus. Le code de départ en aurait ajouté une par ligne éligible, en plus de ne pas compiler.

## Les tests à faire passer

Ils sont dans [`src/vi04_emprunts/cadeau.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/exercices/src/vi04_emprunts/cadeau.rs), sous la solution : écrire sa propre version dans un projet à part, avec ces tests, puis `cargo test`.

```rust
#[cfg(test)]
mod tests {
    use super::*;

    fn ligne(reference: &str, quantite: u32) -> Ligne {
        Ligne {
            reference: reference.into(),
            quantite,
        }
    }

    #[test]
    fn un_seul_cadeau() {
        let mut panier = vec![ligne("CAF-0042", 10), ligne("THE-0007", 12)];
        ajouter_cadeau(&mut panier);
        assert_eq!(panier.len(), 3);
        assert_eq!(panier[2], ligne("CAD-0001", 1));
    }

    #[test]
    fn pas_de_cadeau_sous_dix() {
        let mut panier = vec![ligne("CAF-0042", 9)];
        ajouter_cadeau(&mut panier);
        assert_eq!(panier.len(), 1);
    }
}
```

{{% details title="Un indice" %}}
Séparer les deux temps : d'abord lire le panier pour décider (un booléen), puis, l'emprunt de lecture terminé, le modifier.
{{% /details %}}

{{% details title="La solution" %}}
```rust
/// Une ligne du panier.
#[derive(Clone, Debug, PartialEq)]
pub struct Ligne {
    pub reference: String,
    pub quantite: u32,
}

/// Ajoute une ligne « CAD-0001 » si une ligne compte au moins 10 articles,
/// une seule fois, même si plusieurs lignes y donnent droit.
pub fn ajouter_cadeau(panier: &mut Vec<Ligne>) {
    let droit = panier.iter().any(|l| l.quantite >= 10);
    if droit {
        panier.push(Ligne {
            reference: "CAD-0001".into(),
            quantite: 1,
        });
    }
}
```

`panier.iter().any(…)` lit le panier, et l'emprunt partagé se termine avec l'expression : le booléen `droit` ne retient rien du panier. Le `push` qui suit est alors le seul emprunt. Dans le code de départ, la boucle tenait un emprunt de lecture pendant tout son corps, et `push` pouvait réallouer le vecteur sous les pieds de l'itérateur : en C++, c'est un itérateur invalidé et un comportement indéfini ; en Rust, un refus. Le refus a aussi révélé un bogue : un cadeau par ligne éligible.

Sortie du script [`demo.sh`](demo.sh) : [`resultats.txt`](resultats.txt).

```text
-- cargo test vi04_emprunts::cadeau::
   test vi04_emprunts::cadeau::tests::pas_de_cadeau_sous_dix ... ok
   test vi04_emprunts::cadeau::tests::un_seul_cadeau ... ok
   test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; … filtered out; finished in …s
```
{{% /details %}}
