---
title: "V.7 Observabilité"
bookCollapseSection: true
weight: 7
---

# Chapitre V.7 — Observabilité avec OpenTelemetry

Un service en production est une boîte noire, sauf si on l'a équipé pour
répondre à trois questions : **où** passe le temps d'une requête (les
traces), **combien** de requêtes passent, échouent, attendent (les
métriques), et **que s'est-il passé** pour cette requête-là (les journaux).
OpenTelemetry est la norme commune aux trois, indépendante de l'outil qui
les reçoit. En Rust, elle se branche sur `tracing`, que le chapitre III.7 a
déjà présenté.

## Le fil rouge : une fiche produit lente

La fiche d'un produit est servie par le service **vitrine**, qui demande le
stock au service **stock**. Un client se plaint : la fiche du filtre
FIL-0007 met parfois un tiers de seconde. Quel service est lent ? Et cette
erreur 404 dans les journaux, c'est quelle requête ?

| Ce qu'on mesure | Résultat |
|---|---|
| une requête traversant deux services | une seule trace de 5 spans ; la lecture en base prend 301 ms sur 310 |
| sans propager l'en-tête `traceparent` | deux traces sans lien, une par service |
| étiqueter une métrique par chemin au lieu de la route | 2 400 séries au lieu de 12, pour 200 références |
| un programme qui s'arrête sans `shutdown()` | ses traces sont perdues |

La démonstration lance Jaeger 2, qui reçoit les traces en OTLP, dans un
conteneur jetable.

## Plan du chapitre

1. [Des traces distribuées](traces/) : spans, propagation du contexte entre
   services, et lecture d'une trace.
2. [Des métriques](metriques/) : compteurs et histogrammes Prometheus, la
   méthode RED, et l'explosion de cardinalité.
3. [Des journaux reliés aux traces](journaux/) : journaux JSON, identifiant
   de trace, et le programme qui perd ses traces en s'arrêtant.
