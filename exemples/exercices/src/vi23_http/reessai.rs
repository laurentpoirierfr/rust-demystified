//! VI.23.3 : quand réessayer un appel au prestataire de paiement.

use std::time::Duration;

use axum::http::StatusCode;

/// Ce qui est revenu de l'appel.
pub enum Issue {
    Reponse {
        statut: StatusCode,
        retry_after: Option<Duration>,
    },
    DelaiDepasse,
    ConnexionRefusee,
}

#[derive(Debug, PartialEq)]
pub enum Decision {
    Reussi,
    Reessayer(Duration),
    Abandonner(&'static str),
}

pub const TENTATIVES_MAX: u32 = 4;

/// La décision après la tentative numéro `tentative` (à partir de 1).
/// Sans clé d'idempotence, on ne réessaie que ce qui n'a pas pu atteindre
/// le prestataire : sinon, le client risque d'être débité deux fois.
pub fn decider(issue: &Issue, tentative: u32, cle_idempotence: bool) -> Decision {
    let attente = Duration::from_millis(100 * 2u64.pow(tentative - 1));
    let reessayer = |pourquoi| {
        if tentative >= TENTATIVES_MAX {
            Decision::Abandonner(pourquoi)
        } else {
            Decision::Reessayer(attente)
        }
    };
    match issue {
        Issue::Reponse { statut, .. } if statut.is_success() => Decision::Reussi,
        Issue::Reponse {
            statut: StatusCode::TOO_MANY_REQUESTS,
            retry_after,
        } => {
            if tentative >= TENTATIVES_MAX {
                Decision::Abandonner("trop de requêtes")
            } else {
                Decision::Reessayer(retry_after.unwrap_or(attente))
            }
        }
        Issue::Reponse { statut, .. } if statut.is_client_error() => {
            Decision::Abandonner("requête refusée")
        }
        Issue::ConnexionRefusee => reessayer("prestataire injoignable"),
        Issue::Reponse { .. } | Issue::DelaiDepasse if !cle_idempotence => {
            Decision::Abandonner("issue inconnue")
        }
        Issue::Reponse { .. } => reessayer("erreur du prestataire"),
        Issue::DelaiDepasse => reessayer("prestataire trop lent"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reponse(code: u16) -> Issue {
        Issue::Reponse {
            statut: StatusCode::from_u16(code).unwrap(),
            retry_after: None,
        }
    }

    #[test]
    fn ce_qu_on_reessaie() {
        assert_eq!(decider(&reponse(201), 1, true), Decision::Reussi);
        assert_eq!(
            decider(&reponse(503), 1, true),
            Decision::Reessayer(Duration::from_millis(100))
        );
        assert_eq!(
            decider(&Issue::DelaiDepasse, 3, true),
            Decision::Reessayer(Duration::from_millis(400))
        );
        assert_eq!(
            decider(&reponse(503), 4, true),
            Decision::Abandonner("erreur du prestataire")
        );
        let limite = Issue::Reponse {
            statut: StatusCode::TOO_MANY_REQUESTS,
            retry_after: Some(Duration::from_secs(2)),
        };
        assert_eq!(
            decider(&limite, 1, false),
            Decision::Reessayer(Duration::from_secs(2))
        );
    }

    #[test]
    fn ce_qu_on_ne_reessaie_pas() {
        assert_eq!(
            decider(&reponse(402), 1, true),
            Decision::Abandonner("requête refusée")
        );
        // Sans clé : un 500 ou un délai dépassé ne disent pas si le débit a eu lieu.
        assert_eq!(
            decider(&reponse(500), 1, false),
            Decision::Abandonner("issue inconnue")
        );
        assert_eq!(
            decider(&Issue::DelaiDepasse, 1, false),
            Decision::Abandonner("issue inconnue")
        );
        // Une connexion refusée n'a rien envoyé : on peut réessayer sans clé.
        assert_eq!(
            decider(&Issue::ConnexionRefusee, 1, false),
            Decision::Reessayer(Duration::from_millis(100))
        );
    }
}
