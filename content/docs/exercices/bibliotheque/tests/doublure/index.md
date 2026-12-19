---
title: "VI.25.3 Les e-mails de confirmation"
weight: 3
---

# VI.25.3 Les e-mails de confirmation

*Reprend le chapitre [III.8 Les tests](../../../../bibliotheque/tests/) · trait injecté, doublure de test, panne simulée*

## L'énoncé

Écrire `confirmer(commandes, messagerie: &dyn Messagerie) -> Result<u32, String>`, qui envoie un e-mail par commande payée et rend leur nombre, et une `MessagerieDeTest` qui note les envois et peut tomber en panne après un nombre donné d'envois.

## Les tests à faire passer

Ils sont dans [`src/vi25_tests/doublure.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/exercices/src/vi25_tests/doublure.rs), sous la solution : écrire sa propre version dans un projet à part, avec ces tests, puis `cargo test`.

```rust
#[cfg(test)]
mod tests {
    use super::*;

    const COMMANDES: [(u32, &str, bool); 3] = [
        (1041, "ana@exemple.fr", true),
        (1042, "ben@exemple.fr", false),
        (1043, "chloe@exemple.fr", true),
    ];

    #[test]
    fn un_e_mail_par_commande_payee() {
        let messagerie = MessagerieDeTest::default();
        assert_eq!(confirmer(&COMMANDES, &messagerie), Ok(2));
        let envois = messagerie.envois.borrow();
        assert_eq!(
            envois[1],
            (
                "chloe@exemple.fr".to_string(),
                "Commande 1043 confirmée".to_string()
            )
        );
    }

    #[test]
    fn la_panne_est_remontee() {
        let messagerie = MessagerieDeTest {
            panne_apres: Some(1),
            ..Default::default()
        };
        assert_eq!(
            confirmer(&COMMANDES, &messagerie),
            Err("serveur SMTP indisponible".into())
        );
        assert_eq!(messagerie.envois.borrow().len(), 1);
    }
}
```

{{% details title="Un indice" %}}
`Messagerie::envoyer` prend `&self` : la doublure note les envois dans un `RefCell<Vec<_>>`. `..Default::default()` complète les autres champs.
{{% /details %}}

{{% details title="La solution" %}}
```rust
use std::cell::RefCell;

/// Ce dont la confirmation a besoin pour prévenir le client.
pub trait Messagerie {
    fn envoyer(&self, destinataire: &str, sujet: &str) -> Result<(), String>;
}

/// Confirme une commande payée : un e-mail au client. Rend le nombre d'e-mails envoyés.
pub fn confirmer(
    commandes: &[(u32, &str, bool)],
    messagerie: &dyn Messagerie,
) -> Result<u32, String> {
    let mut envoyes = 0;
    for &(numero, email, payee) in commandes {
        if payee {
            messagerie.envoyer(email, &format!("Commande {numero} confirmée"))?;
            envoyes += 1;
        }
    }
    Ok(envoyes)
}

/// La doublure des tests : elle note ce qu'on lui demande, et peut échouer.
#[derive(Default)]
pub struct MessagerieDeTest {
    pub envois: RefCell<Vec<(String, String)>>,
    pub panne_apres: Option<usize>,
}

impl Messagerie for MessagerieDeTest {
    fn envoyer(&self, destinataire: &str, sujet: &str) -> Result<(), String> {
        let mut envois = self.envois.borrow_mut();
        if self.panne_apres.is_some_and(|n| envois.len() >= n) {
            return Err("serveur SMTP indisponible".into());
        }
        envois.push((destinataire.into(), sujet.into()));
        Ok(())
    }
}
```

La fonction ne connaît qu'un trait : en production, une implémentation SMTP ; en test, une doublure qui ne fait que noter. Les tests vérifient ce qui a été demandé (deux e-mails, dans l'ordre, au bon destinataire) sans serveur ni boîte de réception. La panne simulée vérifie le chemin d'erreur, le plus souvent oublié : `?` arrête la boucle au premier échec, et la doublure montre qu'un seul e-mail est parti. La signature dit aussi le défaut de ce code : après une panne, l'appelant ne sait pas quelles commandes ont été confirmées. Une boîte d'envoi persistante (*outbox*) règle ce problème.

Sortie du script [`demo.sh`](../table/demo.sh) : [`resultats.txt`](resultats.txt).

```text
-- cargo test vi25_tests::doublure::
   test vi25_tests::doublure::tests::la_panne_est_remontee ... ok
   test vi25_tests::doublure::tests::un_e_mail_par_commande_payee ... ok
   test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; … filtered out; finished in …s
```
{{% /details %}}

## Ce qu'il faut retenir du chapitre

- Une table de cas, chacun nommé, met les bornes côte à côte (49,99 € et 50 €, 30 kg et 30 kg plus 1 g) ; le nom dans le message d'`assert_eq!` dit lequel échoue.
- Une propriété (« la somme des parts est la remise ») se vérifie sur des milliers d'entrées tirées au hasard, valeurs extrêmes comprises ; proptest réduit un échec au plus petit cas.
- Une dépendance derrière un trait se remplace en test par une doublure qui note les appels et sait tomber en panne : on vérifie l'envoi, et aussi la panne.
