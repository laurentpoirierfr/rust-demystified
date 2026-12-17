---
title: "III.4 La sérialisation"
bookCollapseSection: true
weight: 4
---

# Chapitre III.4 — La sérialisation

**serde** est la crate de sérialisation de l'écosystème Rust, au point d'en
être un standard de fait. Elle sépare deux choses :

- les **types** décrivent leur structure, par `#[derive(Serialize,
  Deserialize)]` ;
- les **formats** (JSON avec `serde_json`, YAML, TOML, MessagePack, CSV,
  bincode…) savent écrire et lire n'importe quelle structure.

Le `derive` génère le code à la compilation : pas de réflexion à
l'exécution comme en Java (Jackson) ou en Go (`encoding/json`). Le même
type passe en JSON pour l'API, en TOML pour la configuration, en binaire
pour un cache, sans changer une ligne.

## Le fil rouge : la commande en JSON

Le service de commandes envoie chaque commande au service de facturation, en
JSON. Le contrat : des noms en `camelCase`, le moyen de paiement étiqueté
par un champ `type`, et des montants qui ne perdent jamais un centime.

| Ce qu'on mesure | Résultat |
|---|---|
| dix lignes à 0.10 lues en `f64` | 0.9999999999999999 |
| les mêmes, en centimes ou en `Decimal` | 1.00 |
| relire 100 000 commandes (30 Mo), chaînes possédées | 83 ms, 700 016 allocations |
| les mêmes, chaînes empruntées au texte | 55 ms, 100 016 allocations |

## Plan du chapitre

1. [La commande en JSON](json/) : `derive`, `rename`, champs facultatifs,
   champs inconnus refusés, des erreurs qui disent la ligne et la colonne.
2. [Les énumérations](enumerations/) : étiquette externe, interne,
   adjacente, ou pas d'étiquette.
3. [Montants exacts et débit](montants/) : `f64`, centimes et `Decimal`,
   un désérialiseur écrit à la main, la lecture sans copie mesurée.
