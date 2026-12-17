---
title: "II.2 Expressions et contrôle de flux"
bookCollapseSection: true
weight: 2
---

# Chapitre II.2 — Expressions et contrôle de flux

En C, en Java ou en Go, `if` et `switch` sont des **instructions** : elles
font quelque chose, mais ne valent rien. En Rust, presque tout est une
**expression** : un bloc, un `if`, un `match`, et même une boucle `loop`
rendent une valeur. Le code s'écrit alors comme une suite de calculs plutôt
que comme une suite d'affectations, et le compilateur vérifie que chaque
chemin rend bien une valeur du bon type.

## Le fil rouge : les frais de port

La boutique facture le port selon la destination, le poids et le montant de
la commande :

| Destination | Règle |
|---|---|
| France | offerts dès 50 € ; sinon 4,90 € jusqu'à 500 g, 6,90 € jusqu'à 2 kg, 9,90 € au-delà |
| Union européenne | 9,90 €, plus 2 € par kilo entamé au-delà du premier |
| Reste du monde | 19,90 € jusqu'à 2 kg ; pas d'envoi au-delà |

Toute la grille tient en un seul `match`, que le compilateur vérifie
complet. Le paiement de la commande, ensuite, se réessaie jusqu'à trois fois
dans une boucle qui rend la référence du paiement accepté.

## Plan du chapitre

1. [Tout est expression](expressions/) : les blocs, `if` qui rend une valeur,
   et le point-virgule qui change tout.
2. [`match` et le filtrage par motif](filtrage/) : tuples, intervalles,
   gardes, `_`, et l'exhaustivité.
3. [Les boucles](boucles/) : `loop` et `break` avec une valeur, `while`,
   `for`, et les étiquettes.
