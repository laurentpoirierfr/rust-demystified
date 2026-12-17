---
title: "III.1 Le texte"
bookCollapseSection: true
weight: 1
---

# Chapitre III.1 — Le texte

Le [chapitre II.11](../../langage/collections/chaines/) a posé les bases :
`String` possède, `&str` emprunte, les deux sont en UTF-8, et `len()` compte
les octets. Ce chapitre va plus loin, avec ce que la bibliothèque standard
offre pour le texte, et ce qu'elle laisse à des crates : la normalisation
Unicode, les graphèmes, la largeur d'affichage.

Le texte réel réserve des surprises que les tests en ASCII ne montrent
jamais : deux « Café » identiques à l'œil et différents pour `==`, un
`ß` qui devient deux lettres en majuscules, un tableau qui se décale dès
qu'un libellé contient un émoji ou un caractère chinois.

## Le fil rouge : les libellés de produits

Le catalogue reçoit des libellés de partout : saisie au clavier, import d'un
fournisseur japonais, copier-coller depuis un traitement de texte. Il faut
les comparer, les afficher en colonnes, en faire des adresses web, et
exporter le tout en CSV.

| Construire un CSV de 100 000 lignes | Allocations | Temps |
|---|---|---|
| `texte.push_str(&format!(…))` | 100 018 | 11,8 à 12,6 ms |
| `writeln!(texte, …)` | 20 | 9,0 ms |
| `writeln!` et `with_capacity` | 1 | 9,0 ms |

## Plan du chapitre

1. [Caractères, graphèmes, normalisation](caracteres/) : `char` et
   octets, les deux formes d'un « é », les graphèmes, la casse.
2. [Formater](formater/) : la syntaxe de `format!`, `Display` et les
   options du `Formatter`, aligner des libellés accentués.
3. [Construire un texte](construire/) : `format!` ou `write!`, les
   allocations comptées, des slugs pour les adresses.
