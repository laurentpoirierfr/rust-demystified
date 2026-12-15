// Un cache de paniers : un million d'entrées, dix millions d'opérations.
// Chaque opération lit un panier, ou le crée en évinçant le plus ancien.
// La durée de chaque opération est mesurée ; on affiche ses percentiles.
package main

import (
	"fmt"
	"runtime"
	"slices"
	"time"

	"github.com/laurentpoirierfr/rust-demystified/exemples/go-et-rust/go/hasard"
)

const (
	capacite   = 1_000_000
	clients    = 2_000_000
	operations = 10_000_000
)

type panier struct{ lignes []uint64 }

func main() {
	h := hasard.Nouveau(7)
	cache := make(map[uint64]*panier, capacite+1)
	ordre := make([]uint64, 0, operations) // file : on avance « tete »
	tete := 0
	durees := make([]uint32, 0, operations)
	var trouves, somme uint64

	for range operations {
		client := h.Sous(clients)
		debut := time.Now()
		if p, ok := cache[client]; ok {
			trouves++
			for _, v := range p.lignes {
				somme += v
			}
		} else {
			lignes := make([]uint64, 4)
			for i := range lignes {
				lignes[i] = client + uint64(i)
			}
			cache[client] = &panier{lignes}
			ordre = append(ordre, client)
			if len(cache) > capacite {
				delete(cache, ordre[tete])
				tete++
			}
		}
		durees = append(durees, uint32(time.Since(debut).Nanoseconds()))
	}

	fmt.Printf("trouvés : %d sur %d, contrôle : %d\n", trouves, operations, somme)
	slices.Sort(durees)
	pc := func(p float64) uint32 { return durees[min(int(float64(len(durees))*p), len(durees)-1)] }
	fmt.Printf("latence (ns) : p50 %d  p99 %d  p99.9 %d  p99.99 %d  max %d\n",
		pc(0.50), pc(0.99), pc(0.999), pc(0.9999), durees[len(durees)-1])
	var ms runtime.MemStats
	runtime.ReadMemStats(&ms)
	fmt.Printf("ramasse-miettes : %d passages, pause totale %.1f ms\n",
		ms.NumGC, float64(ms.PauseTotalNs)/1e6)
}
