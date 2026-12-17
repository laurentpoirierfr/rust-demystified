---
title: "III.6 HTTP"
bookCollapseSection: true
weight: 6
---

# Chapitre III.6 — HTTP

La bibliothèque standard de Rust n'a ni client ni serveur HTTP. L'écosystème
s'est organisé en couches, toutes construites sur Tokio :

| Couche | Crate | Rôle |
|---|---|---|
| protocole | `hyper` | HTTP/1 et HTTP/2, connexions, sans opinion |
| services | `tower` | la notion de service et les intergiciels (délai, limite, trace) |
| serveur | **`axum`** | routes, extraction des paramètres, réponses typées |
| client | **`reqwest`** | requêtes, JSON, réserve de connexions, délais |

`axum` et `reqwest` sont les choix par défaut ; ils partagent `hyper`, et les
mêmes types `http` (statuts, en-têtes, méthodes).

## Le fil rouge : le catalogue et le paiement

La boutique **expose** son catalogue (lister les produits, passer une
commande) et **appelle** le service de paiement de la banque, qui est lent
parfois, indisponible de temps en temps, et qui ne doit jamais débiter deux
fois.

| Ce qu'on mesure | Résultat |
|---|---|
| paiement lent, 3 tentatives sans clé d'idempotence | 3 débits |
| le même avec une clé | 1 débit |
| débit du catalogue, 64 requêtes simultanées | 165 000 à 170 000 requêtes/s |
| 1 000 requêtes, un client neuf à chaque fois | 1 000 connexions TCP, ×3 de temps |

## Plan du chapitre

1. [Le catalogue avec axum](catalogue/) : routes, extracteurs, état
   partagé, erreurs typées et statuts HTTP.
2. [Appeler le paiement avec reqwest](paiement/) : délai, nouvelles
   tentatives, ce qu'on ne réessaie pas, clé d'idempotence, annulation du
   gestionnaire.
3. [Sous charge](charge/) : débit et latences selon la concurrence, la
   réserve de connexions du client.
