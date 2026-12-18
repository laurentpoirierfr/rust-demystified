---
title: "V.11 Temps réel"
bookCollapseSection: true
weight: 11
---

# Chapitre V.11 — Temps réel : SSE et WebSocket avec axum

HTTP est fait de questions et de réponses : le navigateur demande, le
serveur répond. Pour afficher le statut d'une commande en direct, il faut
l'inverse : que le **serveur** prévienne le navigateur quand quelque chose
change. Interroger toutes les deux secondes fonctionne, mais coûte une
requête par client toutes les deux secondes, pour rien la plupart du
temps, et ajoute jusqu'à deux secondes de retard. Deux mécanismes du web
règlent ça : **Server-Sent Events** et **WebSocket**. Le chapitre V.10 a
fait la même chose entre services avec les flux gRPC, qu'un navigateur ne
parle pas.

## Le fil rouge : le suivi de commande en direct

La page « Mes commandes » affiche le statut de chaque commande, et le met à
jour dès que l'entrepôt la prépare, l'expédie, la livre. Le client peut
perdre la connexion (un tunnel, un changement de réseau) sans rater
d'étape.

| Ce qu'on mesure | Résultat |
|---|---|
| une coupure pendant laquelle passent deux événements | repris tous les deux à la reconnexion (`Last-Event-ID`) |
| un client WebSocket qui change d'abonnement en cours de route | ne reçoit que ses commandes |
| 10 événements vers 1 000 clients WebSocket | délai médian 9 ms, 99e centile 32 ms |
| 1 000 connexions ouvertes | 146 Ko par connexion, client et serveur compris |
| un abonné qui ne suit pas le rythme | 24 événements perdus, et il le sait |

## Plan du chapitre

1. [Server-Sent Events](sse/) : un flux texte sur HTTP, et la reprise
   après une coupure.
2. [WebSocket](websocket/) : une connexion dans les deux sens, et un
   abonnement qui change.
3. [Diffuser à beaucoup de clients](diffusion/) : 1 000 connexions, et
   l'abonné trop lent.
