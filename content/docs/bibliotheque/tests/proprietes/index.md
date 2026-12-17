---
title: "III.8.2 Des propriétés plutôt que des exemples"
weight: 2
---

# III.8.2 Des propriétés plutôt que des exemples

## Deux fonctions, mêmes exemples

```rust
/// La première version : juste sur tous les exemples écrits à la main.
pub fn total_naif(lignes: &[Ligne], remise_pourcent: u8) -> u64 {
    let brut: u64 = lignes
        .iter()
        .map(|l| l.prix_centimes * l.quantite as u64)
        .sum();
    brut * (100 - remise_pourcent as u64) / 100
}
```

La version naïve passe les exemples de la page précédente. Un test
d'exemple vérifie les cas auxquels on a pensé. Un **test de propriété**
énonce une règle vraie pour **toutes** les entrées, et la vérifie sur des
centaines d'entrées tirées au hasard.

## Des propriétés du total

([`tests/proprietes.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/tests-boutique/tests/proprietes.rs))
Une **stratégie** décrit les entrées : jusqu'à 10 lignes, des prix jusqu'à
100 000 €, une quantité quelconque, puisque c'est le client qui la choisit.

```rust
fn panier() -> impl Strategy<Value = Vec<Ligne>> {
    let ligne = (0..=10_000_000_u64, any::<u32>()).prop_map(|(prix_centimes, quantite)| Ligne {
        prix_centimes,
        quantite,
    });
    proptest::collection::vec(ligne, 0..=10)
}
```

Les propriétés :

- **le total ne panique jamais**, quelle que soit la remise ;
- **le total est égal à un oracle** : le même calcul en `u128`, lent mais
  évident, ou `Debordement` s'il ne tient pas dans un `u64` ;
- **une remise ne fait jamais payer plus** ;
- **une remise de plus de 100 % est refusée**.

```rust
    #[test]
    fn egal_a_l_oracle(lignes in panier_extremes(), remise in 0..=100_u8) {
        match oracle(&lignes, remise) {
            Some(attendu) => prop_assert_eq!(total(&lignes, remise), Ok(attendu)),
            None => prop_assert_eq!(total(&lignes, remise), Err(ErreurTotal::Debordement)),
        }
    }
```

La graine du générateur est fixée (`RngSeed::Fixed`), pour une
démonstration reproductible ; par défaut, elle change à chaque exécution, et
proptest enregistre les échecs dans un fichier pour les rejouer. Sortie du
script [`demo.sh`](../unitaires/demo.sh) : [`resultats.txt`](resultats.txt).

```text
== 2. propriétés avec proptest
-- cargo test --test proprietes -- --test-threads=1
running 6 tests
test egal_a_l_oracle ... ok
test naif_egal_a_l_oracle ... ignored, montre l'échec de la version naïve
test naif_egal_a_l_oracle_extremes ... ignored, montre l'échec de la version naïve
test naif_ne_panique_jamais ... ignored, montre l'échec de la version naïve
test remise_invalide_refusee ... ok
test une_remise_ne_fait_jamais_payer_plus ... ok
```

La version vérifiée passe. Les trois tests de la version naïve sont marqués
`#[ignore]`, pour que la suite reste verte ; on les lance avec `--ignored`.

## La version naïve, en debug

```text
-- cargo test  --test proprietes -- --ignored --test-threads=1
running 3 tests
test naif_egal_a_l_oracle ... ok
test naif_egal_a_l_oracle_extremes ... FAILED
test naif_ne_panique_jamais ... FAILED
…
---- naif_ne_panique_jamais stdout ----
…
Test failed: attempt to subtract with overflow.
minimal failing input: lignes = [], remise = 101
	successes: 0
```

Dès le premier tirage, une remise au-delà de 100 fait déborder
`100 - remise` : en debug, Rust vérifie les débordements et panique. Le cas
a été **réduit** : proptest a cherché, à partir du premier échec, l'entrée
la plus simple qui échoue encore, un panier vide et la plus petite remise
fautive. C'est ce qui rend le test de propriété utilisable : le cas signalé
se lit d'un coup d'œil.

Mais `naif_egal_a_l_oracle` **passe**. Avec des quantités tirées
uniformément, 256 paniers n'atteignent jamais un débordement, qui exige
plusieurs lignes chères à des milliards d'exemplaires. Un client
malveillant, lui, choisit ses valeurs. La stratégie `panier_extremes` ajoute
les extrêmes (`u32::MAX`, 0, le prix maximal) aux tirages :

```rust
    let prix = prop_oneof![0..=10_000_000_u64, Just(10_000_000)];
    let quantite = prop_oneof![any::<u32>(), Just(u32::MAX), Just(0)];
```

```text
---- naif_egal_a_l_oracle_extremes stdout ----
…
Test failed: attempt to multiply with overflow.
minimal failing input: lignes = [
…
], remise = 0
	successes: 9
```

Dixième tirage : la multiplication déborde. Le cas réduit compte cinq lignes
de 100 000 € à plus de trois milliards d'exemplaires.

## La même, en release

En release, Rust ne vérifie pas les débordements : l'arithmétique
**boucle** modulo 2⁶⁴, sans panique.

```text
-- cargo test --release --test proprietes -- --ignored --test-threads=1
running 3 tests
test naif_egal_a_l_oracle ... ok
test naif_egal_a_l_oracle_extremes ... FAILED
test naif_ne_panique_jamais ... ok
…
Test failed: assertion failed: `(left == right)` 
  left: `Some(3764641654060623)`,
 right: `Some(188232082391156140)` at tests-boutique/tests/proprietes.rs:66.
```

Plus de panique : `naif_ne_panique_jamais` passe, et la remise de 101 %
produit un total absurde sans le dire. Pour le panier extrême, le total brut
tient dans un `u64`, mais `brut × 100` non : la version naïve facture
**cinquante fois moins** que le dû. En production, cette commande aurait été
acceptée.

La version vérifiée utilise `checked_mul` et `checked_add`, qui rendent
`None` au lieu de déborder, et un `u128` pour le produit par la remise
(chapitre II.1, et II.7 pour l'erreur). Seule une propriété contre un oracle,
nourrie de valeurs extrêmes, a trouvé le défaut ; aucun exemple écrit à la
main ne l'aurait fait.
