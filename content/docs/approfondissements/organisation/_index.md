---
title: "V.17 Organiser un projet"
bookCollapseSection: true
weight: 17
---

# Chapitre V.17 — Organiser un projet

Le chapitre II.15 a montré les mécanismes : `mod`, `pub`, `pub(crate)`,
les crates. Il ne dit pas où ranger les fichiers d'un vrai projet, quand
une crate devient trop grosse, ni comment une équipe garde dix crates
cohérentes. Rust laisse beaucoup de liberté là-dessus ; Cargo, lui, a des
**conventions** qui valent mieux qu'une configuration, et l'écosystème a
convergé vers quelques pratiques qu'on retrouve dans la plupart des grands
projets.

## Le fil rouge : la boutique grandit

La boutique a commencé en une crate : le catalogue, le panier et le
service HTTP. Puis une deuxième équipe veut le domaine sans le web, la CI
s'allonge, et quelqu'un importe `tokio` dans le calcul du panier. On
compare la même boutique, au code identique, en **une crate**
(`monolithe/`) et en **espace de travail** (`espace/`).

| Ce qu'on mesure | Une crate | Un espace de travail |
|---|---|---|
| paquets compilés pour le domaine | 48 | 8 |
| tester le domaine, depuis zéro | 8,2 s | 3,4 s |
| recompiler après une modification | 0,3 s | 0,3 s |
| règle « le domaine ne dépend pas du web » | une convention | vérifiée par `cargo xtask`, refus si enfreinte |

## Plan du chapitre

1. [Une crate](crate/) : l'arborescence que Cargo comprend seul, un
   `main.rs` mince, des modules par fonctionnalité, une API publique
   choisie.
2. [Un espace de travail](espace/) : quand découper, comment, et ce que
   cela change vraiment (et ne change pas).
3. [Les conventions](conventions/) : héritage des métadonnées, des
   dépendances et des lints, `xtask`, et une liste à reprendre.
