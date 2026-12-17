// Huit goroutines ajoutent des lignes au même panier, une map, sans
// protection. Le compilateur Go l'accepte ; le runtime s'en aperçoit parfois.
package main

import (
	"fmt"
	"sync"
)

func main() {
	panier := map[string]int{}
	var wg sync.WaitGroup
	for g := range 8 {
		wg.Go(func() {
			for i := range 10_000 {
				panier[fmt.Sprintf("produit-%d-%d", g, i)]++
			}
		})
	}
	wg.Wait()
	fmt.Println(len(panier), "lignes")
}
