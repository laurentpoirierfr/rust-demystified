---
title: "I.6.1 Construire"
weight: 1
---

# I.6.1 Construire

## Quatre façons de compiler

| Commande | Ce qu'elle produit | Quand s'en servir |
|---|---|---|
| `cargo check` | rien d'exécutable : vérifie les types et l'emprunt | pendant l'écriture, à chaque sauvegarde |
| `cargo build` | `target/debug/`, profil `dev` | pour lancer et déboguer |
| `cargo build --release` | `target/release/`, profil `release` | pour mesurer et livrer |
| `cargo run` | compile si besoin, puis lance | au quotidien ; `--release` et `-p` s'y ajoutent |

Les arguments après `--` vont au programme, pas à Cargo :
`cargo run --release -p rapport -- 1000 --json`.

## Les profils, mesurés

Un **profil** est un jeu de réglages du compilateur. `dev` et `release` sont
prédéfinis. L'espace de travail du chapitre en ajoute un troisième,
`distribution`, dans son [`Cargo.toml`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/outils-cargo/Cargo.toml) :

```toml
[profile.distribution]
inherits = "release"
lto = "fat"
codegen-units = 1
strip = true
panic = "abort"
```

- `lto = "fat"` : l'optimisation se fait sur tout le programme, dépendances
  comprises, et non crate par crate ;
- `codegen-units = 1` : une seule unité de génération de code, plus lente à
  compiler, mieux optimisée ;
- `strip = true` : sans les symboles ;
- `panic = "abort"` : une panique arrête le programme sur-le-champ, sans
  dérouler la pile, ce qui retire le code de déroulement.

Le script [`demo.sh`](demo.sh) copie l'espace de travail dans un dossier
temporaire, avec son `Cargo.lock`, puis compile chaque profil depuis zéro.
Les dépendances sont téléchargées avant la mesure. Sortie :
[`resultats.txt`](resultats.txt).

```text
== cargo 1.100.1 (3acc79c0c 2026-11-05), 16 fils, Intel(R) Core(TM) i9-9880H CPU @ 2.30GHz

== 1. construire : check, dev, release, distribution (depuis zéro)
-- cargo check
   8 paquets compilés ou vérifiés · Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.59s
-- cargo build
   8 paquets compilés ou vérifiés · Finished `dev` profile [unoptimized + debuginfo] target(s) in 2.01s
-- cargo build --release
   8 paquets compilés ou vérifiés · Finished `release` profile [optimized] target(s) in 2.73s
-- cargo build --profile distribution
   8 paquets compilés ou vérifiés · Finished `distribution` profile [optimized] target(s) in 4.93s
-- taille de rapport
   debug           6085 Kio
   release          501 Kio
   distribution     330 Kio
```

Huit paquets : les deux de l'espace de travail et six dépendances. Sur quatre
exécutions du script, les temps de compilation ont varié d'environ 10 %
(de 2,73 s à 3,12 s pour `release`, par exemple). Le classement, lui, n'a pas
bougé.

- `cargo check` gagne un cinquième du temps de `cargo build`. L'écart grandit avec
  la taille du projet, car la génération de code machine en est la partie la
  plus lente.
- Le binaire `dev` pèse 6 Mio : il porte les informations de débogage. Le
  profil `release` les retire par défaut, mais garde les noms des fonctions,
  utiles dans une trace de panique.
- `distribution` compile presque deux fois plus longtemps que `release` pour
  un binaire d'un tiers plus petit.

```text
== 2. exécuter : 2 000 000 commandes, 3 passages par profil
2000000 commandes
  accessoire      12163543.80 €
  café            28518068.10 €
  matériel        89164332.80 €
  thé             18582717.00 €
  total          148428661.70 €
   debug         1.25 s 1.29 s 1.29 s
   release       0.22 s 0.22 s 0.22 s
   distribution  0.19 s 0.20 s 0.20 s
```

La graine est fixe : chaque passage calcule les mêmes commandes. Le
programme `dev` est **six fois plus lent** que le programme `release`. Le
profil `distribution` gagne encore 10 %. Cela vient probablement de
l'optimisation de tout le programme, qui peut intégrer le code de
`rust_decimal` dans celui du rapport ; la mesure ne le prouve pas.

> [!WARNING]
> On ne mesure jamais un programme Rust compilé en `dev`. Un écart de 6 contre
> 1 n'a rien d'exceptionnel ; sur du code fait de petites fonctions et
> d'itérateurs, il dépasse souvent 10 contre 1. Une plainte « Rust est lent »
> vient souvent d'un `cargo run` sans `--release`.

## La recompilation incrémentale

Cargo garde dans `target/` tout ce qu'il a déjà compilé. Il ne recompile un
paquet que si ses sources ou ses dépendances ont changé :

```text
== 3. recompiler après une modification
-- rapport/src/main.rs modifié : cargo build
   1 paquet compilé · Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.07s
-- noyau/src/lib.rs modifié : cargo build
   2 paquets compilés ou vérifiés · Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.10s
```

Modifier `rapport` ne recompile que `rapport`. Modifier `noyau` recompile
aussi `rapport`, qui en dépend. Les six dépendances externes ne sont jamais
recompilées. De plus, dans le profil `dev`, le compilateur réutilise à
l'intérieur même d'une crate les fonctions qui n'ont pas changé : c'est la
compilation **incrémentale**, désactivée en `release`.

`target/` peut peser plusieurs gigaoctets sur un gros projet. `cargo clean`
le vide, au prix d'une recompilation complète.
