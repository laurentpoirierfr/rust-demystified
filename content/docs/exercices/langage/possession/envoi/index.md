---
title: "VI.3.1 La commande confirmée puis archivée"
weight: 1
---

# VI.3.1 La commande confirmée puis archivée

*Reprend le chapitre [II.3 La possession](../../../../langage/possession/) · déplacement, E0382, emprunt*

## L'énoncé

Après l'e-mail de confirmation, la commande ne peut plus être archivée :

```text
-- rustc --edition 2024 refus/vi03_envoi.rs
error[E0382]: use of moved value: `commande`
  --> refus/vi03_envoi.rs:19:14
   |
16 |     let commande = Commande { numero: 42, email: "ana@exemple.fr".into() };
   |         -------- move occurs because `commande` has type `Commande`, which does not implement the `Copy` trait
17 |     let mut archive = Vec::new();
18 |     let texte = confirmation(commande);
   |                              -------- value moved here
19 |     archiver(commande, &mut archive);
   |              ^^^^^^^^ value used here after move
   |
note: consider changing this parameter type in function `confirmation` to borrow instead if owning the value isn't necessary
  --> refus/vi03_envoi.rs:7:27
   |
 7 | fn confirmation(commande: Commande) -> String {
   |    ------------           ^^^^^^^^ this parameter takes ownership of the value
   |    |
   |    in this function
note: if `Commande` implemented `Clone`, you could clone the value
  --> refus/vi03_envoi.rs:2:1
   |
 2 | struct Commande {
   | ^^^^^^^^^^^^^^^ consider implementing `Clone` for this type
...
18 |     let texte = confirmation(commande);
   |                              -------- you could clone this value
```

Le compilateur propose deux corrections : emprunter, ou cloner. Réécrire `confirmation` pour qu'elle emprunte la commande, sans rien cloner, et garder `archiver(commande: Commande, archive: &mut Vec<Commande>)` qui en prend la propriété.

## Les tests à faire passer

Ils sont dans [`src/vi03_possession/envoi.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/exercices/src/vi03_possession/envoi.rs), sous la solution : écrire sa propre version dans un projet à part, avec ces tests, puis `cargo test`.

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn confirmer_puis_archiver() {
        let commande = Commande {
            numero: 42,
            email: "ana@exemple.fr".into(),
        };
        let mut archive = Vec::new();
        let texte = confirmation(&commande);
        archiver(commande, &mut archive);
        assert_eq!(texte, "À ana@exemple.fr : commande 42 confirmée");
        assert_eq!(archive[0].numero, 42);
    }
}
```

{{% details title="Un indice" %}}
Pour écrire le texte, `confirmation` n'a besoin que de lire les champs. Quel type de paramètre dit « je lis, je ne garde pas » ?
{{% /details %}}

{{% details title="La solution" %}}
```rust
/// Une commande, avec sa référence et l'adresse du client.
#[derive(Debug, PartialEq)]
pub struct Commande {
    pub numero: u32,
    pub email: String,
}

/// Le texte de l'e-mail de confirmation : il lit la commande, sans la prendre.
pub fn confirmation(commande: &Commande) -> String {
    format!(
        "À {} : commande {} confirmée",
        commande.email, commande.numero
    )
}

/// Range la commande dans l'archive, qui en devient propriétaire.
pub fn archiver(commande: Commande, archive: &mut Vec<Commande>) {
    archive.push(commande);
}
```

`confirmation(commande: &Commande)` emprunte : la commande reste à l'appelant, qui peut ensuite la donner à `archiver`. Les deux signatures racontent l'histoire : l'une lit, l'autre garde. Cloner aurait aussi compilé, mais en dupliquant l'adresse e-mail pour rien, et en laissant deux commandes là où le métier n'en a qu'une.

Sortie du script [`demo.sh`](demo.sh) : [`resultats.txt`](resultats.txt).

```text
-- cargo test vi03_possession::envoi::
   test vi03_possession::envoi::tests::confirmer_puis_archiver ... ok
   test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; … filtered out; finished in …s
```
{{% /details %}}
