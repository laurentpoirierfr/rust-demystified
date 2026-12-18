---
title: "V.3 Une API web complète"
bookCollapseSection: true
weight: 3
---

# Chapitre V.3 — Une API web complète

Le [chapitre III.6](../../bibliotheque/http/) a monté un service axum et
l'a interrogé avec reqwest. Une API qu'utilisent d'autres équipes demande
davantage :

- un **contrat** qu'elles peuvent lire et dont elles tirent leur client ;
- une **validation** qui dit tout ce qui ne va pas, en une fois ;
- des **erreurs** de forme constante, que leur code peut traiter ;
- des **tests** qui gardent le code et le contrat d'accord.

## Le fil rouge : le catalogue ouvert aux partenaires

La boutique ouvre son catalogue à des revendeurs : lister les produits,
en lire un, en créer. Les revendeurs écrivent leur client à partir du
contrat OpenAPI ; ils ne liront jamais le code Rust.

| Ce qu'on mesure | Résultat |
|---|---|
| contrat tiré du code (utoipa 6) | 3 opérations, 4 schémas, OpenAPI 3.1 |
| une création avec 4 champs faux | une seule réponse 422 qui liste les 4 |
| formes d'erreur (400, 404, 409, 415, 422) | toutes en `application/problem+json` |
| un champ renommé d'un seul côté | le test du contrat échoue, 6 différences nommées |

## Plan du chapitre

1. [Le contrat tiré du code](contrat/) : utoipa, les annotations sur les
   gestionnaires, et pourquoi un contrat généré ne ment pas.
2. [Des réponses d'erreur](erreurs/) : valider en rassemblant les erreurs,
   le format *problem details* (RFC 9457), et les refus de l'extracteur
   `Json` repris en main.
3. [Les tests](tests/) : appeler le routeur sans réseau, et garder le
   contrat publié d'accord avec le code.
