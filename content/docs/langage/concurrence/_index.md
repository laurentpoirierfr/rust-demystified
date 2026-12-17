---
title: "II.13 La concurrence"
bookCollapseSection: true
weight: 13
---

# Chapitre II.13 — La concurrence

Rust promet la **concurrence sans peur** (*fearless concurrency*) : un
programme qui compile n'a pas de **course aux données** (*data race*), ces
accès simultanés à une même mémoire dont l'un au moins écrit, qui
corrompent silencieusement les valeurs. Le [chapitre II.4](../emprunts/concurrence/)
en a montré une en Go, que seul le détecteur `-race` repérait à
l'exécution. En Rust, le compilateur la refuse.

Ce chapitre montre comment, avec les outils de la bibliothèque standard :
threads, `Arc` et `Mutex`, atomiques, canaux. Il montre aussi la limite de
la promesse : le compilateur empêche les courses aux données, pas les
**erreurs de logique** concurrente.

## Le fil rouge : le dernier moulin vendu deux fois

Il reste un moulin en stock. Huit clients cliquent sur « Payer » en même
temps. Chaque accès au stock est protégé par un verrou, et pourtant :

| 8 clients, 1 moulin, trois exécutions | Moulins vendus | Stock final |
|---|---|---|
| verrou pris pour lire, puis repris pour écrire | 8 | −7 |
| verrou tenu de la lecture à l'écriture | 1 | 0 |

## Plan du chapitre

1. [Lancer des threads](threads/) : `spawn` et `move`, `thread::scope`
   pour emprunter, E0373.
2. [Partager l'état : le dernier moulin](partage/) : `Arc`, `Mutex`, la
   transaction trop courte, `Send` et `Sync`.
3. [Canaux et compteurs](canaux/) : trois caisses et un préparateur, le
   canal borné, quatre façons de compter mesurées.
