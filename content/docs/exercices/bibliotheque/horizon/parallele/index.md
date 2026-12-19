---
title: "VI.26.3 Des commandes de test, en parallèle"
weight: 3
---

# VI.26.3 Des commandes de test, en parallèle

*Reprend le chapitre [III.9 Tour d'horizon](../../../../bibliotheque/horizon/) · `StdRng`, graine, `par_iter`*

## L'énoncé

Écrire `commandes_de_test(n, graine)`, qui génère des commandes aléatoires mais reproductibles, puis `chiffre_affaires(commandes)` et `plus_grosse(commandes) -> Option<(usize, u64)>` avec rayon, et vérifier qu'elles donnent le même résultat qu'en séquence sur 100 000 commandes.

## Les tests à faire passer

Ils sont dans [`src/vi26_horizon/parallele.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/exercices/src/vi26_horizon/parallele.rs), sous la solution : écrire sa propre version dans un projet à part, avec ces tests, puis `cargo test`.

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reproductible() {
        assert_eq!(commandes_de_test(1000, 42), commandes_de_test(1000, 42));
        assert_ne!(commandes_de_test(1000, 42), commandes_de_test(1000, 43));
    }

    #[test]
    fn meme_resultat_qu_en_sequence() {
        let commandes = commandes_de_test(100_000, 7);
        let sequentiel: u64 = commandes.iter().map(|c| total(c)).sum();
        assert_eq!(chiffre_affaires(&commandes), sequentiel);
        let (i, t) = plus_grosse(&commandes).unwrap();
        assert_eq!(t, commandes.iter().map(|c| total(c)).max().unwrap());
        assert_eq!(i, commandes.iter().position(|c| total(c) == t).unwrap());
    }
}
```

{{% details title="Un indice" %}}
`StdRng::seed_from_u64(graine)` donne toujours la même suite. `par_iter()` remplace `iter()` ; `max_by_key` sur `(total, Reverse(indice))` départage les égalités par le plus petit indice.
{{% /details %}}

{{% details title="La solution" %}}
```rust
use rand::rngs::StdRng;
use rand::{RngExt, SeedableRng};
use rayon::prelude::*;

/// `n` commandes de test, chacune une liste de (prix, quantité). La même
/// graine donne toujours les mêmes commandes.
pub fn commandes_de_test(n: usize, graine: u64) -> Vec<Vec<(u64, u32)>> {
    let mut rng = StdRng::seed_from_u64(graine);
    (0..n)
        .map(|_| {
            let lignes = rng.random_range(1..=5);
            (0..lignes)
                .map(|_| (rng.random_range(100..=50_000), rng.random_range(1..=3)))
                .collect()
        })
        .collect()
}

fn total(commande: &[(u64, u32)]) -> u64 {
    commande.iter().map(|&(p, q)| p * q as u64).sum()
}

/// Le chiffre d'affaires, calculé sur tous les cœurs.
pub fn chiffre_affaires(commandes: &[Vec<(u64, u32)>]) -> u64 {
    commandes.par_iter().map(|c| total(c)).sum()
}

/// La commande la plus chère, en parallèle ; la première en cas d'égalité.
pub fn plus_grosse(commandes: &[Vec<(u64, u32)>]) -> Option<(usize, u64)> {
    commandes
        .par_iter()
        .enumerate()
        .map(|(i, c)| (i, total(c)))
        .max_by_key(|&(i, t)| (t, std::cmp::Reverse(i)))
}
```

Avec une graine fixe, les « données aléatoires » sont les mêmes à chaque exécution : un test qui échoue échoue toujours, et l'on peut le déboguer. La valeur des données dépend de la version de rand : un test ne doit pas les écrire en dur, seulement en vérifier les propriétés. rayon découpe le travail entre les cœurs et recombine les résultats partiels ; c'est correct parce que l'addition et le maximum sont associatifs. Pour `plus_grosse`, l'ordre de recombinaison n'est pas celui de la séquence : sans la clé `Reverse(i)`, deux commandes de même total pourraient donner l'une ou l'autre selon le découpage. Sur un travail aussi léger, le parallélisme gagne peu ; le chapitre III.9 mesure quand il paie.

Sortie du script [`demo.sh`](../ligne-de-commande/demo.sh) : [`resultats.txt`](resultats.txt).

```text
-- cargo test vi26_horizon::parallele::
   test vi26_horizon::parallele::tests::meme_resultat_qu_en_sequence ... ok
   test vi26_horizon::parallele::tests::reproductible ... ok
   test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; … filtered out; finished in …s
```
{{% /details %}}

## Ce qu'il faut retenir du chapitre

- clap tire l'aide, les valeurs par défaut et la validation d'une structure annotée ; `try_parse_from` teste la ligne de commande sans lancer de processus.
- Un motif regex se compile une fois (`LazyLock`) ; les groupes nommés et `\b` disent ce qu'on extrait et où le motif s'arrête.
- Une graine fixe rend les données de test reproductibles ; rayon parallélise un `iter()` en `par_iter()`, avec le même résultat qu'en séquence, si l'opération est associative.
