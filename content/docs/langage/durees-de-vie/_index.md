---
title: "II.5 Les durées de vie"
bookCollapseSection: true
weight: 5
---

# Chapitre II.5 — Les durées de vie

Le [chapitre II.4](../emprunts/) a promis qu'une référence pointe toujours
vers une valeur vivante. Ce chapitre montre comment le compilateur le
vérifie. Chaque référence a une **durée de vie** (*lifetime*) : la portion du
programme pendant laquelle elle est utilisée. Elle doit tenir dans la durée
de vie de la valeur empruntée. Le plus souvent, le compilateur la calcule
seul. Il demande une annotation, `'a`, quand il ne peut pas deviner à quoi
une référence emprunte.

Les durées de vie n'existent qu'à la compilation. Il n'en reste rien dans le
programme : ni compteur, ni vérification, ni étiquette sur les valeurs.

## Le fil rouge : la ligne qui survit à la commande

Un reçu garde une référence vers une ligne de commande. La commande est
libérée avant l'impression du reçu : en C, le reçu lirait une mémoire
réutilisée. En Rust, le programme ne compile pas.

En contrepartie, emprunter au lieu de copier évite des allocations. Importer
un catalogue d'un million de lignes :

| Lecture des champs | Allocations | Temps (médiane) |
|---|---|---|
| empruntés au texte, `&str` | 19 | 63,6 ms |
| copiés, `String` | 2 000 019 | 115,5 ms |

## Plan du chapitre

1. [Une référence qui survit](survie/) : E0597 et E0515, ce que le
   compilateur suit.
2. [Les annotations](annotations/) : `'a`, ce qu'elle dit et ce qu'elle ne
   fait pas, E0106, et les règles d'élision.
3. [Les structures qui empruntent, et `'static`](structures/) : l'import
   sans copie mesuré, `'static`, et les fils d'exécution.
