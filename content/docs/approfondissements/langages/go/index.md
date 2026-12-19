---
title: "V.18.3 Go avec cgo"
weight: 3
---

# V.18.3 Go avec cgo

## La même bibliothèque, depuis Go

Go appelle du C avec **cgo** : un commentaire au-dessus de `import "C"`
contient les `#include` et les options du compilateur, et les fonctions C
deviennent `C.nom`. La bibliothèque C de la page précédente sert telle
quelle, avec son en-tête généré
([`go/main.go`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/langages/go/main.go)) :

```go
/*
#cgo CFLAGS: -I${SRCDIR}/../boutique-c/include
#cgo LDFLAGS: -lm
#include <stdlib.h>
#include "boutique.h"
*/
import "C"
```

Le chemin de `libboutique_c.a` est passé par la variable `CGO_LDFLAGS`
au moment de compiler : Go refuse, pour des raisons de sécurité, certaines
options dans le source, et l'emplacement de `target/` dépend de la
machine.

```go
	panier := C.boutique_panier_nouveau()
	defer C.boutique_panier_liberer(panier)
	for _, ref := range []string{"CAF-0042", "caf-42"} {
		cref := C.CString(ref)
		code := C.boutique_panier_ajouter(panier, cref, 3490, 10)
		C.free(unsafe.Pointer(cref))
		fmt.Printf("   ajouter %s : %d\n", ref, code)
	}
```

Une chaîne Go n'est pas une chaîne C : `C.CString` la copie dans le tas C,
et c'est au programme de la libérer, comme le panier, car le ramasse-miettes
de Go ne voit pas cette mémoire. Sortie du script
[`demo.sh`](../python/demo.sh) : [`resultats.txt`](resultats.txt).

```text
-- CGO_LDFLAGS=libboutique_c.a go run .
   C.boutique_remise(3490, 10) = 3490
   ajouter CAF-0042 : 0
   ajouter caf-42 : -1
   total : 31410 centimes
   10 millions d'appels : 33.9 ns par appel par cgo, 1.8 ns en Go
```

## Le prix d'un appel

Un appel par cgo coûte 34 ns, dix-neuf fois la même règle écrite en Go.
Ce n'est pas le calcul (1,9 ns depuis C) : Go change de pile, prévient son
ordonnanceur que le fil peut bloquer, puis revient. Comme pour Python, la
règle est d'appeler **par lots** : passer un tableau de mille lignes en un
appel, pas mille appels. Et cgo a d'autres coûts que le temps : la
compilation croisée demande un compilateur C pour la cible, le binaire
n'est plus purement statique par défaut, et les outils de Go (profileur,
détecteur de courses) ne voient pas l'intérieur du code C.

| Frontière | Un appel | Pour |
|---|---|---|
| C → Rust | 1,9 ns | rien à payer à l'exécution ; la mémoire est manuelle |
| Go → Rust (cgo) | 34 ns | appeler par lots |
| Python → Rust (PyO3) | 68 ns | appeler par lots, lire sans copier |

## Choisir

Appeler Rust depuis un autre langage n'est pas la seule façon de partager
les règles de prix :

- **Une bibliothèque appelée (FFI)** : pour un calcul fréquent et court,
  dans le même processus, et une équipe prête à gérer deux chaînes de
  compilation. Le cas de Python, où l'écosystème est fait pour (maturin,
  wheels), est le plus confortable.
- **Un service** (HTTP, gRPC, chapitres V.3 et V.10) : pour un traitement
  qui vaut une milliseconde de réseau, et une équipe qui déploie
  séparément. Chaque langage garde sa chaîne d'outils.
- **Un module WebAssembly** (chapitre V.15) : pour du code tiers ou
  partagé avec le navigateur, isolé, et appelable depuis tout langage qui
  embarque wasmtime.
- **Réécrire** la règle dans chaque langage : acceptable pour trois lignes,
  à condition de les tester avec les mêmes cas, venus d'un seul fichier.

Le chapitre I.3 comparait Go et Rust ; ce chapitre montre qu'on n'est pas
obligé de choisir : un service Go peut confier à Rust le morceau qui le
mérite, à condition que ce morceau soit appelé rarement, ou par lots.

## Ce qu'il faut retenir du chapitre

- **Écrire les règles une fois**, dans une crate Rust ordinaire, et des
  couches de traduction minces par langage.
- **PyO3 et maturin** font des modules Python natifs : signatures,
  documentation et exceptions comprises.
- **Traverser et convertir coûte**, pas calculer : 68 ns par appel depuis
  Python, 14 ns par élément en lisant une liste sans la copier.
- **L'interface C** est la langue commune : en-tête généré par cbindgen,
  pointeurs opaques, et une mémoire redevenue manuelle (192 octets perdus
  si on oublie).
- **cxx** relie Rust et C++ en gardant les types : une signature fausse est
  refusée à la compilation, une exception devient un `Result`.
- **cgo** coûte 34 ns par appel : par lots, ou un service.
