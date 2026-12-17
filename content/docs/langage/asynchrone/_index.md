---
title: "II.14 La programmation asynchrone"
bookCollapseSection: true
weight: 14
---

# Chapitre II.14 — La programmation asynchrone

Un serveur web passe l'essentiel de son temps à **attendre** : la base de
données, un service distant, le serveur de messagerie. Un thread par
attente coûte cher : de la mémoire pour sa pile, du temps pour le noyau qui
le planifie. Go résout le problème avec les goroutines, intégrées au
langage et à son environnement d'exécution. Rust le résout avec
`async`/`await`, intégrés au langage, mais **sans environnement
d'exécution** : l'exécuteur est une bibliothèque, que l'on choisit. Le
plus répandu est **Tokio**.

Une fonction `async` ne s'exécute pas quand on l'appelle : elle rend une
**future**, une valeur qui représente un calcul à faire. Le calcul n'avance
que si un exécuteur l'interroge (`poll`), et il rend la main à chaque
`.await` qui doit attendre. Des milliers de futures partagent ainsi
quelques threads.

## Le fil rouge : mille e-mails de confirmation

Après une vente flash, mille commandes attendent leur e-mail de
confirmation. Le serveur de messagerie met 20 ms à répondre.

| Mille attentes | Temps | Mémoire |
|---|---|---|
| 100 e-mails, un par un | 2,1 s | |
| 1 000 e-mails, 1 000 tâches | 24 ms | |
| 10 000 threads qui attendent 100 ms | 361 à 379 ms | + 90 Mio |
| 10 000 tâches qui attendent 100 ms | 124 à 125 ms | + 4 Mio |

## Plan du chapitre

1. [Des futures paresseuses](futures/) : une future ne fait rien seule,
   `poll` et `Waker`, un exécuteur écrit en trente lignes.
2. [Mille e-mails : combiner les futures](combiner/) : la boucle d'`await`,
   les tâches, `join!`, `select!` et l'expiration.
3. [Threads ou tâches](threads-ou-taches/) : 10 000 attentes mesurées,
   les verrous à travers un `.await`, quand choisir l'un ou l'autre.
