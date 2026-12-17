---
title: "II.1.3 Le débordement"
weight: 3
---

# II.1.3 Le débordement

## Le dernier moulin

Le stock est un `u32` : il ne peut pas être négatif. Il reste un moulin, et
deux clients en commandent un chacun. La fonction qui retire du stock a
oublié de vérifier qu'il suffit
([`src/lib.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/variables/src/lib.rs),
[`src/bin/stock.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/variables/src/bin/stock.rs)) :

```rust
pub fn retirer(stock: u32, quantite: u32) -> u32 {
    stock - quantite
}
```

Le même programme, compilé dans les deux profils. Sortie du script
[`demo.sh`](../liaisons/demo.sh) : [`resultats.txt`](resultats.txt).

```text
== 3. débordement : dev, release, à la compilation
-- cargo run --bin stock (profil dev)
Alice commande 1 moulin : stock 1 → 0

thread 'main' (…) panicked at variables/src/lib.rs:9:5:
attempt to subtract with overflow
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
(code de sortie : 101)
-- cargo run --release --bin stock
Alice commande 1 moulin : stock 1 → 0
Bruno commande 1 moulin : stock 0 → 4294967295
version vérifiée : None
```

- En **`dev`**, chaque opération arithmétique est contrôlée. 0 − 1 déborde :
  le programme **panique**, avec le fichier et la ligne.
- En **`release`**, les contrôles sont retirés. Le calcul fait le tour du
  type, comme un compteur kilométrique : 0 − 1 donne 2³² − 1, soit
  4 294 967 295 moulins en stock. Le site les mettrait en vente.

Le comportement est **défini** dans les deux cas. En C, le débordement d'un
entier signé est un comportement indéfini : le compilateur peut supposer
qu'il n'arrive jamais et optimiser en conséquence, avec des effets
imprévisibles. En Rust, le résultat en `release` est faux, mais prévisible.

> [!WARNING]
> Les tests tournent en profil `dev`, contrôles compris : un débordement
> qu'aucun test n'a provoqué passe en production silencieusement. Quand un
> débordement est possible, il se traite dans le code, avec les méthodes
> ci-dessous, et non par le profil.

Quand les deux opérandes sont connus à la compilation, le compilateur refuse
même de compiler :

```text
-- rustc --edition 2024 refus/constant.rs
error: this arithmetic operation will overflow
 --> refus/constant.rs:4:17
  |
4 |     let reste = stock - 2;
  |                 ^^^^^^^^^ attempt to compute `1_u32 - 2_u32`, which would overflow
  |
  = note: `#[deny(arithmetic_overflow)]` on by default
```

C'est pourquoi `stock.rs` passe ses valeurs par `std::hint::black_box`, qui
les cache au compilateur, et pourquoi `retirer` est marquée
`#[inline(never)]` : le compilateur ne peut ni refuser ni précalculer le
débordement, et la démonstration montre ce qui se passe à l'exécution.

## Dire ce que l'on veut

Les types entiers offrent quatre familles de méthodes, qui disent ce qui doit
arriver en cas de débordement, quel que soit le profil :

| Méthode | `0_u32.…(1)` | Quand s'en servir |
|---|---|---|
| `checked_sub` | `None` | le débordement est une erreur à traiter : le stock ne suffit pas |
| `saturating_sub` | `0` | la valeur s'arrête à la borne : une remise ne rend pas un prix négatif |
| `wrapping_sub` | `4294967295` | le tour du type est voulu : sommes de contrôle, hachage |
| `overflowing_sub` | `(4294967295, true)` | le résultat du tour, et l'indication du débordement |

La version vérifiée du stock rend un `Option` :

```rust
pub fn retirer_verifie(stock: u32, quantite: u32) -> Option<u32> {
    stock.checked_sub(quantite)
}
```

`None` oblige l'appelant à décider : refuser la commande, la mettre en
attente de réassort. Le compilateur ne laisse pas utiliser le résultat
sans traiter ce cas (chapitre II.6).

## Garder les contrôles en `release` ?

Le profil se règle dans le `Cargo.toml` :

```toml
[profile.release]
overflow-checks = true
```

Le script mesure ce que coûte ce réglage. Deux programmes sont compilés deux
fois en `release`, sans puis avec les contrôles. Le premier,
[`src/bin/cout.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/variables/src/bin/cout.rs),
ne fait qu'une boucle de 100 millions d'additions : c'est le pire cas. Le
second est le programme `rapport` du
[chapitre I.6](../../../decouvrir/outils-cargo/), un calcul plus varié.

```text
== 4. le coût des contrôles en release
-- cout : boucle de 100 000 000 additions
   sans contrôle : somme 299993251, meilleur de 5 passages : 18.4 ms
   avec contrôle : somme 299993251, meilleur de 5 passages : 31.1 ms
   sans contrôle : somme 299993251, meilleur de 5 passages : 18.2 ms
   avec contrôle : somme 299993251, meilleur de 5 passages : 34.4 ms
   sans contrôle : somme 299993251, meilleur de 5 passages : 20.3 ms
   avec contrôle : somme 299993251, meilleur de 5 passages : 31.1 ms
-- rapport (chapitre I.6) : 2 000 000 commandes
   sans contrôle : calcul : 0.24 s
   avec contrôle : calcul : 0.22 s
   sans contrôle : calcul : 0.21 s
   avec contrôle : calcul : 0.22 s
   sans contrôle : calcul : 0.22 s
   avec contrôle : calcul : 0.22 s
```

| Programme | Sans contrôle | Avec contrôle | Écart |
|---|---|---|---|
| boucle d'additions (médiane) | 18,4 ms | 31,1 ms | × 1,7 |
| `rapport` (médiane) | 0,22 s | 0,22 s | aucun mesurable |

Sur la boucle, les contrôles coûtent 70 %. Sans eux, le compilateur peut
probablement additionner plusieurs quantités à la fois avec les instructions
vectorielles du processeur. Avec eux, il doit garder l'ordre des additions,
pour paniquer à la bonne. Sur `rapport`, l'écart disparaît dans le bruit de
mesure : le temps passe ailleurs, dans les calculs décimaux et les tables.

Garder les contrôles en `release` est donc un choix raisonnable pour un
programme de gestion, où une panique vaut mieux qu'un stock faux. Pour une
boucle de calcul intensif, mieux vaut mesurer d'abord.

## Ce qu'il faut retenir du chapitre

- **Une liaison est immuable par défaut.** `mut` signale ce qui change ; le
  reste se lit sans suivre de modifications.
- **Le masquage n'est pas une modification.** Il crée une nouvelle liaison,
  éventuellement d'un autre type, et rend l'ancienne inaccessible.
- **Aucune conversion implicite.** `as` ne peut pas échouer et perd de
  l'information sans le dire ; `TryFrom` rend une erreur ; `From` ne perd
  jamais rien.
- **L'inférence s'arrête aux signatures.** Le compilateur devine les types
  dans une fonction, jamais ceux de ses paramètres ni de son résultat.
- **Le débordement est défini, mais différent selon le profil.** Panique en
  `dev`, tour du type en `release`. Le traiter dans le code avec
  `checked_`, `saturating_` ou `wrapping_`, ou garder `overflow-checks` en
  `release` après avoir mesuré.
