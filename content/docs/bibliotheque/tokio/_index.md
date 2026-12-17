---
title: "III.5 Tokio"
bookCollapseSection: true
weight: 5
---

# Chapitre III.5 — Tokio

Le [chapitre II.14](../../langage/asynchrone/) a montré `async` et `.await` :
une fonction asynchrone rend un futur, qui ne fait rien tant qu'un
**exécuteur** ne le fait avancer. Rust n'en fournit pas : c'est le rôle de
**Tokio**, l'exécuteur de presque tous les services réseau en Rust. Il
apporte aussi le reste : des minuteries, des canaux, des verrous
asynchrones, les signaux du système, les entrées-sorties réseau.

Ce chapitre ne refait pas la théorie : il montre ce qu'il faut savoir pour
écrire un service qui tient en production.

## Le fil rouge : le service de préparation

L'entrepôt de la boutique reçoit les commandes et les répartit entre trois
préparateurs. Le service doit :

- ne jamais geler, même quand une étape fait un calcul lourd ;
- absorber les pics sans mémoire illimitée ;
- répondre à chaque commande, ou dire qu'il n'a pas pu à temps ;
- lors d'un déploiement, finir les commandes en cours avant de s'arrêter.

| Ce qu'on mesure | Résultat |
|---|---|
| battement de 100 ms pendant un appel bloquant de 350 ms | trois battements perdus |
| le même avec `spawn_blocking` | aucun |
| arrêt sur SIGINT, préparations de 200 ms | 7 commandes sur 7 terminées |
| arrêt sur SIGTERM, préparations de 3 s, délai de 1 s | arrêt forcé à 1 s |

## Plan du chapitre

1. [Des tâches qui ne bloquent pas](taches/) : `tokio::spawn`, l'exécuteur
   multithread, `spawn_blocking`, l'exigence `Send`.
2. [Canaux et délais](canaux/) : `mpsc` borné, `oneshot`, `watch`,
   `timeout`.
3. [L'arrêt propre](arret/) : signaux, `select!`, jeton d'annulation,
   suivi des tâches, délai de grâce.
