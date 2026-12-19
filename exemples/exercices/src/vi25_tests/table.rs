//! VI.25.1 : les frais de port, testés par une table de cas.

/// Les frais de port en centimes : selon la zone et le poids, offerts dès
/// 50 € en France métropolitaine.
pub fn frais_de_port(pays: &str, poids_grammes: u32, montant_centimes: u64) -> Option<u64> {
    let par_tranche = match pays {
        "FR" if montant_centimes >= 5000 => return Some(0),
        "FR" => 490,
        "BE" | "LU" | "DE" => 890,
        _ => return None,
    };
    if poids_grammes == 0 || poids_grammes > 30_000 {
        return None;
    }
    // Une tranche par kilogramme entamé.
    Some(par_tranche * poids_grammes.div_ceil(1000) as u64)
}

#[cfg(test)]
mod tests {
    use super::frais_de_port;

    #[test]
    fn table_des_cas() {
        // (nom du cas, pays, poids, montant, attendu)
        let cas = [
            ("France, 1 kg", "FR", 1000, 2000, Some(490)),
            ("France, 1 kg et 1 g", "FR", 1001, 2000, Some(980)),
            ("France, port offert à 50 €", "FR", 1000, 5000, Some(0)),
            ("France, 49,99 €", "FR", 1000, 4999, Some(490)),
            ("Belgique, pas de port offert", "BE", 500, 9000, Some(890)),
            ("poids nul", "DE", 0, 2000, None),
            ("au-delà de 30 kg", "BE", 30_001, 2000, None),
            ("exactement 30 kg", "BE", 30_000, 2000, Some(26_700)),
            ("pays non desservi", "JP", 1000, 2000, None),
        ];
        for (nom, pays, poids, montant, attendu) in cas {
            assert_eq!(
                frais_de_port(pays, poids, montant),
                attendu,
                "cas « {nom} »"
            );
        }
    }
}
