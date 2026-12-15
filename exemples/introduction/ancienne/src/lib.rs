//! Une bibliothèque de la boutique écrite en 2015, jamais migrée.

/// Envoie l'e-mail de confirmation « plus tard ». En 2015, `async` est un
/// identifiant comme un autre : il ne devient un mot-clé qu'en 2018.
pub fn async(commande: u32) -> String {
    format!("confirmation de la commande {} mise en file", commande)
}
