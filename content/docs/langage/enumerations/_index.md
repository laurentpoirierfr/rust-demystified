---
title: "II.6 Structures, énumérations et filtrage par motif"
bookCollapseSection: true
weight: 6
---

# Chapitre II.6 — Structures, énumérations et filtrage par motif

Rust a deux façons de composer un type à partir d'autres :

- la **structure** (`struct`) : une valeur contient **tous** ses champs à la
  fois, un nom **et** un prix **et** une quantité ;
- l'**énumération** (`enum`) : une valeur est **l'une** de plusieurs
  variantes, et chaque variante porte ses propres données. Une commande est
  en attente, **ou** payée avec sa référence de paiement, **ou** expédiée
  avec son numéro de suivi.

Les langages de la famille du C ont surtout la première. Leurs `enum` ne sont
que des constantes entières, sans données. L'énumération de Rust, avec le
filtrage par motif pour la lire, permet une règle de conception simple :
**rendre les états impossibles impossibles à écrire**.

## Le fil rouge : l'état d'une commande

| Modèle | Une commande « expédiée et annulée, sans paiement » |
|---|---|
| trois booléens et trois champs optionnels | se construit sans erreur |
| une énumération `Etat` | ne s'écrit pas : le compilateur refuse |

Les transitions (payer, expédier, annuler) ne sont possibles que depuis les
bons états. Une commande expédiée garde sa référence de paiement, sans copie.

## Plan du chapitre

1. [Les structures](structures/) : champs nommés, méthodes, et le type
   `Centimes` qui ne se confond pas avec une quantité.
2. [Les énumérations](etats/) : l'état d'une commande, les états
   impossibles, les transitions, et la taille en mémoire.
3. [Le filtrage par motif](filtrage/) : `match` qui lie les données,
   `@`, `if let`, `let … else`, `matches!`, et un nouvel état ajouté.
