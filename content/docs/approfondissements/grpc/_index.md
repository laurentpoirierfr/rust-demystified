---
title: "V.10 gRPC"
bookCollapseSection: true
weight: 10
---

# Chapitre V.10 — gRPC avec tonic et prost

Le chapitre V.3 a construit une API publique en JSON sur HTTP, décrite par
OpenAPI : lisible par n'importe quel client, un navigateur, un `curl`.
Entre services internes, on cherche autre chose : un contrat strict,
partagé à la compilation, des messages compacts, des flux dans les deux
sens, et des délais qui se propagent. C'est ce qu'apporte **gRPC** :
Protocol Buffers pour les messages, HTTP/2 pour le transport. En Rust, on
utilise **prost** pour les messages et **tonic** pour le reste.

## Le fil rouge : le service de stock interne

La vitrine, le panier et l'entrepôt interrogent tous le service de stock.
Ils veulent consulter un niveau, suivre ses changements en direct, et
réserver des articles par lots.

| Ce qu'on mesure | Résultat |
|---|---|
| un niveau de stock, protobuf contre JSON | 15 octets contre 60 |
| 1 000 niveaux | 3,7 fois plus gros en JSON |
| un appel avec un délai de 100 ms vers une base lente | interrompu à 100 ms, côté client et côté serveur |
| 5 réservations en flux, pendant un suivi en flux | 3 acceptées, 2 refusées ; le suivi reçoit chaque changement |
| un champ renuméroté dans un message | aucune erreur, un prix à 0 |

## Plan du chapitre

1. [Le contrat et le format binaire](contrat/) : le fichier `.proto`, le
   code généré, et un message octet par octet.
2. [Appels unaires et flux](appels/) : le serveur, les statuts, les délais,
   et les flux dans les deux sens.
3. [Faire évoluer le contrat](evolution/) : ce qui reste compatible, et
   l'erreur silencieuse.
