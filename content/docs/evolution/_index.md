---
title: "IV. L'évolution de Rust"
bookCollapseSection: true
weight: 4
---

# Partie IV — L'évolution de Rust

De Rust 1.0 à Rust 1.100 : la stabilité sans stagnation, les éditions 2015, 2018, 2021 et 2024, et ce que chacune a changé.

- **IV.1** [De Rust 1.0 à l'édition 2018](stabilite/) : du code de mai 2015
  compilé par Rust 1.0 et par Rust 1.100, les lints qui durcissent, le train
  de six semaines mesuré, les portes de nightly, `?` refusé par 1.12 et
  accepté par 1.13, la naissance des éditions.
- **IV.2** [L'édition 2018](edition-2018/) : une crate de 2015 migrée par
  `cargo fix --edition`, les chemins `crate::`, les durées de vie non
  lexicales avec Rust 1.30 et 1.31, `async` et `await` avec Rust 1.38 et 1.39.
- **IV.3** [L'édition 2021](edition-2021/) : tableaux itérés par valeur,
  closures qui capturent des champs, migration par `cargo fix`, la limite des
  32 éléments levée par Rust 1.47, génériques constants avec 1.51, `let else`
  et GAT avec 1.65.
- **IV.4** [L'édition 2024](edition-2024/) : trois `unsafe` cachés rendus
  visibles par `cargo fix`, un verrou tenu dans le `else` en 2021, `impl
  Trait` qui capture tout et `use<>`, closures `async` avec Rust 1.85, `let`
  chaînés avec 1.88 en édition 2024 seulement.
- **IV.5** [De Rust 1.86 à Rust 1.100](versions/) : quinze versions mesurées :
  stabilisations comptées dans les sources, chronologie du langage selon
  nightly, remontée de trait, gardes `if let`, type `!`, cycle de vie d'une
  API et API des allocateurs.

*Les chapitres suivants sont en cours de rédaction : voir la table des
matières prévue dans la [préface](../../).*
