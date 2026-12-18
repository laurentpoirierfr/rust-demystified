---
title: "V.13 CI/CD"
bookCollapseSection: true
weight: 13
---

# Chapitre V.13 — CI/CD : vérifier, compiler, livrer

Un service Rust passe par les mêmes étapes que dans tout langage : chaque
modification est vérifiée par un pipeline d'intégration continue, puis le
service est compilé pour sa cible et livré dans une image de conteneur.
Rust y ajoute ses particularités : des compilations longues qu'il faut
mettre en cache, un outil qui vérifie les **dépendances** (licences,
failles, doublons), des binaires statiques qui se compilent pour une autre
architecture, et des images de quelques méga-octets.

## Le fil rouge : livrer le service de santé de la boutique

Un petit service axum, `cicd`, répond sur `/sante` avec sa version, sa
cible et son profil de compilation. On le fait passer par tout le chemin :
pipeline, politique de dépendances, compilation pour x86-64 et ARM64,
image de conteneur.

| Ce qu'on mesure | Résultat |
|---|---|
| compilation du service, à froid puis avec le cache | 8,5 s, puis 0,3 s |
| cargo-deny avec une première politique | 7 erreurs : une licence copyleft, 3 failles, 3 dépendances sans version |
| la même, avec des exceptions motivées | réussie ; 34 crates en plusieurs versions |
| compilation pour ARM64 avec `rust-lld` | réussie ; échoue dès qu'une crate contient du C |
| image Debian réduite contre image vide | 80 Mo contre 1,9 Mo |
| arrêt du conteneur | 10 s puis tué, ou 0,1 s avec SIGTERM géré |

## Plan du chapitre

1. [Le pipeline](pipeline/) : les étapes, et le cache qui les rend
   supportables.
2. [La politique des dépendances](dependances/) : cargo-deny, licences,
   failles, doublons et sources.
3. [Compilation croisée et images](images/) : ARM64, binaire statique,
   image vide, et le processus 1.
