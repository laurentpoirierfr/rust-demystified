---
title: "V.9 Les coulisses"
bookCollapseSection: true
weight: 9
---

# Chapitre V.9 — Les coulisses de Rust

On peut écrire du bon Rust sans savoir comment le compilateur range une
structure en mémoire ou appelle une méthode d'un objet trait. Mais le
savoir explique beaucoup de choses : pourquoi `Option<Box<T>>` ne coûte
rien, pourquoi un `&dyn Trait` fait deux mots, pourquoi le vérificateur
d'emprunts refuse un code manifestement correct. Ce chapitre ouvre le
capot, avec des programmes qui **observent** ce que fait le compilateur.

Un avertissement d'abord : la plupart de ces détails **ne sont pas
garantis** par le langage. Le compilateur peut changer l'ordre des champs,
le choix d'une niche ou le format d'une vtable d'une version à l'autre. Ce
qui suit décrit rustc 1.100 ; un programme ne doit pas en dépendre, sauf
pour les garanties documentées, signalées au passage.

## Le fil rouge : les types de la boutique

Une ligne de commande, l'état d'une commande, les moyens de paiement : on
regarde comment ils sont rangés en mémoire, comment un paiement est appelé
à travers un `&dyn Paiement`, et ce que le compilateur fait d'un `?`.

| Ce qu'on observe | Résultat |
|---|---|
| une ligne de commande u8, u64, u16, u32 | 16 octets en Rust, 24 en `repr(C)` |
| `Option<&T>`, `Option<Box<T>>`, `Option<String>`, `Option<bool>` | aucun octet de plus (niches) |
| un `&dyn Paiement` | 16 octets : la valeur et une vtable de 5 entrées |
| un appel de méthode fait à la main par la vtable | même résultat que l'appel normal |
| un cache refusé par le vérificateur d'emprunts | accepté par Polonius, son successeur |

## Plan du chapitre

1. [La disposition en mémoire](memoire/) : ordre des champs, remplissage,
   niches, et la taille d'une enum.
2. [Pointeurs larges et vtables](vtables/) : ce que contient un
   `&dyn Trait`, et un appel dynamique fait à la main.
3. [Le MIR et le vérificateur d'emprunts](mir-emprunts/) : le langage
   intermédiaire du compilateur, et Polonius.
