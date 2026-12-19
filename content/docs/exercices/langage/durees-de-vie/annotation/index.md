---
title: "VI.5.2 Deux descriptions, une référence"
weight: 2
---

# VI.5.2 Deux descriptions, une référence

*Reprend le chapitre [II.5 Les durées de vie](../../../../langage/durees-de-vie/) · `'a`, E0106, élision*

## L'énoncé

Choisir entre la description de la fiche et celle du fournisseur, sans copier :

```text
-- rustc --edition 2024 refus/vi05_annotation.rs
error[E0106]: missing lifetime specifier
 --> refus/vi05_annotation.rs:2:51
  |
2 | fn description(fiche: &str, fournisseur: &str) -> &str {
  |                       ----               ----     ^ expected named lifetime parameter
  |
  = help: this function's return type contains a borrowed value, but the signature does not say whether it is borrowed from `fiche` or `fournisseur`
help: consider introducing a named lifetime parameter
  |
2 | fn description<'a>(fiche: &'a str, fournisseur: &'a str) -> &'a str {
  |               ++++         ++                    ++          ++
```

Annoter `description(fiche: &str, fournisseur: &str) -> &str`, qui rend la fiche si elle n'est pas vide, le fournisseur sinon.

## Les tests à faire passer

Ils sont dans [`src/vi05_durees_de_vie/annotation.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/exercices/src/vi05_durees_de_vie/annotation.rs), sous la solution : écrire sa propre version dans un projet à part, avec ces tests, puis `cargo test`.

```rust
#[cfg(test)]
mod tests {
    use super::description;

    #[test]
    fn la_fiche_d_abord() {
        assert_eq!(
            description("Meule en céramique", "Moulin manuel"),
            "Meule en céramique"
        );
        assert_eq!(description("  ", "Moulin manuel"), "Moulin manuel");
    }

    #[test]
    fn le_resultat_vit_autant_que_les_deux() {
        let fournisseur = String::from("Moulin manuel");
        let choisie;
        {
            let fiche = String::new();
            choisie = description(&fiche, &fournisseur);
            assert_eq!(choisie, "Moulin manuel");
        }
        // Utiliser `choisie` ici serait refusé : `fiche` n'existe plus, et
        // le compilateur ne sait pas laquelle des deux a été choisie.
    }
}
```

{{% details title="Un indice" %}}
Avec deux paramètres références, les règles d'élision ne peuvent pas deviner d'où vient le résultat. Une seule durée de vie `'a` sur les deux paramètres et le résultat dit : le résultat vit au plus aussi longtemps que le plus court des deux.
{{% /details %}}

{{% details title="La solution" %}}
```rust
/// La description à afficher : celle de la fiche si elle n'est pas vide,
/// sinon celle du fournisseur. Le résultat emprunte l'une ou l'autre.
pub fn description<'a>(fiche: &'a str, fournisseur: &'a str) -> &'a str {
    if fiche.trim().is_empty() {
        fournisseur
    } else {
        fiche
    }
}
```

`<'a>` ne prolonge rien : il promet que le résultat est valable tant que **les deux** entrées le sont, puisque la fonction peut rendre l'une ou l'autre. C'est ce que montre le second test : après la fin du bloc où vit `fiche`, utiliser `choisie` serait refusé, même si, cette fois-ci, c'est le fournisseur qui a été choisi. Le compilateur raisonne sur la signature, pas sur l'exécution.

Sortie du script [`demo.sh`](../libelle/demo.sh) : [`resultats.txt`](resultats.txt).

```text
-- cargo test vi05_durees_de_vie::annotation::
   test vi05_durees_de_vie::annotation::tests::la_fiche_d_abord ... ok
   test vi05_durees_de_vie::annotation::tests::le_resultat_vit_autant_que_les_deux ... ok
   test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; … filtered out; finished in …s
```
{{% /details %}}
