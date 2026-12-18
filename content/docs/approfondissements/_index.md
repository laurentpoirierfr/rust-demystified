---
title: "V. Approfondissements"
bookCollapseSection: true
weight: 5
---

# Partie V — Approfondissements

Rust appliqué : une API web, l'accès aux données, l'architecture, la sécurité, l'observabilité, la performance, et Rust au-delà du serveur.

- **V.1** [Rust idiomatique](idiomatique/) : les règles dans les types :
  nouveaux types sans coût, `TryFrom` à l'entrée, état de la commande dans le
  type, constructeur, et ce que clippy signale et corrige, avec une grille de
  relecture.

- **V.2** [Concurrence en pratique](concurrence-pratique/) : trois goulots
  mesurés : un calcul inégal que des tranches fixes et rayon répartissent
  mal sans `with_max_len`, des canaux crossbeam à plusieurs consommateurs et
  bornés, un sémaphore Tokio devant un prestataire limité.

*Les chapitres suivants sont en cours de rédaction : voir la table des
matières prévue dans la [préface](../../).*
