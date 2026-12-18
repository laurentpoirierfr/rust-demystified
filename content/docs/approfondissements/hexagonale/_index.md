---
title: "V.5 Architecture hexagonale"
bookCollapseSection: true
weight: 5
---

# Chapitre V.5 — Architecture hexagonale

L'**architecture hexagonale** (ou *ports et adaptateurs*, Alistair
Cockburn, 2005) sépare un service en deux cercles :

- au centre, le **domaine** : les règles métier, qui ne savent rien des
  technologies ;
- autour, les **adaptateurs** : HTTP, base de données, messagerie, qui
  traduisent le monde extérieur en appels du domaine, et inversement.

Entre les deux, des **ports** : des interfaces que le domaine définit selon
ses besoins, et que les adaptateurs implémentent. Les dépendances pointent
toutes vers le centre.

En Rust, un port est un trait, et la séparation peut être imposée par le
compilateur : il suffit de mettre le domaine dans une crate sans dépendance.

## Le fil rouge : passer une commande

La règle « réserver chaque ligne, et tout rendre si l'une manque » est la
même que la commande arrive par HTTP ou par un message, que le stock soit
dans PostgreSQL ou en mémoire. On veut la tester en microsecondes, sans
base, et être sûr que ce test dit vrai.

| Ce qu'on mesure | Résultat |
|---|---|
| dépendances de la crate du domaine | aucune (140 crates pour le service) |
| le domaine qui veut utiliser sqlx | refusé à la compilation (E0432) |
| le même scénario HTTP, adaptateurs en mémoire puis PostgreSQL | sorties identiques, 7 lignes sur 7 |
| un faux en mémoire qui oublie de vérifier le stock | repéré par les tests de contrat |

## Plan du chapitre

1. [Un domaine sans dépendance](domaine/) : le cas d'usage, les ports en
   traits, et ses tests sans exécuteur.
2. [Deux jeux d'adaptateurs](adaptateurs/) : mémoire, PostgreSQL, HTTP, et
   l'assemblage qui les choisit.
3. [Les tests de contrat](tests/) : une même suite contre chaque
   adaptateur, pour que les faux disent vrai.
