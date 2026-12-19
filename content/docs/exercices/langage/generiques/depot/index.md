---
title: "VI.9.2 Un dépôt générique"
weight: 2
---

# VI.9.2 Un dépôt générique

*Reprend le chapitre [II.9 Les génériques](../../../../langage/generiques/) · `struct Depot<T>`, `impl<T: Display>`, constante associée*

## L'énoncé

Écrire `Depot<T>`, qui range des éléments numérotés dans l'ordre d'insertion, avec `ajouter(&mut self, element: T) -> Result<usize, T>` (refusé au-delà d'une constante `CAPACITE` de 1000 éléments), `get(&self, numero) -> Option<&T>`, et `inventaire(&self) -> String`, disponible seulement quand `T` s'affiche.

## Les tests à faire passer

Ils sont dans [`src/vi09_generiques/depot.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/exercices/src/vi09_generiques/depot.rs), sous la solution : écrire sa propre version dans un projet à part, avec ces tests, puis `cargo test`.

```rust
#[cfg(test)]
mod tests {
    use super::Depot;

    #[test]
    fn ajouter_et_retrouver() {
        let mut d = Depot::default();
        assert_eq!(d.ajouter("moulin"), Ok(0));
        assert_eq!(d.ajouter("théière"), Ok(1));
        assert_eq!(d.get(1), Some(&"théière"));
        assert_eq!(d.inventaire(), "0 : moulin\n1 : théière");
    }

    #[test]
    fn plein() {
        let mut d = Depot::default();
        for i in 0..Depot::<u32>::CAPACITE {
            d.ajouter(i as u32).unwrap();
        }
        assert_eq!(d.ajouter(7), Err(7));
    }

    #[test]
    fn meme_sans_display() {
        // Un type sans `Display` : le dépôt marche, sans `inventaire`.
        struct Secret;
        let mut d = Depot::default();
        assert_eq!(d.ajouter(Secret).ok(), Some(0));
    }
}
```

{{% details title="Un indice" %}}
Deux blocs `impl` : `impl<T> Depot<T>` pour tout le monde, `impl<T: Display> Depot<T>` pour l'inventaire. `Default` s'écrit à la main : `#[derive(Default)]` exigerait `T: Default`.
{{% /details %}}

{{% details title="La solution" %}}
```rust
use std::fmt::Display;

/// Des éléments numérotés à l'insertion.
pub struct Depot<T> {
    elements: Vec<T>,
}

impl<T> Default for Depot<T> {
    fn default() -> Self {
        Depot {
            elements: Vec::new(),
        }
    }
}

impl<T> Depot<T> {
    /// Le nombre maximal d'éléments d'un dépôt.
    pub const CAPACITE: usize = 1000;

    /// Range un élément et rend son numéro, ou le rend s'il n'y a plus de place.
    pub fn ajouter(&mut self, element: T) -> Result<usize, T> {
        if self.elements.len() >= Self::CAPACITE {
            return Err(element);
        }
        self.elements.push(element);
        Ok(self.elements.len() - 1)
    }

    pub fn get(&self, numero: usize) -> Option<&T> {
        self.elements.get(numero)
    }
}

/// Seulement pour les éléments qui s'affichent.
impl<T: Display> Depot<T> {
    pub fn inventaire(&self) -> String {
        self.elements
            .iter()
            .enumerate()
            .map(|(i, e)| format!("{i} : {e}"))
            .collect::<Vec<_>>()
            .join("\n")
    }
}
```

Le dépôt fonctionne pour n'importe quel type, même un `Secret` sans aucun trait, comme le vérifie le dernier test ; seul `inventaire` demande `Display`, et n'existe que pour ces types. Appeler `inventaire` sur un `Depot<Secret>` serait refusé à la compilation. Quand le dépôt est plein, `ajouter` rend l'élément dans l'erreur : l'appelant ne le perd pas, comme pour la transition d'état de l'exercice VI.6.2. `Depot::<u32>::CAPACITE` est une constante associée : elle ne coûte rien à l'exécution.

Sortie du script [`demo.sh`](../moins-cher/demo.sh) : [`resultats.txt`](resultats.txt).

```text
-- cargo test vi09_generiques::depot::
   test vi09_generiques::depot::tests::ajouter_et_retrouver ... ok
   test vi09_generiques::depot::tests::meme_sans_display ... ok
   test vi09_generiques::depot::tests::plein ... ok
   test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; … filtered out; finished in …s
```
{{% /details %}}
