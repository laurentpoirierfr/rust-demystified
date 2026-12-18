---
title: "V.8.1 Où passe le temps"
weight: 1
---

# V.8.1 Où passe le temps

## La recherche, première version

```rust
pub fn rechercher_naif<'a>(produits: &'a [Produit], requete: &str) -> Vec<&'a Produit> {
    let motif = regex::Regex::new(&regex::escape(&requete.to_lowercase())).unwrap();
    let mut trouves: Vec<(usize, &Produit)> = produits
        .iter()
        .filter_map(|p| {
            let texte = format!("{} {}", p.nom, p.description).to_lowercase();
            let n = motif.find_iter(&texte).count();
            (n > 0).then_some((n, p))
        })
        .collect();
    trouves.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.reference.cmp(&b.1.reference)));
    trouves.into_iter().take(10).map(|(_, p)| p).collect()
}
```

Rien de choquant à la lecture ([`src/lib.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/profilage/src/lib.rs)). On
pourrait soupçonner l'expression régulière, ou le tri complet. Avant de
réécrire quoi que ce soit, on **mesure**.

## Profiler par échantillonnage

Un profileur par **échantillonnage** interrompt le programme à intervalle
régulier (ici 997 fois par seconde, un nombre premier pour ne pas battre
au rythme d'une boucle) et note la pile d'appels. Une fonction présente dans
80 % des échantillons occupe 80 % du temps. Le programme n'est presque pas
ralenti, et on le profile tel qu'il tourne en production, optimisé.

Sous Linux, l'outil habituel est `perf` (avec `cargo flamegraph`), mais
il demande souvent des droits que la machine n'accorde pas
(`perf_event_paranoid`). La crate **pprof** échantillonne depuis
l'intérieur du programme, par un signal, sans droits particuliers
([`src/bin/profil.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/profilage/src/bin/profil.rs)) :

```rust
    let garde = pprof::ProfilerGuardBuilder::default()
        .frequency(997)
```

Il faut les **symboles** dans un binaire optimisé : un profil de
compilation dédié, qui hérite de `release` et ajoute `debug = true`, sans
rien changer au code généré. Sortie du script [`demo.sh`](demo.sh) :
[`resultats.txt`](resultats.txt).

```text
-- cargo run --profile profilage --bin profil naif (deux passages)
-- naif : 100 recherches en 6.42 s, 1000 résultats, 5083 échantillons
…
   en tout (n'importe où dans la pile)
   100.0 %  rechercher_naif
    80.4 %  <str>::to_lowercase
```

80 % du temps dans `to_lowercase` : la conversion en minuscules de 50 000
textes, **à chaque recherche**, alors qu'ils ne changent jamais. Ni
l'expression régulière, ni le tri : l'intuition se trompait.

## Le graphe de flammes

Le même profil, dessiné : chaque case est une fonction, sa largeur est sa
part du temps, et les fonctions qu'elle appelle sont posées dessus. On
cherche les cases larges ; le graphe s'ouvre dans le navigateur, et chaque
case se survole et se clique.

![Graphe de flammes de la version naïve](flammes-naif.svg)

[Version naïve](flammes-naif.svg), [version corrigée](flammes-rapide.svg).
La large barre `<str>::to_lowercase` saute aux yeux.

## Se méfier du sommet de la pile

Deux passages du **même binaire** :

```text
   en propre (sommet de la pile)
    67.1 %  <iter::CharIndices as iterator::Iterator>::next
    11.9 %  <char>::is_ascii_uppercase
```

```text
   en propre (sommet de la pile)
    66.4 %  <vec::Vec<u8>>::set_len
    12.0 %  to_lower
```

Les fonctions « en propre » changent d'un passage à l'autre : le
compilateur a **intégré** (inlined) le décodage UTF-8, l'ajout dans la
chaîne et la conversion dans `to_lowercase`, et une même instruction
machine peut se rattacher à plusieurs d'entre elles. Le total de
`to_lowercase`, lui, ne bouge pas : 80,4 % puis 79,7 %. Dans un binaire
optimisé, on lit les fonctions **qu'on a écrites ou appelées**, pas le
détail des feuilles.

## Après correction

La version corrigée (page suivante) :

```text
-- rapide : 100 recherches en 0.68 s, 1000 résultats, 456 échantillons
…
   en tout (n'importe où dans la pile)
   100.0 %  rechercher
    82.0 %  <memmem::FindIter as iterator::Iterator>::count
```

```text
    67.3 %  <packedpair::Finder<__m256i>>::find_in_chunk
```

Neuf fois plus rapide, et le temps est maintenant là où il doit être : dans
la recherche du mot elle-même. `__m256i` est un registre AVX2 de 32
octets : la crate `memchr` compare 32 caractères par instruction. Le
profil dit aussi quand **s'arrêter** : il ne reste rien de gros à gagner.
