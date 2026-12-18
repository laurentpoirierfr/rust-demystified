---
title: "V.14 Kubernetes"
bookCollapseSection: true
weight: 14
---

# Chapitre V.14 — Kubernetes avec kube-rs

Kubernetes n'exécute pas des commandes : on lui décrit un **état voulu**
(trois répliques de la vitrine, telle image, tel port), et des
**contrôleurs** travaillent sans fin à en rapprocher le monde réel. Tout
passe par une API, que kubectl appelle comme n'importe quel programme. La
crate **kube** (kube-rs) donne à Rust un client de cette API, la
définition de ressources nouvelles depuis des types Rust, et de quoi
écrire ses propres contrôleurs : des **opérateurs**.

## Le fil rouge : un opérateur pour la vitrine

L'équipe de la vitrine ne veut pas écrire de Deployment, de probes et de
labels : elle veut décrire « une vitrine, 3 répliques, telle version ».
On crée une ressource `Vitrine`, et un opérateur qui en fait un
Deployment, le surveille, et répare ce qu'on casse. Le service déployé est
l'image vide du chapitre V.13, dans un cluster minikube jetable.

| Ce qu'on mesure | Résultat |
|---|---|
| deux administrateurs modifient la même ConfigMap | le second est refusé (409), sans rien perdre |
| deux équipes appliquent le même champ | conflit nommé : qui possède le champ |
| une Vitrine de 50 répliques (maximum 10 dans le type Rust) | refusée par le serveur d'API (422) |
| Vitrine créée, agrandie, son Deployment modifié puis supprimé | tout réparé en quelques secondes |
| Vitrine supprimée | son Deployment suit, par le ramasse-miettes |

## Plan du chapitre

1. [Le client](client/) : lire et écrire dans l'API, concurrence optimiste,
   application côté serveur.
2. [Une ressource Vitrine](crd/) : définir une ressource depuis un type
   Rust, et la validation par le serveur.
3. [L'opérateur](operateur/) : la boucle de réconciliation, et ce qu'elle
   répare.
