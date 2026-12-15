package hasard

import "testing"

// Même valeur que le test Rust (src/lib.rs) : les deux générateurs tirent
// la même suite.
func TestMemeSuiteQueRust(t *testing.T) {
	if got := Nouveau(42).Sous(1_000_000); got != premierTirage {
		t.Fatalf("premier tirage : %d, attendu %d", got, premierTirage)
	}
}

const premierTirage = 693600
