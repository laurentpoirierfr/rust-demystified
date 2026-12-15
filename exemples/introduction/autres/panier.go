// Le même panier en Go : un pointeur sur la première ligne, puis le panier
// grandit. Pas de plantage : le ramasse-miettes garde l'ancien tableau en
// vie, et la modification s'y perd.
package main

import "fmt"

type Ligne struct {
	Produit  string
	Quantite int
}

func main() {
	panier := make([]Ligne, 0, 1)
	panier = append(panier, Ligne{"Moulin à café", 1})
	premiere := &panier[0]                      // pointeur dans le tableau
	panier = append(panier, Ligne{"Filtre", 2}) // capacité dépassée : copie
	premiere.Quantite = 3                       // écrit dans l'ancien tableau
	fmt.Printf("%s : %d\n", panier[0].Produit, panier[0].Quantite)
}
