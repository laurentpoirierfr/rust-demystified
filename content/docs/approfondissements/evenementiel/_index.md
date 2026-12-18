---
title: "V.12 Événementiel"
bookCollapseSection: true
weight: 12
---

# Chapitre V.12 — Architecture événementielle : une saga sur NATS

Quand la boutique se découpe en services (commandes, stock, paiement),
une commande doit traverser les trois. Appeler l'un après l'autre en HTTP
ou en gRPC les lie : si le paiement est en panne, la commande échoue, et
le service des commandes doit connaître tous les autres. L'architecture
**événementielle** inverse la dépendance : chaque service publie ce qui
lui arrive (« commande créée », « stock réservé »), et ceux que ça
intéresse réagissent. Mais il n'y a plus de transaction commune : si le
paiement échoue, il faut **défaire** la réservation. C'est une **saga**.

## Le fil rouge : la saga de commande

Trois commandes traversent les trois services : une qui réussit, une qui
bute sur le dernier moulin déjà vendu, une dont la carte est refusée après
la réservation des filtres. Le bus est **NATS**, avec sa couche de
persistance **JetStream**, dans un conteneur jetable.

| Ce qu'on mesure | Résultat |
|---|---|
| 3 messages, un abonné arrivé après (NATS de base) | 0 reçu |
| les mêmes avec JetStream, consommateur créé après | 3 reçus |
| un message reçu sans acquittement | relivré après 1 s, livraison n° 2 |
| le même message publié deux fois avec un identifiant | 1 seul dans le flux |
| 3 commandes : réussie, stock insuffisant, carte refusée | 9 événements ; stock rendu par compensation |
| une réservation relivrée, consommateur naïf | stock 480 au lieu de 490 |

## Plan du chapitre

1. [NATS et JetStream](nats/) : publier et s'abonner, ce que garantit
   chaque mode, acquittements et dédoublonnage.
2. [Une saga chorégraphiée](saga/) : trois services, aucun chef, et une
   compensation.
3. [Au moins une fois, donc idempotent](idempotence/) : le message relivré,
   et le consommateur qui le compte deux fois.
