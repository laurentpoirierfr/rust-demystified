---
title: "II. Le langage"
bookCollapseSection: true
weight: 2
---

# Partie II — Le langage

La syntaxe et les notions propres à Rust : possession, emprunts et durées de vie, types algébriques, traits, génériques, concurrence et async.

- **II.1** [Variables, mutabilité et types](variables/) : liaisons immuables
  par défaut, masquage, conversions `as` et `TryFrom`, le débordement en
  `dev` et en `release`.
- **II.2** [Expressions et contrôle de flux](expressions/) : blocs, `if` et
  `match` qui rendent une valeur, exhaustivité, `loop` et `break` valeur.
- **II.3** [La possession](possession/) : un seul propriétaire, le
  déplacement, `Copy` et `Clone` mesurés, `Drop` et les paniques.
- **II.4** [Les emprunts](emprunts/) : `&` et `&mut`, plusieurs lecteurs ou
  un seul écrivain, le data race refusé à la compilation, comparé à Go.
- **II.5** [Les durées de vie](durees-de-vie/) : E0597 et E0515, les
  annotations et l'élision, l'import sans copie mesuré, `'static`.
- **II.6** [Structures, énumérations et filtrage par motif](enumerations/) :
  l'état d'une commande, les états impossibles, la taille des énumérations.
- **II.7** [La gestion des erreurs](erreurs/) : `Result` ou panique, `?` et
  `From`, la chaîne des sources, thiserror et anyhow.
- **II.8** [Les traits](traits/) : les moyens de paiement, `dyn` ou générique
  mesurés, la règle de l'orphelin, les traits standard.
- **II.9** [Les génériques](generiques/) : un dépôt générique, contraintes et
  `where`, identifiants typés, la monomorphisation mesurée.
- **II.10** [Closures et itérateurs](iterateurs/) : le chiffre d'affaires par
  catégorie, `Fn`, `FnMut`, `FnOnce`, la paresse, boucle et itérateurs
  comparés jusqu'au code machine.
- **II.11** [Collections et chaînes](collections/) : le catalogue en
  `HashMap`, cinq recherches mesurées, les ordres de tri, `String`, `&str` et
  UTF-8.
- **II.12** [Les pointeurs intelligents](pointeurs/) : l'arbre des catégories,
  `Box`, `Rc` et `RefCell`, le cycle qui fuit et `Weak` qui le corrige.
- **II.13** [La concurrence](concurrence/) : le dernier moulin vendu huit fois
  malgré le verrou, `Arc` et `Mutex`, `Send` et `Sync`, canaux, quatre
  compteurs mesurés.
- **II.14** [La programmation asynchrone](asynchrone/) : mille e-mails de
  confirmation, futures paresseuses, un exécuteur écrit à la main, `join!` et
  `select!`, threads et tâches mesurés.
- **II.15** [Modules et crates](modules/) : le noyau de la boutique en
  bibliothèque, visibilité, `pub(crate)`, réexportation, tests de
  documentation, fonctionnalités, publication.
- **II.16** [Les macros](macros/) : un catalogue de test en `macro_rules!`,
  des tests générés, l'hygiène, `#[derive(Fiche)]` avec `syn` et `quote`,
  l'expansion.
- **II.17** [FFI, unsafe et Miri](ffi/) : une bibliothèque de taxes en C
  derrière une API sûre, `unsafe` et ses abstractions, quatre comportements
  indéfinis trouvés par Miri.

*Les chapitres suivants sont en cours de rédaction : voir la table des
matières prévue dans la [préface](../../).*
