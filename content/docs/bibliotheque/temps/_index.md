---
title: "III.3 Le temps"
bookCollapseSection: true
weight: 3
---

# Chapitre III.3 — Le temps

La bibliothèque standard de Rust ne connaît pas les dates. Elle a deux
horloges et une durée : `Instant` pour mesurer, `SystemTime` pour dater,
`Duration` pour compter. Pas de calendrier, pas de fuseau horaire, pas de
« mardi ». C'est un choix : les règles du calendrier et des fuseaux
changent chaque année, par décision politique, et n'ont pas leur place dans
une bibliothèque standard figée par la compatibilité.

Pour les dates, l'écosystème propose `chrono`, le plus ancien, `time`, et
**`jiff`**, le plus récent, conçu d'après `java.time` et la proposition
Temporal de JavaScript. Ce chapitre utilise `jiff`.

## Le fil rouge : la date de livraison promise

« Commandez avant 14 h, livré en 2 jours ouvrés. » La promesse affichée sur
la fiche produit dépend de l'heure de la commande **à Paris**, où est
l'entrepôt, quel que soit le fuseau du client ; des week-ends ; des jours
fériés ; et, deux fois par an, du changement d'heure.

| Commande | Livraison |
|---|---|
| mardi 9 h 15 | vendredi : J+3, à cause de l'Ascension |
| mardi 14 h 05 | lundi suivant : J+6 |
| un client à Montréal, mardi 9 h | lundi : il est 15 h à Paris |
| samedi 28 mars à 10 h, plus 24 h | dimanche 11 h, pas 10 h |

## Plan du chapitre

1. [Deux horloges](horloges/) : `Instant` et `SystemTime`, `Duration`,
   les mélanges refusés.
2. [La date de livraison](livraison/) : dates civiles, jours ouvrés et
   fériés, l'heure limite à Paris.
3. [Fuseaux et heure d'été](fuseaux/) : un instant et trois horloges, l'heure
   qui n'existe pas, l'heure qui existe deux fois, un jour de 23 heures.
