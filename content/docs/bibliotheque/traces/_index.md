---
title: "III.7 Les traces"
bookCollapseSection: true
weight: 7
---

# Chapitre III.7 — Les traces

`println!` suffit pour un programme qu'on regarde tourner. Un service en
production a besoin d'autre chose : choisir à l'exécution ce qu'on garde,
produire des lignes qu'une machine sait lire, et, quand mille commandes sont
traitées en même temps, savoir de laquelle parle chaque ligne.

La crate **`tracing`** est le standard de l'écosystème Tokio. Elle sépare,
comme serde (chapitre III.4) :

- **l'instrumentation**, dans le code : des **événements** (`info!`,
  `warn!`…) avec des champs typés, et des **spans**, des périodes de temps
  qui donnent leur contexte aux événements ;
- **l'abonné** (`tracing-subscriber`), choisi par le programme : quoi
  garder, sous quel format, vers où ; une bibliothèque instrumentée ne
  l'impose jamais.

## Le fil rouge : les journaux d'une commande

Le service de commandes journalise chaque étape : réservation du stock,
paiement, bon de préparation. L'équipe d'exploitation veut retrouver toutes
les lignes d'une commande, en JSON pour l'outil de recherche ; le délégué à
la protection des données veut qu'aucune adresse électronique ni aucun
numéro de carte n'y figure.

| Ce qu'on mesure | Résultat |
|---|---|
| un événement `debug!` désactivé | moins de 1 ns |
| un événement `info!` formaté et écrit | 600 à 700 ns |
| `#[instrument]` sur un type qui dérive `Debug` | le numéro de carte en clair |
| `Secret<T>` affiché avec `%` | refusé à la compilation (E0277) |

## Plan du chapitre

1. [Des événements structurés](evenements/) : niveaux, champs, filtres par
   cible, texte ou JSON, et ce que coûte un événement.
2. [Les spans d'une commande](spans/) : `#[instrument]`, le contexte des
   tâches concurrentes, une couche maison qui mesure les durées.
3. [Pas de données sensibles](secrets/) : ce que `#[instrument]` journalise
   sans qu'on le demande, `skip`, des champs choisis, un type `Secret<T>`.
