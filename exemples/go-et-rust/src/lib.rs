//! Chapitre I.3 : le générateur commun aux deux programmes de `src/bin/`.
//! Le programme Go (`go/`) utilise exactement le même : mêmes graines, mêmes
//! tirages, donc mêmes données et mêmes résultats.

/// Générateur xorshift64*, identique à celui de `go/hasard.go`.
pub struct Hasard(u64);

impl Hasard {
    pub fn new(graine: u64) -> Self {
        Hasard(graine)
    }

    pub fn suivant(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    pub fn sous(&mut self, n: u64) -> u64 {
        self.suivant() % n
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn meme_suite_que_go() {
        // Valeurs relevées sur go/hasard.go avec la même graine.
        let mut h = Hasard::new(42);
        assert_eq!(h.sous(1_000_000), PREMIER_TIRAGE);
    }

    const PREMIER_TIRAGE: u64 = 693_600;
}
