---
title: "II.2.2 match et le filtrage par motif"
weight: 2
---

# II.2.2 `match` et le filtrage par motif

## La grille des frais de port

`match` compare une valeur à une suite de **motifs** (*patterns*), dans
l'ordre, et rend la valeur de la première branche qui correspond. Toute la
grille des frais de port
([`src/lib.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/expressions/src/lib.rs)) :

```rust
pub fn frais_de_port(destination: Destination, grammes: u32, montant: u32) -> Option<u32> {
    let frais = match (destination, grammes) {
        (Destination::France, _) if montant >= 5000 => 0,
        (Destination::France, 0..=500) => 490,
        (Destination::France, 501..=2000) => 690,
        (Destination::France, _) => 990,
        (Destination::UnionEuropeenne, g) => 990 + 200 * g.saturating_sub(1000).div_ceil(1000),
        (Destination::Monde, 0..=2000) => 1990,
        (Destination::Monde, _) => return None,
    };
    Some(frais)
}
```

Une branche par ligne de la grille, et chaque motif dit ce qu'il accepte :

| Motif | Accepte |
|---|---|
| `(Destination::France, …)` | un **tuple** : les deux critères se filtrent ensemble |
| `0..=500` | un **intervalle** inclusif de valeurs |
| `_` | n'importe quelle valeur, sans la nommer |
| `g` | n'importe quelle valeur, **liée** au nom `g` pour la branche |
| `… if montant >= 5000` | une **garde** : une condition de plus, sur n'importe quelle variable |

L'ordre compte. La garde de la livraison offerte vient en premier : sans
elle, une commande de 60 € de 300 g tomberait dans `0..=500`.

La dernière branche, `return None`, sort de la fonction. Elle n'a pas de
valeur à donner à `frais` : son type est `!`, le type « ne revient jamais »,
compatible avec tous les autres. C'est ce qui permet de la mêler aux branches
qui rendent un `u32`.

Le script [`demo.sh`](../expressions/demo.sh) applique la grille à
quelques colis
([`src/bin/frais.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/expressions/src/bin/frais.rs)).
Sortie : [`resultats.txt`](resultats.txt).

```text
== 2. match : les frais de port
-- cargo run --bin frais
   France             300 g    12,00 €  →  4,90 €       (48 h)
   France            1500 g    34,90 €  →  6,90 €       (48 h)
   France            3500 g    69,80 €  →  offerts      (48 h)
   UnionEuropeenne    800 g    20,20 €  →  9,90 €       (5 jours)
   UnionEuropeenne   3200 g    44,90 €  →  15,90 €      (5 jours)
   Monde             1800 g    34,90 €  →  19,90 €      (5 jours)
   Monde             2500 g    34,90 €  →  pas d'envoi  (5 jours)
```

Le programme filtre à son tour le résultat, un `Option<u32>`, avec des motifs
qui entrent dans la valeur :

```rust
let frais = match frais_de_port(destination, grammes, montant) {
    Some(0) => "offerts".to_string(),
    Some(f) => euros(f),
    None => "pas d'envoi".to_string(),
};
```

## L'exhaustivité

Un `match` doit couvrir **toutes** les valeurs possibles. La boutique
commence à livrer en Suisse ; on ajoute `Suisse` à l'énumération, et on
oublie la grille
([`refus/exhaustif.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/expressions/refus/exhaustif.rs)) :

```text
-- rustc --edition 2024 refus/exhaustif.rs
error[E0004]: non-exhaustive patterns: `Destination::Suisse` not covered
  --> refus/exhaustif.rs:11:11
   |
11 |     match destination {
   |           ^^^^^^^^^^^ pattern `Destination::Suisse` not covered
…
help: ensure that all possible cases are being handled by adding a match arm with a wildcard pattern or an explicit pattern as shown
   |
14 ~         Destination::Monde => 1990,
15 ~         Destination::Suisse => todo!(),
```

Le programme ne compile pas tant que chaque `match` sur `Destination` ne dit
pas quoi faire pour la Suisse. Dans un `switch` de C, de Java ou de Go, le cas
oublié passerait silencieusement dans le `default`, ou ne ferait rien.

> [!WARNING]
> Une branche `_ => …` attrape tout, et donc aussi les variantes ajoutées
> plus tard : elle désactive cette vérification. Sur une énumération du
> projet, mieux vaut nommer chaque variante, pour que le compilateur
> signale chaque endroit à revoir. Ici, les `_` portent sur le poids, un
> entier, et pas sur la destination.

La grille est aussi couverte par des tests, unitaires et de documentation :

```text
-- cargo test
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

Le filtrage par motif ne se limite pas à `match` : `if let`, `let … else` et
`while let` en sont des formes courtes, que le chapitre II.6 détaille avec
les énumérations.
