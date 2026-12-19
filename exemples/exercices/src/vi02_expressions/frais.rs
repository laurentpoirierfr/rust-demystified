//! VI.2.1 : les frais de port, une expression.

/// Les frais de port en centimes : offerts à partir de 50 €, 4,90 € sinon,
/// et 9,90 € pour une livraison express quel que soit le montant.
pub fn frais_port(total_centimes: u32, express: bool) -> u32 {
    if express {
        990
    } else if total_centimes >= 5000 {
        0
    } else {
        490
    }
}

#[cfg(test)]
mod tests {
    use super::frais_port;

    #[test]
    fn offerts_a_partir_de_50_euros() {
        assert_eq!(frais_port(5000, false), 0);
        assert_eq!(frais_port(4999, false), 490);
    }

    #[test]
    fn express_toujours_payant() {
        assert_eq!(frais_port(12000, true), 990);
    }
}
