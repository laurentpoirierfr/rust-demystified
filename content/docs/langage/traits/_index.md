---
title: "II.8 Les traits"
bookCollapseSection: true
weight: 8
---

# Chapitre II.8 — Les traits

Un **trait** décrit un comportement : un ensemble de méthodes qu'un type
s'engage à fournir. C'est l'équivalent des interfaces de Java ou de Go, avec
deux différences qui changent la façon de concevoir :

- un trait s'implémente **à part** du type, dans un bloc
  `impl Trait for Type` : on peut ajouter un trait à un type existant, même
  celui d'une autre crate, à certaines conditions ;
- un trait s'utilise de deux façons, au choix de l'appelant : **résolu à la
  compilation** (générique, aucun coût à l'exécution), ou **à l'exécution**
  (`dyn Trait`, comme une interface Java).

La bibliothèque standard repose entièrement sur des traits : l'affichage
(`Display`), la comparaison (`PartialEq`, `Ord`), la copie (`Clone`), les
conversions (`From`), les opérateurs (`Add`), l'itération.

## Le fil rouge : les moyens de paiement

La boutique accepte la carte bancaire, le virement et le bon d'achat. Une
commande peut être payée en plusieurs fois : d'abord le bon, puis la carte,
puis le virement pour le reste. Trois types différents, un même comportement.

| Appel de `frais()` sur 10 millions de moyens | Temps |
|---|---|
| générique, `Vec<Carte>` | 16 ms |
| énumération, `Vec<Moyen>` | 21 ms |
| objets traits, `Vec<Box<dyn MoyenDePaiement>>` | 45 ms |

## Plan du chapitre

1. [Définir et implémenter](definir/) : un trait, des méthodes par défaut,
   le paiement en plusieurs moyens, la règle de l'orphelin.
2. [`dyn` ou générique](dynamique/) : objets traits et appels dynamiques,
   coût mesuré, la compatibilité `dyn`.
3. [Les traits de la bibliothèque standard](standard/) : `Display`,
   `Debug`, `PartialEq`, `Ord`, `Hash`, `Default`, `From`, et `derive`.
