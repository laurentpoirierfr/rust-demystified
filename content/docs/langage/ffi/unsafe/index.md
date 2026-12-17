---
title: "II.17.2 Écrire du code unsafe"
weight: 2
---

# II.17.2 Écrire du code `unsafe`

## Ce qu'autorise `unsafe`

Un bloc `unsafe` permet cinq opérations, et seulement celles-là :

1. déréférencer un pointeur brut (`*const T`, `*mut T`) ;
2. appeler une fonction `unsafe`, dont les fonctions C ;
3. lire ou modifier une variable `static mut` ;
4. implémenter un trait `unsafe` (comme `Send` ou `Sync` à la main) ;
5. accéder aux champs d'une `union`.

Tout le reste reste vérifié : les types, les emprunts des références
ordinaires, les durées de vie. Créer un pointeur brut est sûr ; c'est le
lire qui ne l'est pas.

## Une abstraction sûre

La bibliothèque standard est pleine de code `unsafe`, enveloppé dans des
fonctions sûres. `split_at_mut`, utilisée au chapitre II.13 pour écrire en
parallèle, en est un exemple : rendre deux `&mut` vers la même tranche est
impossible à exprimer avec les règles d'emprunt, même si les deux parts ne
se chevauchent pas. Sa réécriture
([`src/sur.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/ffi/src/sur.rs)) :

```rust
pub fn separer_mut(tranche: &mut [u32], milieu: usize) -> (&mut [u32], &mut [u32]) {
    let longueur = tranche.len();
    // La vérification qui rend la suite sûre : sans elle, la seconde part
    // déborderait de la tranche.
    assert!(milieu <= longueur, "milieu {milieu} au-delà de {longueur}");
    let debut = tranche.as_mut_ptr();
    // SAFETY : [0, milieu) et [milieu, longueur) sont dans la tranche
    // (assert ci-dessus) et ne se chevauchent pas ; les deux emprunts
    // rendus ont la durée de vie de `tranche`, qui reste empruntée.
    unsafe {
        (
            std::slice::from_raw_parts_mut(debut, milieu),
            std::slice::from_raw_parts_mut(debut.add(milieu), longueur - milieu),
        )
    }
}
```

Trois règles font une bonne abstraction :

- **la fonction est sûre pour tout appel** : quel que soit `milieu`, elle
  panique ou rend un résultat correct. C'est l'`assert!` qui l'assure ;
  sans lui, `separer_mut(&mut prix, 10)` lirait hors de la tranche, depuis
  du code sans `unsafe`.
- **le bloc `unsafe` est petit**, et un commentaire `SAFETY` dit pourquoi
  il est correct. La revue de code se concentre là.
- **la signature porte les garanties** : les deux tranches rendues
  empruntent `tranche`, et le contrôle d'emprunt reprend la main pour
  l'appelant.

Sortie du script [`demo.sh`](../appeler-c/demo.sh) :
[`resultats.txt`](resultats.txt).

```text
== 2. écrire du code unsafe
-- cargo run --release --bin bornes
-- separer_mut : [3390, 790, 2450, 25]
```

## Une fonction `unsafe`

Quand la condition ne peut pas être vérifiée dans la fonction, elle passe
à l'appelant : la fonction est marquée `unsafe fn`, et sa documentation dit
ce que l'appelant doit garantir, dans une section `# Safety`.

```rust
pub unsafe fn somme_indexee_sans_verification(montants: &[u32], positions: &[usize]) -> u64 {
    positions
        .iter()
        // SAFETY : garanti par l'appelant (voir # Safety).
        .map(|&i| unsafe { *montants.get_unchecked(i) } as u64)
        .sum()
}
```

`get_unchecked` lit sans vérifier la borne. Ce que l'on gagne, mesuré sur
10 millions de lectures à des positions aléatoires, deux exécutions :

```text
-- 10 000 000 de lectures à des positions aléatoires
   montants[i]                total 49763163973 ·  17.9 ms
   get_unchecked(i)           total 49763163973 ·  17.0 ms
-- cargo run --release --bin bornes
-- separer_mut : [3390, 790, 2450, 25]
-- 10 000 000 de lectures à des positions aléatoires
   montants[i]                total 49763163973 ·  17.7 ms
   get_unchecked(i)           total 49763163973 ·  17.0 ms
```

Environ 5 %. La vérification est une comparaison et un saut que le
processeur prédit toujours juste ; le temps est dans les accès à la
mémoire, à des positions aléatoires. Le gain ne justifie presque jamais le
risque. Le chapitre II.10 a montré l'autre voie : les itérateurs, qui ne
vérifient pas les bornes, sans `unsafe`.

> [!IMPORTANT]
> Avant d'écrire `unsafe` : chercher une fonction de la bibliothèque
> standard ou d'une crate éprouvée qui le fait déjà, mesurer le gain, et
> faire passer les tests sous Miri.
