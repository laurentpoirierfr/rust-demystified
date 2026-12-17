//! Chapitre III.8 : le total d'un panier et les frais de port, et leurs tests.

/// Une ligne de panier : le prix vient du catalogue, la quantité du client.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ligne {
    pub prix_centimes: u64,
    pub quantite: u32,
}

#[derive(Debug, PartialEq, Eq)]
pub enum ErreurTotal {
    Debordement,
    RemiseInvalide(u8),
}

/// Le total d'un panier, remise en pourcentage déduite, arrondi au centime
/// inférieur.
///
/// ```
/// use tests_boutique::{Ligne, total};
///
/// let panier = [
///     Ligne { prix_centimes: 3490, quantite: 1 },
///     Ligne { prix_centimes: 10, quantite: 20 },
/// ];
/// assert_eq!(total(&panier, 0), Ok(3690));
/// assert_eq!(total(&panier, 10), Ok(3321));
/// ```
///
/// Une remise de plus de 100 % est refusée :
///
/// ```
/// # use tests_boutique::{ErreurTotal, total};
/// assert_eq!(total(&[], 120), Err(ErreurTotal::RemiseInvalide(120)));
/// ```
pub fn total(lignes: &[Ligne], remise_pourcent: u8) -> Result<u64, ErreurTotal> {
    if remise_pourcent > 100 {
        return Err(ErreurTotal::RemiseInvalide(remise_pourcent));
    }
    let mut brut: u64 = 0;
    for ligne in lignes {
        let montant = ligne
            .prix_centimes
            .checked_mul(ligne.quantite as u64)
            .ok_or(ErreurTotal::Debordement)?;
        brut = brut.checked_add(montant).ok_or(ErreurTotal::Debordement)?;
    }
    // Le produit intermédiaire en u128 ne peut pas déborder.
    Ok((brut as u128 * (100 - remise_pourcent) as u128 / 100) as u64)
}

/// La première version : juste sur tous les exemples écrits à la main.
pub fn total_naif(lignes: &[Ligne], remise_pourcent: u8) -> u64 {
    let brut: u64 = lignes
        .iter()
        .map(|l| l.prix_centimes * l.quantite as u64)
        .sum();
    brut * (100 - remise_pourcent as u64) / 100
}

/// Les frais de port, en centimes ; `None` si l'on ne livre pas.
pub fn frais_de_port(poids_g: u32, pays: &str, total_centimes: u64) -> Option<u64> {
    match pays {
        "FR" if poids_g > 30_000 => None,
        "FR" if total_centimes >= 5_000 => Some(0),
        "FR" if poids_g <= 2_000 => Some(490),
        "FR" => Some(790),
        "BE" | "DE" | "ES" | "IT" | "LU" if poids_g <= 30_000 => Some(990),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frais_de_port_table() {
        // (cas, poids en g, pays, total en centimes, attendu)
        let cas = [
            ("colis léger", 500, "FR", 3_490, Some(490)),
            ("2 kg pile", 2_000, "FR", 3_490, Some(490)),
            ("2 kg et 1 g", 2_001, "FR", 3_490, Some(790)),
            ("franco à 50 €", 12_000, "FR", 5_000, Some(0)),
            ("49,99 €", 500, "FR", 4_999, Some(490)),
            ("trop lourd, même franco", 30_001, "FR", 90_000, None),
            ("Belgique", 500, "BE", 3_490, Some(990)),
            ("hors UE", 500, "CH", 3_490, None),
            ("pays vide", 500, "", 3_490, None),
        ];
        for (nom, poids, pays, total, attendu) in cas {
            assert_eq!(frais_de_port(poids, pays, total), attendu, "cas « {nom} »");
        }
    }

    #[test]
    fn panier_vide() {
        assert_eq!(total(&[], 0), Ok(0));
        assert_eq!(total(&[], 100), Ok(0));
    }

    #[test]
    fn remise_totale() {
        let panier = [Ligne {
            prix_centimes: 3490,
            quantite: 3,
        }];
        assert_eq!(total(&panier, 100), Ok(0));
    }
}
