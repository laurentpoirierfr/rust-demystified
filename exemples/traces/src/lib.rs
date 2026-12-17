//! Chapitre III.7 : des journaux structurés, sans données sensibles.

use std::fmt;

/// Une valeur sensible : `Debug` ne l'affiche jamais, et elle n'implémente
/// pas `Display`. Seul `exposer` la rend, à l'endroit où on en a besoin.
#[derive(Clone)]
pub struct Secret<T>(T);

impl<T> Secret<T> {
    pub fn new(valeur: T) -> Self {
        Secret(valeur)
    }

    pub fn exposer(&self) -> &T {
        &self.0
    }
}

impl<T> fmt::Debug for Secret<T> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("[masqué]")
    }
}

/// Les quatre derniers chiffres d'une carte : ce qu'on a le droit de journaliser.
pub fn fin_de_carte(numero: &Secret<String>) -> String {
    let n = numero.exposer();
    format!("****{}", &n[n.len() - 4..])
}
