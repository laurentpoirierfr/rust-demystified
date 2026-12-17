---
title: "II.1 Variables, mutabilité et types"
bookCollapseSection: true
weight: 1
---

# Chapitre II.1 — Variables, mutabilité et types

Rust ressemble à première vue aux langages de la famille du C : des
variables, des entiers, des flottants, des booléens. Trois choix le
distinguent dès les premières lignes :

- une variable est **immuable par défaut** : pour la modifier, il faut le
  dire avec `mut` ;
- les types sont **stricts** : aucune conversion implicite, même d'un `u8`
  vers un `u32` ;
- le **débordement** d'un entier n'est jamais un comportement indéfini, comme
  en C. Il arrête le programme compilé en `dev`, et fait le tour du type en
  `release`.

## Le fil rouge : le dernier moulin

La fiche du moulin porte un nom, un prix et un stock. Il en reste un. Deux
clients le commandent, et le contrôle « le stock suffit-il ? » a été oublié.

| Profil | Ce qui se passe |
|---|---|
| `dev` | le programme s'arrête : `attempt to subtract with overflow` |
| `release` | le stock passe à **4 294 967 295 moulins** |
| `checked_sub` | `None` : le manque de stock devient une valeur à traiter |

## Plan du chapitre

1. [Les liaisons](liaisons/) : `let`, `mut`, le masquage, les constantes.
2. [Les types et l'inférence](types/) : entiers, flottants, `char`, tuples
   et tableaux ; ce que devine le compilateur ; `as` et `TryFrom`.
3. [Le débordement](debordement/) : `dev` et `release`, les méthodes
   `checked_`, `saturating_` et `wrapping_`, et le coût mesuré des contrôles.
