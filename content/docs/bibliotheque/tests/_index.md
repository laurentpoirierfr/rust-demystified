---
title: "III.8 Les tests"
bookCollapseSection: true
weight: 8
---

# Chapitre III.8 — Les tests

En Rust, les tests sont dans le langage et dans Cargo : `#[test]` marque
une fonction de test, `cargo test` les compile et les lance, en parallèle,
sans bibliothèque à choisir. Les exemples de la documentation sont compilés
et exécutés eux aussi. Pour le reste, l'écosystème complète : **proptest**
pour les tests de propriétés, **criterion** pour les bancs d'essai,
**testcontainers** pour une vraie base de données.

Le compilateur garantit déjà beaucoup : pas de `null`, pas de course de
données, des erreurs qu'on ne peut ignorer. Les tests portent donc sur ce
qu'il ne voit pas : les **règles métier**, les **limites** des valeurs, et
ce qui se passe **hors du processus**.

## Le fil rouge : le total du panier

Une fonction de vingt lignes calcule le total d'un panier, remise comprise.
Ses exemples passent. Mais la quantité vient du client, qui peut écrire
n'importe quel entier, et la remise d'un formulaire du back-office.

| Ce qu'on mesure | Résultat |
|---|---|
| 256 paniers au hasard, version naïve | aucun défaut trouvé |
| les mêmes, avec les valeurs extrêmes | débordement en debug, total 50 fois trop bas en release |
| lire puis écrire le stock, sur PostgreSQL 18 | 2 commandes pour 1 moulin |
| total vérifié contre naïf, 10 lignes | 15,6 ns contre 5,5 ns |

## Plan du chapitre

1. [Tests unitaires et doctests](unitaires/) : `#[test]`, des tables de
   cas, les exemples de la documentation exécutés.
2. [Des propriétés plutôt que des exemples](proprietes/) : proptest, un
   oracle, la réduction au cas minimal, les valeurs extrêmes.
3. [Une vraie base, et un banc d'essai](integration/) : PostgreSQL lancé
   par testcontainers, le dernier moulin, criterion.
