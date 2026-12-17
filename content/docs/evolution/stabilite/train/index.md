---
title: "IV.1.2 Le train de six semaines"
weight: 2
---

# IV.1.2 Le train de six semaines

## Trois canaux

Le compilateur est publié sur trois **canaux** :

| Canal | Publié | Contient |
|---|---|---|
| nightly | chaque nuit | tout, y compris les fonctionnalités instables |
| beta | toutes les six semaines | la future stable, en test |
| stable | toutes les six semaines | ce qui a passé six semaines de beta |

Toutes les six semaines, nightly devient beta, et beta devient stable : un
**train** part, qu'une fonctionnalité soit prête ou non. Ce qui n'est pas
prêt prendra le suivant. Il n'y a donc jamais de grande version attendue
des années, ni de raison de presser une fonctionnalité inachevée.

## Mesuré sur les compilateurs installés

Le programme `train` calcule la date prévue de chaque version (Rust 1.0 le
15 mai 2015, puis six semaines par version) et la compare à la date du
compilateur installé
([`src/bin/train.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/evolution/src/bin/train.rs)).
Sortie du script [`demo.sh`](../promesse/demo.sh) :
[`resultats.txt`](resultats.txt).

```text
== 2. le train de six semaines
-- cargo run --bin train -- 1.0.0=2015-05-13 1.12.0=2016-09-23 1.13.0=2016-11-07 1.100.1=2026-11-25
   version    prévue (1.0 + n × 6 semaines)   compilateur   écart
   1.0.0      2015-05-15                      2015-05-13    -2 j
   1.12.0     2016-09-30                      2016-09-23    -7 j
   1.13.0     2016-11-11                      2016-11-07    -4 j
   1.100.1    2026-11-13                      2026-11-25    +12 j
   de 1.0 à 1.100 : 100 versions en 4214 jours, 42.1 jours chacune
```

La date d'un compilateur est celle de son dernier commit, quelques jours
avant la publication. 1.100.1 est une version corrective, publiée après
1.100.0. Onze ans et demi plus tard, le calendrier n'a pas dérivé de deux
semaines : **42,1 jours par version**.

## Les fonctionnalités instables

Une fonctionnalité nouvelle arrive d'abord sur nightly, derrière une
**porte** (`#![feature(…)]`). On l'essaie, on la critique, on la change,
sans rien promettre. Les blocs `try`, par exemple, existent sur nightly
depuis 2017
([`temoins/porte.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/evolution/temoins/porte.rs)) :

```text
-- rustc 1.100.1 (20ddd0171 2026-11-25)
-- rustc +stable --edition 2024 temoins/porte.rs
error[E0554]: `#![feature]` may not be used on the stable release channel
 --> temoins/porte.rs:2:1
  |
2 | #![feature(try_blocks)]
  | ^^^^^^^^^^^^^^^^^^^^^^^
…
-- rustc 1.102.0-nightly (09a4ad6b6 2026-12-16)
-- rustc +nightly --edition 2024 temoins/porte.rs
-- ./prog
Ok(3690)
```

Le compilateur stable refuse toute porte : c'est ce qui rend la promesse
tenable. Une crate qui compile sur stable n'utilise que du stable, donc rien
qui puisse changer. Quand une fonctionnalité est jugée prête, une
**stabilisation** retire la porte, et la fonctionnalité prend le prochain
train : six à douze semaines plus tard, elle est sur stable.

Certaines attendent longtemps : le type `!` (« never ») est resté derrière sa
porte de 2016 à Rust 1.100 (chapitre IV.5). Rien ne force une
stabilisation, et c'est voulu.

> [!NOTE]
> La date du nightly change chaque nuit : la sortie de ce script en dépend.
> Le compilateur stable, lui, est celui du chapitre (1.100.1).
