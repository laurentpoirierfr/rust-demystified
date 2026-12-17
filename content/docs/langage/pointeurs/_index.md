---
title: "II.12 Les pointeurs intelligents"
bookCollapseSection: true
weight: 12
---

# Chapitre II.12 — Les pointeurs intelligents

La possession du [chapitre II.3](../possession/) donne à chaque valeur **un**
propriétaire, et les références du chapitre II.4 empruntent pour un temps
limité. Certaines structures ne rentrent pas dans ce cadre : un type qui se
contient lui-même, une valeur partagée par plusieurs propriétaires, un arbre
où chaque nœud connaît son parent. Les **pointeurs intelligents** de la
bibliothèque standard les rendent possibles, chacun en relâchant une règle
de façon contrôlée :

| Type | Ce qu'il permet | Ce qu'il coûte |
|---|---|---|
| `Box<T>` | une valeur sur le tas, de taille connue | une allocation |
| `Rc<T>` | plusieurs propriétaires | un compteur, lecture seule |
| `RefCell<T>` | modifier à travers une référence partagée | une vérification à l'exécution, et une panique si elle échoue |
| `Weak<T>` | un lien qui ne possède pas | `upgrade()` peut rendre `None` |

## Le fil rouge : l'arbre des catégories

Le catalogue est rangé en catégories : Cuisine › Café › Moulins. Chaque
catégorie possède ses sous-catégories, et chaque sous-catégorie connaît sa
catégorie parente pour afficher son chemin. Avec un lien parent en `Rc`,
l'arbre forme des cycles, et **n'est jamais libéré** :

| 100 000 arbres de 3 catégories | Catégories libérées |
|---|---|
| parent en `Rc` | 0 sur 300 000 |
| parent en `Weak` | 300 000 sur 300 000 |

## Plan du chapitre

1. [`Box` et les types récursifs](boite/) : des règles de promotion
   composées, E0072, la taille d'une boîte.
2. [`Rc` et `RefCell` : partager et modifier](partage/) : un produit dans
   deux catégories, le compteur de références, l'emprunt vérifié à
   l'exécution.
3. [Les cycles et `Weak`](cycles/) : la fuite mesurée, le lien faible, le
   chemin d'une catégorie.
