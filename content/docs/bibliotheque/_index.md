---
title: "III. La bibliothèque standard et l'écosystème"
bookCollapseSection: true
weight: 3
---

# Partie III — La bibliothèque standard et l'écosystème

Ce que fournit `std`, et les crates de l'écosystème que tout projet finit par utiliser : serde, Tokio, tracing, clap.

- **III.1** [Le texte](texte/) : les libellés de produits, normalisation NFC,
  graphèmes, casse, options de format, largeur d'affichage, `write!` contre
  `format!` mesurés.
- **III.2** [Fichiers et flux](fichiers/) : importer le catalogue d'un
  fournisseur, lire ligne à ligne, `BufWriter` et ses 8 millions d'appels
  évités, chemins et erreurs situées.
- **III.3** [Le temps](temps/) : la date de livraison promise, `Instant` et
  `SystemTime`, jours ouvrés avec jiff, fuseaux, l'heure qui n'existe pas et
  le jour de 23 heures.
- **III.4** [La sérialisation](serialisation/) : la commande en JSON avec
  serde, attributs et erreurs situées, quatre représentations des
  énumérations, montants exacts, lecture sans copie mesurée.
- **III.5** [Tokio](tokio/) : le service de préparation : appel bloquant et
  `spawn_blocking` mesurés, l'exigence `Send`, canaux bornés et délais, arrêt
  propre sur SIGTERM.
- **III.6** [HTTP](http/) : le catalogue exposé avec axum, le paiement appelé
  avec reqwest : délais, nouvelles tentatives, clé d'idempotence (3 débits
  sans, 1 avec), débit sous charge et réserve de connexions.
- **III.7** [Les traces](traces/) : les journaux d'une commande avec tracing :
  événements structurés et filtrés, JSON, coût mesuré, spans de tâches
  concurrentes, une couche maison, aucune donnée sensible.
- **III.8** [Les tests](tests/) : le total du panier : tables de cas et
  doctests, proptest contre un oracle avec valeurs extrêmes (une facture 50
  fois trop basse en release), le dernier moulin sur PostgreSQL avec
  testcontainers, criterion.
- **III.9** [Tour d'horizon](horizon/) : l'outillage de la boutique : clap,
  uuid v4 et v7, regex en temps linéaire contre un moteur à retour arrière,
  sqlx sur PostgreSQL, rand avec graine et rayon mesuré.

*Les chapitres suivants sont en cours de rédaction : voir la table des
matières prévue dans la [préface](../../).*
