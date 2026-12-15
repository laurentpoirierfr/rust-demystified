---
title: "I.3.3 Comment choisir"
weight: 3
---

# I.3.3 Comment choisir

## Ce que la mesure ne dit pas

La [page précédente](../mesure/) a comparé deux programmes. Un choix de
langage engage une équipe pour des années, et la vitesse d'exécution n'y
pèse souvent pas le plus. La boutique a besoin de plusieurs services. Pour
chacun, les mêmes questions reviennent.

| Critère | Go | Rust |
|---|---|---|
| Sûreté mémoire | oui, par le ramasse-miettes | oui, vérifiée à la compilation |
| Courses aux données | détectées à l'exécution, si un test les rencontre (`-race`) | refusées à la compilation (`Send`, `Sync`) |
| Mémoire | une marge pour le ramasse-miettes | au plus juste, libérée tout de suite |
| Latence | pauses très courtes, mais un travail de fond permanent | prévisible, sans travail de fond |
| Temps de compilation | très court, même sur un gros projet | plus long, surtout avec beaucoup de dépendances |
| Déploiement | un binaire statique, compilation croisée immédiate | un binaire, lié à la `libc` par défaut ; un binaire statique demande une cible `musl` |
| Concurrence | goroutines et canaux dans le langage | fils d'exécution dans `std`, async avec un exécuteur (Tokio) |
| Gestion des erreurs | `if err != nil`, explicite | `Result` et `?`, vérifiés par le typage |
| Apprentissage | quelques jours pour être productif | quelques semaines, la possession demande un changement d'habitudes |
| Écosystème fort | cloud natif : Kubernetes, Docker, Terraform, Prometheus | systèmes, embarqué, WebAssembly, outils, bases de données |

Les durées d'apprentissage sont des ordres de grandeur, tirés de l'expérience
courante plutôt que d'une étude.

## Une grille pour la boutique

| Service | Choix proposé | Pourquoi |
|---|---|---|
| API des commandes, back-office | Go | logique métier, beaucoup d'appels réseau et de base ; l'équipe livre vite, le ramasse-miettes ne gêne pas |
| Cache des paniers | Rust, ou Go avec `GOMEMLIMIT` | beaucoup de mémoire vivante : Rust en prend 2,4 fois moins ici ; en Go, une limite de mémoire évite les surprises |
| Calcul des prix et des promotions, partagé avec l'application mobile | Rust | une bibliothèque compilée pour le serveur, le mobile et le navigateur (WebAssembly), sans environnement d'exécution |
| Outil en ligne de commande pour l'entrepôt | l'un ou l'autre | binaire unique dans les deux cas ; choisir le langage que l'équipe connaît |
| Lecture des fichiers envoyés par les fournisseurs | Rust | données venues de l'extérieur, à lire vite et sans risque mémoire |

La règle qui en ressort : **Go par défaut pour un service réseau ordinaire,
Rust là où la mémoire, la latence ou la sûreté sans environnement
d'exécution comptent vraiment**. Les deux langages cohabitent bien. Ils
produisent des binaires autonomes et se parlent par le réseau (HTTP, gRPC),
comme n'importe quels services.

> [!TIP]
> Avant de réécrire un service en Rust pour gagner en mémoire ou en
> latence, mesurer d'abord le service Go avec ses réglages : `GOMEMLIMIT`,
> `GOGC`, et un profil d'allocations (`pprof`). Le gain est parfois là, pour
> beaucoup moins cher. Le livre *Golang Demystified* y consacre un chapitre.

## Ce qu'il faut retenir du chapitre

- **Go et Rust sont tous deux sûrs pour la mémoire.** Go grâce à un
  ramasse-miettes pendant l'exécution, Rust grâce à la possession, vérifiée à
  la compilation.
- **Le ramasse-miettes se paie surtout en mémoire.** Sur le cache de paniers,
  Go occupe 2,4 fois plus de mémoire que Rust, pour une latence de queue
  presque identique.
- **Rust n'est pas automatiquement plus léger.** Sur l'agrégation, une
  `String` par ligne lui coûte 50 % de mémoire en plus ; en Rust, la
  représentation est un choix du programmeur.
- **Go compile plus vite et s'apprend plus vite.** C'est souvent ce qui
  décide pour un service métier ordinaire.
- **Choisir par service, pas par entreprise.** Go par défaut, Rust là où la
  mémoire, la latence ou la sûreté sans environnement d'exécution le
  justifient.
