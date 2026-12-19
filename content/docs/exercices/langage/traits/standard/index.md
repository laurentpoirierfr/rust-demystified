---
title: "VI.8.3 Un produit bien élevé"
weight: 3
---

# VI.8.3 Un produit bien élevé

*Reprend le chapitre [II.8 Les traits](../../../../langage/traits/) · `derive`, `Display`, `Ord`, `Hash`, `From`*

## L'énoncé

Écrire `Produit { prix_centimes, nom }` qui s'affiche « Théière en fonte à 45,90 € », se construit depuis un tuple `(&str, u64)` avec `.into()`, a une valeur par défaut, se trie par prix puis par nom, et peut entrer dans un `HashSet`.

## Les tests à faire passer

Ils sont dans [`src/vi08_traits/standard.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/exercices/src/vi08_traits/standard.rs), sous la solution : écrire sa propre version dans un projet à part, avec ces tests, puis `cargo test`.

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn affichage_et_conversion() {
        let p: Produit = ("Théière en fonte", 4590).into();
        assert_eq!(p.to_string(), "Théière en fonte à 45,90 €");
        assert_eq!(
            Produit::default(),
            Produit {
                prix_centimes: 0,
                nom: String::new()
            }
        );
    }

    #[test]
    fn tri_par_prix_puis_nom() {
        let mut v: Vec<Produit> = vec![
            ("Moulin", 3490).into(),
            ("Bougie", 1890).into(),
            ("Arrosoir", 3490).into(),
        ];
        v.sort();
        let noms: Vec<&str> = v.iter().map(|p| p.nom.as_str()).collect();
        assert_eq!(noms, ["Bougie", "Arrosoir", "Moulin"]);
    }

    #[test]
    fn doublons_retires() {
        let set: HashSet<Produit> = [("Moulin", 3490).into(), ("Moulin", 3490).into()]
            .into_iter()
            .collect();
        assert_eq!(set.len(), 1);
    }
}
```

{{% details title="Un indice" %}}
L'ordre dérivé compare les champs dans leur ordre de déclaration. `Hash` doit être cohérent avec `Eq` : les dériver ensemble le garantit.
{{% /details %}}

{{% details title="La solution" %}}
```rust
use std::fmt;

/// L'ordre des champs fait l'ordre de tri dérivé : prix, puis nom.
#[derive(Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Produit {
    pub prix_centimes: u64,
    pub nom: String,
}

impl fmt::Display for Produit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} à {},{:02} €",
            self.nom,
            self.prix_centimes / 100,
            self.prix_centimes % 100
        )
    }
}

impl From<(&str, u64)> for Produit {
    fn from((nom, prix_centimes): (&str, u64)) -> Self {
        Produit {
            prix_centimes,
            nom: nom.to_string(),
        }
    }
}
```

Six traits dérivés en une ligne, et deux écrits à la main. L'ordre de tri vient de l'ordre des champs : `prix_centimes` déclaré en premier fait trier par prix, et le nom départage les égalités ; inverser les champs changerait le tri sans autre signe. `From<(&str, u64)>` donne aussi `Into` gratuitement, d'où `(…).into()`. `Display` est la seule représentation pour les humains ; `Debug` reste celle des développeurs (`{:?}`).

Sortie du script [`demo.sh`](../paiement/demo.sh) : [`resultats.txt`](resultats.txt).

```text
-- cargo test vi08_traits::standard::
   test vi08_traits::standard::tests::affichage_et_conversion ... ok
   test vi08_traits::standard::tests::doublons_retires ... ok
   test vi08_traits::standard::tests::tri_par_prix_puis_nom ... ok
   test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; … filtered out; finished in …s
```
{{% /details %}}

## Ce qu'il faut retenir du chapitre

- Un trait décrit ce que l'appelant attend ; une méthode par défaut évite de répéter le cas commun, et une implémentation la remplace quand il faut.
- Un trait s'utilise en `dyn` seulement si ses méthodes ne sont pas génériques (E0038) : `&mut dyn Write` en paramètre garde la souplesse sans casser la compatibilité.
- `derive` donne `Debug`, `Default`, l'égalité, l'ordre (dans l'ordre des champs) et `Hash` ; `Display` et `From` s'écrivent à la main, une fois.
