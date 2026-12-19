---
title: "VI.15.3 Le trait scellé"
weight: 3
---

# VI.15.3 Le trait scellé

*Reprend le chapitre [II.15 Les modules et la visibilité](../../../../langage/modules/) · supertrait privé, E0603*

## L'énoncé

La banque n'accepte que les moyens de paiement prévus. Le trait `Moyen` est public, pour que tout le monde puisse l'utiliser ; mais un autre module ne doit pas pouvoir en ajouter :

```text
-- rustc --edition 2024 refus/vi15_scelle.rs
error[E0603]: module `prive` is private
  --> refus/vi15_scelle.rs:14:16
   |
14 | impl paiement::prive::Scelle for Bitcoin {}
   |                ^^^^^  ------ trait `Scelle` is not publicly re-exported
   |                |
   |                private module
   |
note: the module `prive` is defined here
  --> refus/vi15_scelle.rs:3:5
   |
 3 |     mod prive {
   |     ^^^^^^^^^
```

Écrire le module `paiement` avec le trait scellé `Moyen`, ses deux implémentations `Carte` et `Virement`, et `transmettre(moyen: &dyn Moyen) -> String`.

## Les tests à faire passer

Ils sont dans [`src/vi15_modules/scelle.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/exercices/src/vi15_modules/scelle.rs), sous la solution : écrire sa propre version dans un projet à part, avec ces tests, puis `cargo test`.

```rust
#[cfg(test)]
mod tests {
    use super::paiement::{Carte, Virement, transmettre};

    #[test]
    fn les_moyens_connus() {
        assert_eq!(transmettre(&Carte), "PAIEMENT CB");
        assert_eq!(transmettre(&Virement), "PAIEMENT VIR");
    }
}
```

{{% details title="Un indice" %}}
Le trait `Scelle` est déclaré `pub` dans un module `prive` non public : il est nommable dans `paiement`, invisible au-dehors. `Moyen: prive::Scelle` exige de l'implémenter d'abord.
{{% /details %}}

{{% details title="La solution" %}}
```rust
pub mod paiement {
    mod prive {
        /// Public, dans un module privé : nommable ici, pas au-dehors.
        pub trait Scelle {}
    }

    /// Les moyens de paiement acceptés par la boutique. Seuls ceux de ce
    /// module existent : le trait est scellé.
    pub trait Moyen: prive::Scelle {
        fn code(&self) -> &'static str;
    }

    pub struct Carte;
    pub struct Virement;

    impl prive::Scelle for Carte {}
    impl prive::Scelle for Virement {}

    impl Moyen for Carte {
        fn code(&self) -> &'static str {
            "CB"
        }
    }

    impl Moyen for Virement {
        fn code(&self) -> &'static str {
            "VIR"
        }
    }

    /// Le code à transmettre à la banque.
    pub fn transmettre(moyen: &dyn Moyen) -> String {
        format!("PAIEMENT {}", moyen.code())
    }
}
```

Pour implémenter `Moyen`, il faut implémenter `Scelle` ; pour implémenter `Scelle`, il faut le nommer, et le chemin `paiement::prive` est privé : seul le module `paiement` le peut. Le trait reste utilisable partout, en paramètre ou derrière `dyn`. Le sceau permet au module d'ajouter des méthodes au trait plus tard sans casser personne, puisque toutes les implémentations sont chez lui ; la bibliothèque standard l'utilise pour certains de ses traits.

Sortie du script [`demo.sh`](../encapsulation/demo.sh) : [`resultats.txt`](resultats.txt).

```text
-- cargo test vi15_modules::scelle::
   test vi15_modules::scelle::tests::les_moyens_connus ... ok
   test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; … filtered out; finished in …s
```
{{% /details %}}

## Ce qu'il faut retenir du chapitre

- Un champ privé (E0451) oblige à passer par le constructeur : l'invariant vérifié à la construction tient partout, et les méthodes n'ont plus à le revérifier.
- `pub use` construit une façade : les sous-modules restent privés et réorganisables, les appelants ne voient qu'un niveau ; `pub(super)` partage sans publier.
- Un supertrait public dans un module privé scelle le trait (E0603) : on peut l'utiliser partout, l'implémenter seulement chez soi.
