---
title: "I.5.2 Tester"
weight: 2
---

# I.5.2 Tester

## Trois sortes de tests, une seule commande

Les tests font partie du langage et de Cargo. Il n'y a rien à installer.
`cargo test` les trouve et les lance tous :

| Sorte | Où | Ce qu'elle voit |
|---|---|---|
| test unitaire | dans le fichier du code, module `#[cfg(test)]` | tout le module, y compris le privé |
| test d'intégration | `tests/*.rs`, chaque fichier compilé à part | l'API publique, comme un utilisateur |
| test de documentation | les exemples des commentaires `///` | l'API publique, et prouve que la documentation est juste |

Les **tests unitaires** du panier vérifient la lecture d'une ligne
([`src/lib.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/premier-programme/src/lib.rs)) :

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refuse_une_quantite_en_lettres() {
        assert_eq!(
            lire_ligne("Filtre:trois:4.50"),
            Err(ErreurLigne::Quantite("trois".into()))
        );
    }

    #[test]
    fn accepte_deux_points_dans_le_nom() {
        let ligne = lire_ligne("Moulin : modèle 2:1:34.90").unwrap();
        assert_eq!(ligne.produit, "Moulin : modèle 2");
    }
}
```

`#[cfg(test)]` compile ce module seulement pour les tests : il n'alourdit pas
le programme livré. `use super::*` importe tout le module parent, fonctions
privées comprises.

Le **test d'intégration** vérifie le total, de l'extérieur
([`tests/panier.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/premier-programme/tests/panier.rs)) :

```rust
use panier::{lire_ligne, total};

#[test]
fn total_du_panier() {
    let lignes = [
        lire_ligne("Café en grains:3:10.10").unwrap(),
        lire_ligne("Filtre:1:0.20").unwrap(),
    ];
    assert_eq!(total(&lignes).to_string(), "30.50");
}
```

Le **test de documentation** est l'exemple du commentaire de `lire_ligne`.
Il sert à la fois de documentation, affichée par `cargo doc`, et de test :

```rust
/// Lit une ligne écrite « produit:quantité:prix ».
///
/// ```
/// use panier::lire_ligne;
///
/// let ligne = lire_ligne("Filtre:3:4.50").unwrap();
/// assert_eq!(ligne.produit, "Filtre");
/// assert_eq!(ligne.quantite, 3);
/// ```
```

## Le test qui échoue

Sur la première version, avec les prix en `f64`. Sortie :
[`resultats.txt`](resultats.txt).

```text
== 3. cargo test
…
running 2 tests
test tests::accepte_deux_points_dans_le_nom ... ok
test tests::refuse_une_quantite_en_lettres ... ok
…
running 1 test
test total_du_panier ... FAILED

failures:

---- total_du_panier stdout ----

thread 'total_du_panier' (419753) panicked at tests/panier.rs:11:5:
assertion `left == right` failed
  left: "30.499999999999996"
 right: "30.50"
…
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

error: test failed, to rerun pass `--test panier`
(code de sortie : 101)
```

Les tests unitaires passent. Le test d'intégration échoue, et `assert_eq!`
montre les deux valeurs : `left`, ce que le code a calculé, et `right`, ce
qui était attendu. Chaque test tourne dans son propre fil d'exécution
(`thread 'total_du_panier'`), en parallèle des autres. Un échec est une
**panique** de ce fil, que Cargo rattrape et compte.

> [!NOTE]
> Le test de documentation n'apparaît pas dans cette sortie : `cargo test`
> s'arrête au premier groupe de tests qui échoue, avant les tests de
> documentation. `cargo test --no-fail-fast` les lance tous quoi qu'il
> arrive.

Le test compare les chaînes affichées (`to_string()`) plutôt que les nombres :
c'est ce que voit le client, et cela permet au même test de juger les deux
versions, `f64` puis décimale. La [page suivante](../dependance/) fait passer
ce test en ajoutant une dépendance.
