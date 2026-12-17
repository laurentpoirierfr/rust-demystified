---
title: "III.9 Tour d'horizon"
bookCollapseSection: true
weight: 9
---

# Chapitre III.9 — Tour d'horizon

La bibliothèque standard de Rust est volontairement petite : pas de
nombres aléatoires, pas d'expressions régulières, pas de base de données.
Ces besoins sont couverts par des crates qui sont devenues des standards de
fait, maintenues pour la plupart par des membres des équipes du langage.
Ce chapitre en parcourt six, chacune sur un besoin de la boutique.

| Besoin | Crate | Ce qu'elle apporte |
|---|---|---|
| ligne de commande | **clap** | options, sous-commandes, aide et erreurs dérivées d'un type |
| identifiants | **uuid** | v4 aléatoire, v7 ordonné dans le temps |
| motifs de texte | **regex** | temps linéaire garanti |
| base de données | **sqlx** | asynchrone, lignes typées, requêtes vérifiées à la compilation |
| nombres aléatoires | **rand** | générateurs à graine, reproductibles |
| calcul parallèle | **rayon** | `iter()` devient `par_iter()` |

Les chapitres précédents ont présenté les autres crates de base : `thiserror`
et `anyhow` (II.7), `serde` (III.4), `jiff` (III.3), `tokio` (III.5), `axum`
et `reqwest` (III.6), `tracing` (III.7), `proptest` et `criterion` (III.8).

## Le fil rouge : l'outillage de la boutique

Un outil d'exploitation en ligne de commande, des identifiants de commande,
la validation des références produit, l'accès au stock en base, et le
recalcul nocturne de millions de totaux.

| Ce qu'on mesure | Résultat |
|---|---|
| `(a+)+$` sur 24 « a » et un « b », moteur `re` de Python | 693 ms, ×4 par caractère ajouté |
| le même motif, crate regex, sur 1 000 000 « a » | 4 ms, linéaire |
| 20 commandes simultanées pour le dernier moulin, sqlx | 1 acceptée |
| somme de 5 000 000 totaux, `par_iter` sur 16 threads | × 3 à 3,4 |
| 1 000 totaux seulement, `par_iter` | 6 à 10 fois plus lent |

## Plan du chapitre

1. [clap, uuid et regex](outils/) : un outil en ligne de commande, des
   identifiants triables, des motifs sans explosion.
2. [sqlx et PostgreSQL](base/) : une réserve de connexions, des lignes
   typées, des paramètres liés, une transaction.
3. [rand et rayon](parallele/) : des données reproductibles, du calcul
   parallèle, et quand il ne paie pas.
