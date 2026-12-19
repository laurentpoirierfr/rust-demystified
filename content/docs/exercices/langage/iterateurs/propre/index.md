---
title: "VI.10.3 Les créneaux de livraison"
weight: 3
---

# VI.10.3 Les créneaux de livraison

*Reprend le chapitre [II.10 Les closures et les itérateurs](../../../../langage/iterateurs/) · `impl Iterator`, `type Item`, `next`*

## L'énoncé

Écrire `Creneaux::new(debut, fin, duree)`, un itérateur des créneaux de livraison d'une journée, en minutes depuis minuit, et `afficher(creneau) -> String` qui écrit « 08:00-10:00 ». Un créneau qui dépasserait la fin n'est pas proposé.

## Les tests à faire passer

Ils sont dans [`src/vi10_iterateurs/propre.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/exercices/src/vi10_iterateurs/propre.rs), sous la solution : écrire sa propre version dans un projet à part, avec ces tests, puis `cargo test`.

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn une_matinee() {
        let v: Vec<String> = Creneaux::new(8 * 60, 12 * 60 + 30, 120)
            .map(afficher)
            .collect();
        assert_eq!(v, ["08:00-10:00", "10:00-12:00"]);
    }

    #[test]
    fn tous_les_adaptateurs_viennent_avec() {
        // Le troisième créneau d'une demi-heure après 14 h, sauf ceux de 15 h.
        let c = Creneaux::new(14 * 60, 18 * 60, 30)
            .filter(|(d, _)| d / 60 != 15)
            .nth(2);
        assert_eq!(c.map(afficher).as_deref(), Some("16:00-16:30"));
        assert_eq!(Creneaux::new(0, 24 * 60, 60).count(), 24);
    }
}
```

{{% details title="Un indice" %}}
L'état de l'itérateur est le début du prochain créneau. `next` le calcule, avance, et rend `None` quand le créneau ne tient plus.
{{% /details %}}

{{% details title="La solution" %}}
```rust
/// Les créneaux d'une journée, de `debut` à `fin` (exclue), par pas de
/// `duree` minutes, en minutes depuis minuit.
pub struct Creneaux {
    prochain: u32,
    fin: u32,
    duree: u32,
}

impl Creneaux {
    pub fn new(debut: u32, fin: u32, duree: u32) -> Self {
        assert!(duree > 0, "un créneau dure au moins une minute");
        Creneaux {
            prochain: debut,
            fin,
            duree,
        }
    }
}

impl Iterator for Creneaux {
    /// Début et fin du créneau, en minutes.
    type Item = (u32, u32);

    fn next(&mut self) -> Option<Self::Item> {
        let fin = self.prochain + self.duree;
        if fin > self.fin {
            return None;
        }
        let creneau = (self.prochain, fin);
        self.prochain = fin;
        Some(creneau)
    }
}

/// « 08:00-10:00 ».
pub fn afficher((debut, fin): (u32, u32)) -> String {
    format!(
        "{:02}:{:02}-{:02}:{:02}",
        debut / 60,
        debut % 60,
        fin / 60,
        fin % 60
    )
}
```

Une seule méthode est écrite, `next`, et l'itérateur reçoit tout le reste : le second test enchaîne `filter`, `nth` et `count` sans rien implémenter de plus. Le type `Item` est associé au trait : un `Creneaux` produit toujours des couples de minutes, ce que l'appelant n'a pas à préciser. `afficher` prend le couple par motif dans ses paramètres, et s'utilise directement dans `map(afficher)`. L'`assert!` du constructeur refuse une durée nulle, qui donnerait un itérateur infini.

Sortie du script [`demo.sh`](../chaine/demo.sh) : [`resultats.txt`](resultats.txt).

```text
-- cargo test vi10_iterateurs::propre::
   test vi10_iterateurs::propre::tests::tous_les_adaptateurs_viennent_avec ... ok
   test vi10_iterateurs::propre::tests::une_matinee ... ok
   test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; … filtered out; finished in …s
```
{{% /details %}}

## Ce qu'il faut retenir du chapitre

- `filter`, `map`, `sum`, `collect` disent l'intention ligne par ligne, et compilent en une boucle aussi rapide qu'une boucle écrite à la main.
- Un itérateur ne fait rien tant qu'on ne le consomme pas, et `find` s'arrête au premier élément qui convient : les appels coûteux placés dans la chaîne ne sont faits que pour les éléments nécessaires.
- Implémenter `next` suffit : `map`, `filter`, `nth`, `count` et les autres viennent de `Iterator`, gratuitement.
