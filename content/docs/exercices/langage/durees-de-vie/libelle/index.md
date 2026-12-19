---
title: "VI.5.1 Le libellé qui ne survit pas"
weight: 1
---

# VI.5.1 Le libellé qui ne survit pas

*Reprend le chapitre [II.5 Les durées de vie](../../../../langage/durees-de-vie/) · E0515, rendre par valeur*

## L'énoncé

Le libellé d'un produit est calculé, puis rendu par référence :

```text
-- rustc --edition 2024 refus/vi05_libelle.rs
error[E0515]: cannot return reference to local variable `texte`
 --> refus/vi05_libelle.rs:9:5
  |
9 |     &texte
  |     ^^^^^^ returns a reference to data owned by the current function
```

Écrire `nom(produit: &Produit) -> &str`, qui rend le nom sans le copier, et `libelle(produit: &Produit) -> String`, qui rend « nom (contenance) ».

## Les tests à faire passer

Ils sont dans [`src/vi05_durees_de_vie/libelle.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/exercices/src/vi05_durees_de_vie/libelle.rs), sous la solution : écrire sa propre version dans un projet à part, avec ces tests, puis `cargo test`.

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nom_et_libelle() {
        let p = Produit {
            nom: "Thé vert sencha".into(),
            contenance: "100 g".into(),
        };
        assert_eq!(nom(&p), "Thé vert sencha");
        assert_eq!(libelle(&p), "Thé vert sencha (100 g)");
    }
}
```

{{% details title="Un indice" %}}
Où vit le texte calculé par `format!` ? Que devient-il à la fin de la fonction ?
{{% /details %}}

{{% details title="La solution" %}}
```rust
/// Un produit du catalogue.
pub struct Produit {
    pub nom: String,
    pub contenance: String,
}

/// Le nom : il existe déjà dans le produit, on peut l'emprunter.
pub fn nom(produit: &Produit) -> &str {
    &produit.nom
}

/// « Nom (contenance) » : un texte nouveau, que la fonction doit rendre
/// par valeur, puisqu'il n'existe nulle part ailleurs.
pub fn libelle(produit: &Produit) -> String {
    format!("{} ({})", produit.nom, produit.contenance)
}
```

`texte` appartient à la fonction et est libéré à son retour : une référence vers lui pointerait vers de la mémoire rendue, le pointeur pendant classique du C. Le compilateur le refuse. Le nom, lui, existe déjà dans le produit : l'emprunter est sûr, et ne coûte rien. Le libellé est nouveau : la fonction en transfère la propriété à l'appelant en rendant une `String`.

Sortie du script [`demo.sh`](demo.sh) : [`resultats.txt`](resultats.txt).

```text
-- cargo test vi05_durees_de_vie::libelle::
   test vi05_durees_de_vie::libelle::tests::nom_et_libelle ... ok
   test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; … filtered out; finished in …s
```
{{% /details %}}
