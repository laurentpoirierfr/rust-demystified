---
title: "B. Glossaire"
bookCollapseSection: true
weight: 2
---

# Annexe B — Glossaire français-anglais

La documentation de Rust, les messages du compilateur et les discussions de
l'écosystème sont en anglais ; ce livre est en français. Ce glossaire fait le
lien : pour chaque notion, le terme employé dans le livre, le terme anglais
qu'on lira dans un message d'erreur ou une documentation, une définition en
une phrase, et le chapitre qui l'explique.

Deux règles de traduction. Un terme français établi est préféré
(« emprunt » pour *borrow*, « durée de vie » pour *lifetime*). Un terme
devenu un nom propre de l'écosystème est gardé tel quel : *trait*, *crate*,
*thread*, *span*, et les noms de types comme `Send` ou `Future`. Dans ce cas,
la colonne de gauche le dit.

## Plan de l'annexe

1. [Le langage](langage/) : possession, emprunts, types, traits, macros.
2. [La mémoire et la concurrence](memoire/) : pile et tas, pointeurs,
   threads, asynchrone, `unsafe`.
3. [L'outillage et l'écosystème](outillage/) : Cargo, versions, tests,
   bibliothèques.
