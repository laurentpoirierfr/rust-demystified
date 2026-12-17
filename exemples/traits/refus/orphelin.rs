// Refusé : implémenter un trait étranger (Display) pour un type étranger
// (Vec<u32>). Ni l'un ni l'autre n'appartient à ce programme.
use std::fmt;

impl fmt::Display for Vec<u32> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{} montants", self.len())
    }
}

fn main() {}
