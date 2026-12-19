---
title: "VI.2.1 Les frais de port"
weight: 1
---

# VI.2.1 Les frais de port

*Reprend le chapitre [II.2 Expressions et contrôle de flux](../../../../langage/expressions/) · `if` expression, point-virgule, E0308*

## L'énoncé

Le calcul des frais de port ne compile pas :

```text
-- rustc --edition 2024 refus/vi02_frais.rs
error[E0308]: mismatched types
 --> refus/vi02_frais.rs:5:12
  |
5 |       } else {
  |  ____________^
6 | |         490;
  | |            - help: remove this semicolon to return this value
7 | |     }
  | |_____^ expected `u32`, found `()`
```

Écrire `frais_port(total_centimes: u32, express: bool) -> u32` : 9,90 € en express, offerts à partir de 50 €, 4,90 € sinon. Sans `return` ni variable intermédiaire : le corps de la fonction est une seule expression.

## Les tests à faire passer

Ils sont dans [`src/vi02_expressions/frais.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/exercices/src/vi02_expressions/frais.rs), sous la solution : écrire sa propre version dans un projet à part, avec ces tests, puis `cargo test`.

```rust
#[cfg(test)]
mod tests {
    use super::frais_port;

    #[test]
    fn offerts_a_partir_de_50_euros() {
        assert_eq!(frais_port(5000, false), 0);
        assert_eq!(frais_port(4999, false), 490);
    }

    #[test]
    fn express_toujours_payant() {
        assert_eq!(frais_port(12000, true), 990);
    }
}
```

{{% details title="Un indice" %}}
Chaque branche d'un `if` qui rend une valeur se termine par une expression, sans point-virgule. Un `else if` s'enchaîne comme en C.
{{% /details %}}

{{% details title="La solution" %}}
```rust
/// Les frais de port en centimes : offerts à partir de 50 €, 4,90 € sinon,
/// et 9,90 € pour une livraison express quel que soit le montant.
pub fn frais_port(total_centimes: u32, express: bool) -> u32 {
    if express {
        990
    } else if total_centimes >= 5000 {
        0
    } else {
        490
    }
}
```

`490;` est une instruction : elle calcule 490, le jette, et la branche vaut `()`. Le compilateur le voit parce que les deux branches doivent avoir le type rendu par la fonction, et propose de retirer le point-virgule. Le `if … else if … else` est ici le corps entier de la fonction : sa valeur est la valeur rendue. L'ordre des branches porte la règle métier : l'express passe avant la gratuité.

Sortie du script [`demo.sh`](demo.sh) : [`resultats.txt`](resultats.txt).

```text
-- cargo test vi02_expressions::frais::
   test vi02_expressions::frais::tests::express_toujours_payant ... ok
   test vi02_expressions::frais::tests::offerts_a_partir_de_50_euros ... ok
   test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; … filtered out; finished in …s
```
{{% /details %}}
