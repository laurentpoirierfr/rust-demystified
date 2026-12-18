---
title: "V.12.2 Une saga chorégraphiée"
weight: 2
---

# V.12.2 Une saga chorégraphiée

## Pas de transaction commune

Dans une seule base, la commande, la réservation et le paiement tiendraient
dans une transaction (chapitre V.4). Répartis entre trois services, chacun
avec sa base, ils ne le peuvent plus. Une **saga** découpe l'opération en
étapes locales, chacune avec sa **compensation** : l'action qui la défait
si une étape suivante échoue. Réserver le stock se compense en le
libérant ; débiter une carte, en la remboursant.

Une saga **chorégraphiée** n'a pas de chef d'orchestre : chaque service
réagit aux événements des autres et publie les siens. Ici, trois services
dans le même programme, chacun avec son consommateur durable, qui ne se
parlent que par le flux `BOUTIQUE`
([`src/bin/saga.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/evenementiel/src/bin/saga.rs)) :

| Service | Écoute | Publie |
|---|---|---|
| commandes | `stock.refuse`, `paiement.accepte`, `stock.libere` | `commande.creee` |
| stock | `commande.creee`, `paiement.refuse` | `stock.reserve`, `stock.refuse`, `stock.libere` |
| paiement | `stock.reserve` | `paiement.accepte`, `paiement.refuse` |

## Trois commandes

Sortie du script [`demo.sh`](../nats/demo.sh) :
[`resultats.txt`](resultats.txt).

```text
-- commande 1001 : 1 × CAF-0042, carte 4970-ok
   commandes → commande.creee    commande 1001 : 1 × CAF-0042
   stock     ← commande.creee    commande 1001 : 1 × CAF-0042
   stock     → stock.reserve     commande 1001 : 1 × CAF-0042
   paiement  ← stock.reserve     commande 1001 : 1 × CAF-0042
   paiement  → paiement.accepte  commande 1001 : 1 × CAF-0042
   commandes ← paiement.accepte  commande 1001 : 1 × CAF-0042
   ⇒ commande 1001 confirmée
```

Le chemin heureux : trois événements, chaque service fait sa part. Le
dernier moulin part avec la commande 1001 ; la suivante bute dessus :

```text
-- commande 1002 : 1 × CAF-0042, carte 4970-ok
   commandes → commande.creee    commande 1002 : 1 × CAF-0042
   stock     ← commande.creee    commande 1002 : 1 × CAF-0042
   stock     → stock.refuse      commande 1002 : 1 × CAF-0042
   commandes ← stock.refuse      commande 1002 : 1 × CAF-0042
   ⇒ commande 1002 refusée, stock insuffisant
```

Le paiement n'en entend jamais parler : il n'écoute que `stock.reserve`.
Le cas intéressant est le troisième, où l'échec arrive **après** une
étape réussie :

```text
-- commande 1003 : 10 × FIL-0007, carte 4000-refusee
   commandes → commande.creee    commande 1003 : 10 × FIL-0007
   stock     ← commande.creee    commande 1003 : 10 × FIL-0007
   stock     → stock.reserve     commande 1003 : 10 × FIL-0007
   paiement  ← stock.reserve     commande 1003 : 10 × FIL-0007
   paiement  → paiement.refuse   commande 1003 : 10 × FIL-0007
   stock     ← paiement.refuse   commande 1003 : 10 × FIL-0007
   stock     → stock.libere      commande 1003 : 10 × FIL-0007
   commandes ← stock.libere      commande 1003 : 10 × FIL-0007
   ⇒ commande 1003 annulée, paiement refusé, stock rendu
-- stock final : CAF-0042 0, FIL-0007 500
-- 9 événements gardés dans le flux BOUTIQUE
```

Les dix filtres ont été réservés, puis **rendus** quand le paiement a
échoué : le stock revient à 500. Entre les deux, pendant quelques
millisecondes, ils étaient indisponibles pour les autres clients : une
saga est **cohérente à terme**, pas à chaque instant. Les 9 événements
restent dans le flux : c'est le journal complet de ce qui s'est passé,
qu'un service d'audit ou de statistiques peut relire.

## Chorégraphie ou orchestration

La chorégraphie convient tant que la saga reste courte. Avec dix étapes,
la logique est éparpillée : pour savoir ce qui arrive après un refus de
paiement, il faut lire les abonnements de tous les services. On passe
alors à une saga **orchestrée** : un service (ou un moteur de flux de
travail, comme Temporal) porte l'état de la saga et envoie des commandes
aux autres. La logique est à un seul endroit, au prix d'un service de
plus, dont tous dépendent.

## Publier et écrire en base : le double écriture

Un service qui publie fait deux choses : il écrit dans sa base, puis il
publie. S'il s'arrête entre les deux, la réservation existe et personne
ne le sait ; dans l'autre ordre, l'événement part pour une réservation
qui n'existe pas. Le remède est le motif **outbox** : l'événement est
écrit dans une table de la même base, **dans la même transaction** que la
réservation, et un relais le publie ensuite, quitte à le publier deux
fois. Ce qui nous ramène à la page suivante.
