---
title: "I.1.1 Le bug que personne ne voit"
weight: 1
---

# I.1.1 Le bug que personne ne voit

## Sept failles sur dix

En 2019, Microsoft a classé les vulnérabilités corrigées dans ses produits
depuis douze ans. Environ **70 %** de celles qui reçoivent un identifiant CVE
chaque année sont des erreurs de sûreté mémoire ([MSRC,
2019](https://www.microsoft.com/en-us/msrc/blog/2019/07/we-need-a-safer-systems-programming-language)).
En 2020, le projet Chromium arrive au même chiffre : environ 70 % de ses bogues
de sécurité graves, sur 912 analysés depuis 2015, sont des erreurs de mémoire.
La moitié sont des utilisations après libération
([Chromium](https://www.chromium.org/Home/chromium-security/memory-safety/)).

Ces deux projets ne sont pas écrits par des débutants. Ils ont des relectures,
des analyseurs, des campagnes de fuzzing. Le chiffre ne baisse pas pour autant
d'une année sur l'autre : la sûreté mémoire ne s'obtient pas par la discipline.

Une **erreur de sûreté mémoire** (*memory safety bug*), c'est un programme qui
lit ou écrit une mémoire qu'il ne devrait pas toucher :

- une **utilisation après libération** (*use after free*) : écrire dans une
  zone déjà rendue ;
- un **débordement de tampon** (*buffer overflow*) : écrire au-delà de la fin
  d'un tableau ;
- une **double libération** (*double free*) : rendre deux fois la même zone ;
- une **course aux données** (*data race*) : deux fils d'exécution touchent
  la même donnée en même temps, et au moins l'un d'eux écrit.

## Le panier qui grandit

Voici le bug, dans sa forme la plus courte. Un client met un moulin à café
dans son panier. Une fonction garde une référence sur cette première ligne,
pour en changer la quantité. Le client ajoute un filtre. Puis la fonction
écrit la nouvelle quantité, 3, par sa référence.

Un tableau dynamique (`std::vector` en C++, une *slice* en Go, `Vec` en Rust)
réserve une capacité. Quand elle est dépassée, il alloue un tableau plus grand,
y copie les éléments, et abandonne l'ancien. La référence, elle, n'a pas bougé.

![Quand le panier grandit, ses lignes sont copiées dans un nouveau tableau, et la référence premiere reste sur l'ancien](reallocation.svg)

En C++ ([`panier.cpp`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/introduction/autres/panier.cpp)) :

```cpp
std::vector<Ligne> panier;
panier.reserve(1);
panier.push_back({"Moulin à café", 1});
Ligne& premiere = panier[0];      // référence dans le tableau
panier.push_back({"Filtre", 2});  // capacité dépassée : réallocation
premiere.quantite = 3;            // écrit dans l'ancien tableau, libéré
```

En Go ([`panier.go`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/introduction/autres/panier.go)) :

```go
panier := make([]Ligne, 0, 1)
panier = append(panier, Ligne{"Moulin à café", 1})
premiere := &panier[0]                      // pointeur dans le tableau
panier = append(panier, Ligne{"Filtre", 2}) // capacité dépassée : copie
premiere.Quantite = 3                       // écrit dans l'ancien tableau
```

## La démonstration

Le script [`demo.sh`](demo.sh) compile et exécute les deux programmes. Sortie
complète : [`resultats.txt`](resultats.txt).

```text
== C++, compilé sans contrôle (g++ -O0)
Moulin à café : 1
(code de sortie : 0)
```

Le programme C++ compile sans avertissement, s'exécute, et affiche 1 au lieu
de 3. Il a écrit dans une mémoire rendue à l'allocateur. Ici, rien de
visible. Ailleurs, cette zone aurait été réattribuée entre-temps, et l'écriture
aurait corrompu une autre donnée. C'est un **comportement indéfini** (*undefined
behavior*) : la norme ne dit rien de ce qui arrive, et le compilateur a le droit
de supposer qu'il n'arrive jamais.

AddressSanitizer, un outil d'instrumentation de GCC et Clang, voit l'erreur :

```text
==…==ERROR: AddressSanitizer: heap-use-after-free on address 0x… at pc 0x… bp 0x… sp 0x…
WRITE of size 4 at 0x… thread T0
freed by thread T0 here:
previously allocated by thread T0 here:
SUMMARY: AddressSanitizer: heap-use-after-free panier.cpp:19 in main
(code de sortie : 1)
```

Mais il ne la voit qu'**à l'exécution**, et seulement sur le chemin exécuté.
Si aucun test ne fait grandir un panier pendant qu'une référence est tenue, le
bug part en production.

> [!NOTE]
> Le numéro de processus, les adresses et le chemin du fichier sont masqués
> par le script, car ils changent d'une exécution à l'autre. Le rapport
> complet donne aussi la pile d'appels de l'écriture, de la libération et de
> l'allocation.

Go, lui, est sûr pour la mémoire :

```text
== Go (go run panier.go)
Moulin à café : 1
(code de sortie : 0)
```

Pas de plantage, pas de mémoire corrompue : le ramasse-miettes garde l'ancien
tableau en vie tant qu'un pointeur le désigne. Mais la quantité est toujours
1. La modification est partie dans une copie que plus personne ne lit. Aucun
outil ne le signale : pour Go, ce programme est correct.

## Trois réponses au même problème

Le vrai défaut n'est ni la libération ni la copie. C'est d'avoir, en même
temps, **une référence sur une donnée et une autre voie pour la modifier**. Les
langages y répondent de trois façons :

| Langage | Qui libère la mémoire | Le bug du panier |
|---|---|---|
| C, C++ | le programmeur, ou ses destructeurs | compile ; comportement indéfini, détecté au mieux par un outil, à l'exécution |
| Go, Java, C#, Python | un ramasse-miettes, pendant l'exécution | compile ; plus de corruption, mais la modification se perd sans bruit |
| Rust | le compilateur insère la libération, à la fin de la portée du propriétaire | refusé à la compilation |

Le ramasse-miettes règle la sûreté mémoire au prix d'un travail pendant
l'exécution : pauses, mémoire supplémentaire, latence moins prévisible. Il ne
règle pas la référence qui vise une donnée périmée. Rust règle les deux, avant
l'exécution, avec une règle que la [page suivante](../compilateur/) détaille.
