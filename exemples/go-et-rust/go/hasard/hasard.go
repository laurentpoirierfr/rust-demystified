// Package hasard est le générateur commun aux deux programmes Go, identique
// à celui de la version Rust (src/lib.rs).
package hasard

// Hasard est un générateur xorshift64*.
type Hasard struct{ etat uint64 }

// Nouveau crée un générateur à partir d'une graine.
func Nouveau(graine uint64) *Hasard { return &Hasard{graine} }

// Suivant rend le tirage suivant.
func (h *Hasard) Suivant() uint64 {
	h.etat ^= h.etat >> 12
	h.etat ^= h.etat << 25
	h.etat ^= h.etat >> 27
	return h.etat * 0x2545F4914F6CDD1D
}

// Sous rend un tirage dans [0, n).
func (h *Hasard) Sous(n uint64) uint64 { return h.Suivant() % n }
