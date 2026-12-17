// Charge 5 millions de lignes de commande, puis calcule le chiffre
// d'affaires de chaque produit et affiche les trois premiers.
package main

import (
	"cmp"
	"fmt"
	"slices"

	"github.com/laurentpoirierfr/rust-demystified/exemples/go-et-rust/go/hasard"
)

const (
	lignesN  = 5_000_000
	produits = 50_000
)

type ligne struct {
	produit      string
	quantite     uint64
	prixCentimes uint64
}

type total struct {
	produit  string
	centimes uint64
}

func main() {
	h := hasard.Nouveau(2026)
	lignes := make([]ligne, 0, lignesN)
	for range lignesN {
		lignes = append(lignes, ligne{
			produit:      fmt.Sprintf("P%05d", h.Sous(produits)),
			quantite:     1 + h.Sous(5),
			prixCentimes: 100 + h.Sous(99_900),
		})
	}

	ca := make(map[string]uint64)
	for _, l := range lignes {
		ca[l.produit] += l.quantite * l.prixCentimes
	}

	classement := make([]total, 0, len(ca))
	for p, c := range ca {
		classement = append(classement, total{p, c})
	}
	slices.SortFunc(classement, func(a, b total) int {
		return cmp.Or(cmp.Compare(b.centimes, a.centimes), cmp.Compare(a.produit, b.produit))
	})
	fmt.Printf("lignes : %d, produits : %d\n", len(lignes), len(classement))
	for _, t := range classement[:3] {
		fmt.Printf("%s : %d.%02d €\n", t.produit, t.centimes/100, t.centimes%100)
	}
}
