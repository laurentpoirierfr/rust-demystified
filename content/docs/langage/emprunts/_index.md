---
title: "II.4 Les emprunts"
bookCollapseSection: true
weight: 4
---

# Chapitre II.4 — Les emprunts

Avec la seule possession du [chapitre II.3](../possession/), afficher le
total du panier le ferait passer à la fonction d'affichage, et il faudrait
qu'elle le rende. Les **emprunts** (*borrowing*) permettent de prêter une
valeur sans la donner : une **référence** `&T` pour la lire, `&mut T` pour la
modifier. Le propriétaire la récupère à la fin du prêt.

Une seule règle encadre les prêts, et le compilateur la vérifie partout :

> À tout moment, une valeur a **soit** autant de lecteurs que l'on veut,
> **soit** un seul écrivain. Jamais les deux.

Cette règle interdit à la compilation deux familles de bugs : modifier une
collection pendant qu'on la parcourt, et modifier une valeur depuis deux fils
d'exécution à la fois, le **data race**.

## Le fil rouge : le stock partagé

Huit fils d'exécution traitent chacun 12 500 commandes et retirent un article
du même stock de 100 000. Il doit rester 0.

| Langage | Ce qui se passe |
|---|---|
| Go, sans protection | compilé sans erreur ; il reste de 39 572 à 60 949 articles selon l'exécution |
| Go, une map partagée | `fatal error: concurrent map writes`, à l'exécution |
| Rust, sans protection | refusé à la compilation : E0499 |
| Rust, compteur atomique | 0, à chaque exécution |

## Plan du chapitre

1. [Lire et modifier sans prendre](references/) : `&T` et `&mut T`, ce
   qu'est une référence, une référence rendue par une fonction.
2. [La règle des emprunts](regle/) : modifier pendant un parcours (E0502),
   deux écrivains (E0499), et la fin d'un emprunt.
3. [Le data race](concurrence/) : le stock partagé en Go et en Rust, et ce
   que la règle empêche, ou pas.
