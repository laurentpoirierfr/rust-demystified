---
title: "II.9 Les génériques"
bookCollapseSection: true
weight: 9
---

# Chapitre II.9 — Les génériques

Une fonction ou un type **générique** est écrit une fois pour toute une
famille de types : `Vec<T>` range des `u32` comme des commandes. Les
**contraintes** disent ce que le code attend de `T` : qu'il soit comparable,
affichable, ou qu'il implémente un trait du projet. Le compilateur vérifie le
code générique une seule fois, avec ces contraintes, puis le **copie** pour
chaque type utilisé : c'est la **monomorphisation**. Chaque copie est aussi
rapide que du code écrit à la main pour ce type ; en échange, le binaire et
le temps de compilation grandissent.

## Le fil rouge : un dépôt pour les produits et les clients

Les produits et les clients se rangent, se cherchent et se filtrent de la
même façon. Un seul `Depot<T>` sert aux deux. Des identifiants typés,
`Id<Produit>` et `Id<Client>`, empêchent de chercher un client avec le
numéro d'un produit, sans coûter un octet de plus qu'un `u32`.

| 60 types, une fonction de résumé | Générique | `dyn` |
|---|---|---|
| copies de la fonction dans le binaire | 60 | 1 |
| taille du binaire | 603 104 octets | 479 432 octets |
| compilation | 2,3 s | 0,3 s |

## Plan du chapitre

1. [Fonctions et types génériques](fonctions/) : `plus_grand<T>`,
   `Depot<T>`, le refus d'un `T` sans contrainte.
2. [Contraintes, `where` et types fantômes](contraintes/) : blocs `impl`
   conditionnels, constantes associées, identifiants typés.
3. [La monomorphisation](monomorphisation/) : une copie par type, mesurée
   en octets et en secondes.
