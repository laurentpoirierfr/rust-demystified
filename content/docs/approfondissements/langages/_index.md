---
title: "V.18 Rust et les autres langages"
bookCollapseSection: true
weight: 18
---

# Chapitre V.18 — Rust et les autres langages

On réécrit rarement un système entier en Rust. On y écrit plutôt le
morceau qui doit être rapide ou sûr, et le reste continue dans son
langage : le traitement de données en Python, la bibliothèque historique
en C++, le service en Go. Le chapitre II.17 a montré Rust appelant du C ;
celui-ci montre l'inverse, **les autres langages appelant Rust**, et ce que
coûte la frontière.

## Le fil rouge : les règles de prix, écrites une fois

Les règles de prix de la boutique (la remise, la validation des
références, le total du panier) sont recodées dans chaque équipe : le
script Python de la data, le module C++ des tarifs fournisseurs, le
service Go des commandes. Trois versions, trois façons de se tromper. On
les écrit une fois, dans une crate Rust ordinaire
([`boutique-tarif`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/langages/boutique-tarif/src/lib.rs)),
et chaque langage l'appelle.

| Langage | Outil | Un appel | Ce qu'il faut savoir |
|---|---|---|---|
| Python | PyO3, maturin | 68 ns | 14 ns par élément quand on passe la liste entière sans copie |
| C | cbindgen | 1,9 ns | la mémoire redevient manuelle : 192 octets perdus si on oublie de libérer |
| C++ | cxx | — | une signature fausse est refusée à la compilation ; les exceptions deviennent des `Result` |
| Go | cgo | 34 ns | 19 fois le coût d'un appel Go : appeler par lots |

## Plan du chapitre

1. [Python avec PyO3](python/) : un module natif, des exceptions, et le
   coût de la conversion.
2. [C et C++](c-cpp/) : une interface C générée, la propriété à la
   frontière, et cxx pour un C++ sûr des deux côtés.
3. [Go avec cgo](go/) : la même bibliothèque depuis Go, le prix d'un appel,
   et comment choisir.
