// Huit goroutines retirent chacune 12 500 articles d'un stock de 100 000,
// sans protection : un data race. Le compilateur Go l'accepte.
package main

import (
	"fmt"
	"sync"
)

func main() {
	for essai := 1; essai <= 5; essai++ {
		stock := 100_000
		var wg sync.WaitGroup
		for range 8 {
			wg.Go(func() {
				for range 12_500 {
					stock--
				}
			})
		}
		wg.Wait()
		fmt.Printf("   essai %d : stock final %d\n", essai, stock)
	}
}
