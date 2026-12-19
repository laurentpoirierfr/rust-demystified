---
title: "VI.23.3 Réessayer, ou pas"
weight: 3
---

# VI.23.3 Réessayer, ou pas

*Reprend le chapitre [III.6 HTTP](../../../../bibliotheque/http/) · politique de nouvelles tentatives, idempotence, `Retry-After`*

## L'énoncé

Écrire `decider(issue, tentative, cle_idempotence) -> Decision` pour les appels au prestataire de paiement : réussi, réessayer après une attente, ou abandonner avec une raison. Quatre tentatives au plus, une attente qui double à partir de 100 ms, `Retry-After` respecté pour un 429.

## Les tests à faire passer

Ils sont dans [`src/vi23_http/reessai.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/exercices/src/vi23_http/reessai.rs), sous la solution : écrire sa propre version dans un projet à part, avec ces tests, puis `cargo test`.

```rust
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
```

{{% details title="Un indice" %}}
Trois familles : ce qui n'a rien envoyé (connexion refusée), ce que le serveur a refusé (4xx), et ce dont on ignore l'issue (5xx, délai dépassé). Pour la dernière, seule une clé d'idempotence rend le nouvel essai sûr.
{{% /details %}}

{{% details title="La solution" %}}
```rust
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
```

La décision est une fonction pure, testée sans réseau ni horloge : c'est elle qui porte la règle, la boucle d'appel autour se contente de l'appliquer. Une erreur 4xx dit que la requête est fausse : la renvoyer donnera la même réponse. Un 500 ou un délai dépassé ne disent pas si le débit a eu lieu : sans clé d'idempotence, réessayer pourrait débiter deux fois, et l'issue doit être vérifiée autrement. Une connexion refusée n'a rien transmis, et se réessaie toujours. L'attente qui double (100, 200, 400 ms) laisse au prestataire le temps de se rétablir ; en production, on y ajoute un peu de hasard, pour que mille clients ne réessaient pas à la même milliseconde.

Sortie du script [`demo.sh`](../fiche/demo.sh) : [`resultats.txt`](resultats.txt).

```text
-- cargo test vi23_http::reessai::
   test vi23_http::reessai::tests::ce_qu_on_ne_reessaie_pas ... ok
   test vi23_http::reessai::tests::ce_qu_on_reessaie ... ok
   test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; … filtered out; finished in …s
```
{{% /details %}}

## Ce qu'il faut retenir du chapitre

- Une erreur qui implémente `IntoResponse` porte son statut et son corps : le gestionnaire rend un `Result`, et `?` suffit. `tower::ServiceExt::oneshot` teste le routeur sans ouvrir de port.
- L'extracteur `Json` distingue l'en-tête manquant (415), le JSON mal formé (400) et le JSON qui n'a pas la forme attendue (422) ; les règles métier viennent ensuite, dans le gestionnaire.
- On réessaie ce qui n'a pas atteint le serveur, ou ce que le serveur a promis de traiter une seule fois (clé d'idempotence) ; jamais une erreur du client (4xx), et avec une attente qui double.
