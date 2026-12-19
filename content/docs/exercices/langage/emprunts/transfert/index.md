---
title: "VI.4.3 Le transfert entre entrepôts"
weight: 3
---

# VI.4.3 Le transfert entre entrepôts

*Reprend le chapitre [II.4 Les emprunts](../../../../langage/emprunts/) · E0499, `get_disjoint_mut`*

## L'énoncé

Déplacer du stock d'un entrepôt à l'autre demande deux références modifiables dans le même tableau :

```text
-- rustc --edition 2024 refus/vi04_transfert.rs
error[E0499]: cannot borrow `stocks[_]` as mutable more than once at a time
 --> refus/vi04_transfert.rs:4:17
  |
3 |     let source = &mut stocks[de];
  |                  --------------- first mutable borrow occurs here
4 |     let cible = &mut stocks[vers];
  |                 ^^^^^^^^^^^^^^^^^ second mutable borrow occurs here
5 |     *source -= quantite;
  |     ------------------- first borrow later used here
  |
  = help: use `.split_at_mut(position)` to obtain two mutable non-overlapping sub-slices
```

Écrire `transferer(stocks: &mut [u32], de: usize, vers: usize, quantite: u32) -> Result<(), &'static str>`, qui refuse un stock insuffisant, un indice hors du tableau, ou `de == vers`, sans rien modifier dans ces cas.

## Les tests à faire passer

Ils sont dans [`src/vi04_emprunts/transfert.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/exercices/src/vi04_emprunts/transfert.rs), sous la solution : écrire sa propre version dans un projet à part, avec ces tests, puis `cargo test`.

```rust
#[cfg(test)]
mod tests {
    use super::transferer;

    #[test]
    fn un_transfert() {
        let mut stocks = [10, 2, 0];
        assert_eq!(transferer(&mut stocks, 0, 2, 4), Ok(()));
        assert_eq!(stocks, [6, 2, 4]);
    }

    #[test]
    fn refus_sans_rien_modifier() {
        let mut stocks = [10, 2, 0];
        assert_eq!(transferer(&mut stocks, 1, 0, 3), Err("stock insuffisant"));
        assert_eq!(transferer(&mut stocks, 1, 1, 1), Err("entrepôts invalides"));
        assert_eq!(transferer(&mut stocks, 0, 7, 1), Err("entrepôts invalides"));
        assert_eq!(stocks, [10, 2, 0]);
    }
}
```

{{% details title="Un indice" %}}
Depuis Rust 1.86, les tranches ont `get_disjoint_mut([i, j])`, qui rend deux `&mut` si les indices sont valides et différents.
{{% /details %}}

{{% details title="La solution" %}}
```rust
/// Déplace `quantite` articles de l'entrepôt `de` vers l'entrepôt `vers`.
pub fn transferer(
    stocks: &mut [u32],
    de: usize,
    vers: usize,
    quantite: u32,
) -> Result<(), &'static str> {
    let [source, cible] = stocks
        .get_disjoint_mut([de, vers])
        .map_err(|_| "entrepôts invalides")?;
    *source = source.checked_sub(quantite).ok_or("stock insuffisant")?;
    *cible += quantite;
    Ok(())
}
```

Le compilateur ne sait pas que `de` et `vers` sont différents : si ce n'était pas le cas, `source` et `cible` désigneraient la même case, et l'une des écritures serait perdue. `get_disjoint_mut` fait la vérification à l'exécution et rend une erreur si les indices se chevauchent ou dépassent : les deux `&mut` qu'il donne sont alors garantis distincts. Le retrait est vérifié avant toute écriture, si bien qu'un refus ne laisse jamais le stock à moitié transféré.

Sortie du script [`demo.sh`](../cadeau/demo.sh) : [`resultats.txt`](resultats.txt).

```text
-- cargo test vi04_emprunts::transfert::
   test vi04_emprunts::transfert::tests::refus_sans_rien_modifier ... ok
   test vi04_emprunts::transfert::tests::un_transfert ... ok
   test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; … filtered out; finished in …s
```
{{% /details %}}

## Ce qu'il faut retenir du chapitre

- On ne modifie pas une collection pendant qu'on la parcourt (E0502) : décider d'abord, en lisant, puis modifier.
- Une fonction peut rendre une référence vers l'intérieur de ce qu'elle emprunte : rien n'est copié, et le compilateur vérifie qu'elle ne survit pas à la collection.
- Deux `&mut` vers le même tableau sont refusés (E0499) ; `get_disjoint_mut` ou `split_at_mut` prouvent que les deux parties ne se chevauchent pas.
