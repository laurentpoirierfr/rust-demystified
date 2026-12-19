---
title: "VI.24 Les traces"
bookCollapseSection: true
weight: 24
---

# Chapitre VI.24 — Les traces

*Exercices du chapitre [III.7 Les traces](../../../bibliotheque/traces/).*

Trois exercices avec tracing : un refus de paiement en événement structuré, le numéro de commande porté par un span, et un numéro de carte qui ne doit pas finir dans les journaux. Les tests installent un abonné qui écrit dans un tampon, pour vérifier ce qui sort vraiment : il est dans `exemples/exercices/src/vi24_traces/capture.rs`, une cinquantaine de lignes.

## Les exercices

| Exercice | Notions |
|---|---|
| [VI.24.1 Le refus de paiement](evenements/) | `info!`, `warn!`, champs, texte et JSON |
| [VI.24.2 Le contexte de la commande](spans/) | `#[instrument]`, `skip`, `fields` |
| [VI.24.3 Le numéro de carte](secrets/) | `Debug` masqué, `#[instrument]` sans `skip` |

Chaque exercice donne un énoncé, les tests qu'une solution doit passer, un indice et une solution, repliés pour ne pas la lire trop tôt. Les solutions sont dans le paquet [`exemples/exercices`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/exercices/src/vi24_traces.rs), et passent `cargo test`.
