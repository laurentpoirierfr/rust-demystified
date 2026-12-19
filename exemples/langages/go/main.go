// Un programme Go qui appelle la bibliothèque Rust par cgo, à travers son
// interface C (../boutique-c). La bibliothèque statique est liée à la
// compilation : CGO_LDFLAGS=<chemin de libboutique_c.a> go run .
package main

/*
#cgo CFLAGS: -I${SRCDIR}/../boutique-c/include
#cgo LDFLAGS: -lm
#include <stdlib.h>
#include "boutique.h"
*/
import "C"

import (
	"fmt"
	"time"
	"unsafe"
)

// remise est la même règle, réécrite en Go, pour comparer.
func remise(prix uint64, quantite uint32) uint64 {
	total := prix * uint64(quantite)
	switch {
	case quantite < 10:
		return 0
	case quantite < 50:
		return total / 10
	default:
		return total * 15 / 100
	}
}

func main() {
	fmt.Printf("   C.boutique_remise(3490, 10) = %d\n", C.boutique_remise(3490, 10))

	// Une chaîne Go n'est pas une chaîne C : il faut la copier, et libérer
	// la copie soi-même. Le ramasse-miettes de Go ne la voit pas.
	panier := C.boutique_panier_nouveau()
	defer C.boutique_panier_liberer(panier)
	for _, ref := range []string{"CAF-0042", "caf-42"} {
		cref := C.CString(ref)
		code := C.boutique_panier_ajouter(panier, cref, 3490, 10)
		C.free(unsafe.Pointer(cref))
		fmt.Printf("   ajouter %s : %d\n", ref, code)
	}
	fmt.Printf("   total : %d centimes\n", C.boutique_panier_total(panier))

	const n = 10_000_000
	debut := time.Now()
	var somme uint64
	for i := range n {
		somme += uint64(C.boutique_remise(3490, C.uint32_t(i%100)))
	}
	parCgo := time.Since(debut)
	debut = time.Now()
	var sommeGo uint64
	for i := range n {
		sommeGo += remise(3490, uint32(i%100))
	}
	enGo := time.Since(debut)
	if somme != sommeGo {
		panic("résultats différents")
	}
	fmt.Printf("   10 millions d'appels : %.1f ns par appel par cgo, %.1f ns en Go\n",
		float64(parCgo.Nanoseconds())/n, float64(enGo.Nanoseconds())/n)
}
