---
title: "VI.21 La sérialisation"
bookCollapseSection: true
weight: 21
---

# Chapitre VI.21 — La sérialisation

*Exercices du chapitre [III.4 La sérialisation](../../../bibliotheque/serialisation/).*

Trois exercices avec serde : la notification d'un prestataire de paiement, lue strictement, le journal des événements d'une commande avec une étiquette interne, et un prix qu'un fournisseur écrit de deux façons.

## Les exercices

| Exercice | Notions |
|---|---|
| [VI.21.1 La notification de paiement](webhook/) | `rename_all`, `default`, `deny_unknown_fields` |
| [VI.21.2 Le journal des événements](evenements/) | `tag`, `#[serde(other)]`, JSON par ligne |
| [VI.21.3 Un prix, deux écritures](montant/) | `deserialize_with`, `untagged`, `de::Error::custom` |

Chaque exercice donne un énoncé, les tests qu'une solution doit passer, un indice et une solution, repliés pour ne pas la lire trop tôt. Les solutions sont dans le paquet [`exemples/exercices`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/exercices/src/vi21_serialisation.rs), et passent `cargo test`.
