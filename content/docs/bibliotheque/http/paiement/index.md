---
title: "III.6.2 Appeler le paiement avec reqwest"
weight: 2
---

# III.6.2 Appeler le paiement avec reqwest

## Le service de la banque

Le service de paiement est simulé par un second routeur axum, dans le même
processus. Son comportement dépend du numéro de commande, pour une
démonstration reproductible :

| Commande | Comportement de la banque |
|---|---|
| 1 | répond tout de suite |
| 2 | 503 (surcharge) à la première tentative, puis répond |
| 4 | 402 : montant au-delà du plafond |
| 3 et 5 | 700 ms de traitement ; le débit, confié à une tâche, va au bout même si le client est parti |
| 6 | 700 ms de traitement, dans le gestionnaire lui-même |

## Le client : délai, tentatives, refus

([`src/bin/paiement.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/http-boutique/src/bin/paiement.rs))

```rust
    for tentative in 1..=3 {
        if tentative > 1 {
            tokio::time::sleep(Duration::from_millis(100 * 2u64.pow(tentative - 2))).await;
        }
        let mut requete = client
            .post(format!("http://{adresse}/paiements"))
            .timeout(Duration::from_millis(500))
            .json(&DemandePaiement {
                commande,
                montant_centimes,
            });
        if cle {
            requete = requete.header("idempotency-key", format!("commande-{commande}"));
        }
        match requete.send().await {
            Ok(r) if r.status().is_success() => {
                journal.push(format!("{}", r.status()));
                return (Ok(r.json().await.unwrap()), journal);
            }
            Ok(r) if r.status().is_client_error() => {
                let statut = r.status();
                journal.push(format!("{statut}"));
                return (
                    Err(ErreurPaiement::Refuse(r.text().await.unwrap())),
                    journal,
                );
            }
            Ok(r) => derniere = format!("{}", r.status()),
            Err(e) if e.is_timeout() => derniere = "délai dépassé".into(),
            Err(e) => derniere = e.to_string(),
        }
        journal.push(derniere.clone());
    }
```

Trois règles :

- **un délai par tentative** (500 ms) : sans lui, `reqwest` attend
  indéfiniment ;
- **une attente croissante** entre deux tentatives (100 ms, puis 200 ms),
  pour ne pas accabler un service déjà en difficulté ; en production, on y
  ajoute une part de hasard, pour que mille clients ne réessaient pas au
  même instant ;
- **ne pas réessayer un refus** : une erreur 4xx dit que la demande est
  fausse, elle le restera. Seuls les 5xx, les délais et les erreurs de
  connexion se réessaient.

Sortie du script [`demo.sh`](../catalogue/demo.sh) :
[`resultats.txt`](resultats.txt).

```text
== 2. appeler le paiement avec reqwest
-- cargo run --release --bin paiement
-- commande 1 (normale) : 0 ms
   tentatives : 200 OK
   payée : pay-1
-- commande 2 (surcharge passagère) : 100 ms
   tentatives : 503 Service Unavailable → 200 OK
   payée : pay-2
-- commande 4 (au-delà du plafond) : 0 ms
   tentatives : 402 Payment Required
   refusée : plafond dépassé
-- commande 3 (lente, sans clé) : 1800 ms
   tentatives : délai dépassé → délai dépassé → délai dépassé
   service indisponible : délai dépassé
-- commande 5 (lente, avec clé) : 1800 ms
   tentatives : délai dépassé → délai dépassé → délai dépassé
   service indisponible : délai dépassé
-- commande 6 (lente, traitée dans le gestionnaire) : 1800 ms
   tentatives : délai dépassé → délai dépassé → délai dépassé
   service indisponible : délai dépassé
```

La surcharge passagère coûte 100 ms et passe inaperçue du client. Le refus
n'est pas réessayé. Les commandes lentes échouent pour le client, au bout de
1,8 s (trois délais et deux attentes). Mais côté banque :

```text
-- débits pour la commande 1 : 1
-- débits pour la commande 2 : 1
-- débits pour la commande 3 : 3
-- débits pour la commande 4 : 0
-- débits pour la commande 5 : 1
-- débits pour la commande 6 : 0
```

## Un délai dépassé n'est pas un échec

- **Commande 3** : le client a cru à trois échecs ; la banque a débité
  **trois fois**. Un délai dépassé dit seulement que la réponse n'est pas
  arrivée à temps, pas que rien n'a été fait. Réessayer une opération qui
  n'est pas idempotente multiplie ses effets.
- **Commande 5** : la même chose, avec un en-tête `Idempotency-Key` stable
  d'une tentative à l'autre (le numéro de commande). La banque reconnaît la
  clé et ne débite **qu'une fois**. C'est la seule façon sûre de réessayer
  un paiement ; le client devra ensuite demander l'état du paiement, au
  lieu de conclure à l'échec.
- **Commande 6** : aucun débit. Quand le client raccroche, `hyper` abandonne
  le futur du gestionnaire à son prochain `.await` (page
  [III.5.2](../../tokio/canaux/)) : le sommeil n'est jamais repris, le débit
  jamais exécuté. Un travail qui doit aller au bout quoi qu'il arrive se
  confie à une tâche (`tokio::spawn`), comme pour les commandes 3 et 5 ; un
  travail qui doit s'arrêter avec la requête reste dans le gestionnaire.
  Dans les deux cas, le code doit supporter d'être interrompu à chaque
  `.await`.
