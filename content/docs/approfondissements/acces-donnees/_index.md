---
title: "V.4 Accès aux données"
bookCollapseSection: true
weight: 4
---

# Chapitre V.4 — Accès aux données

Le [chapitre III.9](../../bibliotheque/horizon/base/) a présenté sqlx :
des requêtes SQL écrites à la main, des paramètres liés, une transaction.
Les types y étaient vérifiés **à l'exécution**. Ce chapitre va plus loin,
sur les trois sujets qui font la différence dans un vrai projet :

- des requêtes **vérifiées à la compilation** contre le schéma, et la
  compilation sans base en CI ;
- des **migrations** versionnées, appliquées par le programme ;
- des **tests** sur une vraie base, isolés les uns des autres.

## Le fil rouge : le schéma qui bouge

La base de la boutique évolue à chaque version : une table de commandes,
une colonne de description, un index. Le code Rust doit suivre, et
l'équipe veut l'apprendre à la compilation plutôt qu'en production.

| Ce qu'on mesure | Résultat |
|---|---|
| colonne inconnue, type trop étroit, colonne nullable, `sum` en `numeric` | 4 refus à la compilation |
| compilation sans base, avec le cache `.sqlx` | réussie ; mais aussi avec un schéma périmé |
| une migration déjà appliquée, modifiée d'un caractère | refusée |
| une migration qui échoue | annulée en entier, schéma intact |
| 3 tests `#[sqlx::test]` | 3 bases neuves, supprimées après succès |

## Plan du chapitre

1. [Des requêtes vérifiées à la compilation](verifiees/) : `query!` et
   `query_as!`, ce qu'ils refusent, le cache hors ligne et son piège.
2. [Les migrations](migrations/) : `sqlx::migrate!`, la table
   `_sqlx_migrations`, une migration modifiée ou ratée, et les
   changements de schéma sans arrêt.
3. [Une base par test](tests/) : `#[sqlx::test]`, les fixtures, et la
   concurrence testée sur une vraie base.
