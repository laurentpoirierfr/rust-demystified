---
title: "V.8.3 Profils de compilation et banc d'essai"
weight: 3
---

# V.8.3 Profils de compilation et banc d'essai

## `dev`, `release` et au-delà

Cargo compile en profil `dev` par défaut : sans optimisation, pour
compiler vite et déboguer facilement. Le profil `release` optimise. On
peut en déclarer d'autres dans le `Cargo.toml` du workspace :

```toml
[profile.optimise]
inherits = "release"
lto = "fat"
codegen-units = 1
```

`lto = "fat"` optimise **entre les crates** au moment de l'édition de
liens (une fonction d'une dépendance peut être intégrée dans le code
appelant) ; `codegen-units = 1` compile chaque crate d'un bloc, pour plus
d'optimisations et une compilation plus lente. Le programme
[`chrono`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/profilage/src/bin/chrono.rs) mesure les deux versions dans chaque
profil. Sortie du script [`demo.sh`](../mesurer/demo.sh) :
[`resultats.txt`](resultats.txt).

```text
-- cargo run --profile <profil> --bin chrono
   dev        naif  154.5 ms   rapide   58.1 ms   binaire  21.8 Mo
   release    naif   72.9 ms   rapide    5.9 ms   binaire   2.9 Mo
   optimise   naif   45.4 ms   rapide    5.9 ms   binaire   2.1 Mo
```

Trois leçons :

- **ne jamais mesurer en `dev`**. Et l'écart n'est pas constant : 2 fois
  pour la version naïve, 10 fois pour la version corrigée. La bibliothèque
  standard est livrée **déjà compilée en release** : `to_lowercase` est
  rapide même en `dev`, alors que `memchr`, compilée avec le programme,
  ne l'est pas. Un profil `dev` peut donc désigner le mauvais coupable ;
- **la LTO aide parfois** : rien sur la version corrigée, qui passe son
  temps dans une boucle déjà optimisée ; nettement sur la version naïve,
  dont les appels vers la bibliothèque standard peuvent être intégrés.
  Ce passage a mesuré 72,9 ms en `release` ; les passages précédents, 56
  ms. Un chronomètre sur 20 essais est un premier indice, pas une preuve ;
- **le binaire rétrécit** : de 2,9 à 2,1 Mo, le code inutilisé étant
  retiré entre les crates.

Un correctif d'algorithme a gagné un facteur 10 ; la LTO, de 20 à 40 %
selon les passages, et seulement sur la version naïve.
On corrige d'abord le code, puis on règle le compilateur.

## La vérification avec criterion

Le chapitre III.8 a présenté criterion : il répète la mesure, estime un
intervalle de confiance, et signale les mesures aberrantes. C'est lui qui
tranche ([`benches/recherche.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/profilage/benches/recherche.rs)) :

```text
-- cargo bench --bench recherche
   recherche café/naif    time:   [58.687 ms 58.889 ms 59.096 ms]
   Found 2 outliers among 100 measurements (2.00%)
   recherche café/rapide  time:   [5.7196 ms 5.7786 ms 5.8365 ms]
```

Un facteur 10,2, avec des intervalles qui ne se recouvrent pas. Le banc
d'essai reste dans le dépôt : à la prochaine modification de la recherche,
criterion comparera avec la mesure précédente et signalera une régression.

## Ce qu'il faut retenir du chapitre

- **Mesurer avant d'optimiser** : l'intuition désignait l'expression
  régulière et le tri ; le profil a montré `to_lowercase`, à 80 %.
- **Profiler en release avec les symboles** : un profil qui hérite de
  `release` avec `debug = true` ; pprof quand `perf` n'est pas permis.
- **Lire les fonctions qu'on appelle**, pas le détail des feuilles : le
  code intégré brouille le sommet de la pile.
- **Compter les allocations** avec dhat : 200 078 par recherche, ramenées
  à 16 en précalculant et en cherchant sur place.
- **Ne jamais mesurer en `dev`** : l'écart avec `release` varie de 2 à 10
  selon le code.
- **Le code d'abord, le compilateur ensuite** : facteur 10 pour
  l'algorithme, 20 à 40 % pour la LTO, et seulement sur le code lent, et criterion pour le prouver.
