---
title: "II.14.2 Mille e-mails : combiner les futures"
weight: 2
---

# II.14.2 Mille e-mails : combiner les futures

## Un par un

L'envoi simulé attend 20 ms la réponse du serveur, et refuse une adresse sur
250 ([`src/lib.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/asynchrone/src/lib.rs)) :

```rust
pub async fn envoyer(commande: u32) -> Result<u32, String> {
    tokio::time::sleep(LATENCE).await;
    if commande.is_multiple_of(250) {
        Err(format!("commande {commande} : adresse refusée"))
    } else {
        Ok(commande)
    }
}
```

Le premier réflexe est une boucle : `for commande in 1..=100 {
envoyer(commande).await }`. Sortie du script
[`demo.sh`](../futures/demo.sh) : [`resultats.txt`](resultats.txt).

```text
== 2. mille e-mails : combiner les futures
-- cargo run --release --bin courriels
-- serveur de messagerie : 20 ms par e-mail
   100 e-mails, un par un (await dans une boucle) : 100 envoyés · 2131 ms
```

`.await` attend la fin d'un envoi avant de commencer le suivant : c'est
asynchrone, mais **séquentiel**. Le thread est libre pendant l'attente, mais
rien d'autre ne lui est confié. `async` ne rend pas un code concurrent ;
il permet de l'écrire.

## Mille tâches

`tokio::spawn`, ou un `JoinSet` qui en garde la liste, confie chaque future
à l'exécuteur comme une **tâche** indépendante : toutes avancent ensemble,
réparties sur les threads de Tokio
([`src/bin/courriels.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/asynchrone/src/bin/courriels.rs)) :

```rust
    let mut taches = JoinSet::new();
    for commande in 1..=1000 {
        taches.spawn(envoyer(commande));
    }
```

```text
   1000 e-mails, 1000 tâches (JoinSet) : 996 envoyés · 24 ms
   refusés : ["commande 250 : adresse refusée", "commande 500 : adresse refusée", "commande 750 : adresse refusée", "commande 1000 : adresse refusée"]
```

Mille envois en 24 ms, soit à peine plus qu'un seul : les mille attentes se
recouvrent. Les erreurs ne sont pas perdues : chaque tâche rend son
`Result`, recueilli par `join_next`. Avec un vrai serveur, il faudrait
limiter le nombre d'envois simultanés (un `Semaphore` de Tokio) pour ne pas
le submerger.

## `join!` : attendre tout

Pour quelques futures **différentes** à mener de front, sans créer de
tâches, `join!` les interroge à tour de rôle dans la tâche courante, et rend
tous les résultats :

```rust
    let (email, facture, stock) = tokio::join!(
        envoyer(1001),
        async {
            tokio::time::sleep(Duration::from_millis(30)).await;
            "facture générée"
        },
        async {
            tokio::time::sleep(Duration::from_millis(10)).await;
            "stock réservé"
        },
    );
```

```text
-- join! : Ok(1001), "facture générée", "stock réservé" · 30 ms
```

30 ms : la durée de la plus longue, et non la somme (60 ms).

## `select!` : la première qui termine

`select!` attend plusieurs futures et garde la **première** qui termine ;
les autres sont **abandonnées** : détruites, sans être menées à leur terme.
C'est la façon de poser un délai d'expiration :

```rust
        tokio::select! {
            r = envoyer(1002) => println!("-- select!, délai {delai} ms : envoyé {r:?} · {} ms", debut.elapsed().as_millis()),
            _ = tokio::time::sleep(Duration::from_millis(delai)) => {
                println!("-- select!, délai {delai} ms : abandon, serveur trop lent · {} ms", debut.elapsed().as_millis())
            }
        }
```

```text
-- select!, délai 50 ms : envoyé Ok(1002) · 21 ms
-- select!, délai 5 ms : abandon, serveur trop lent · 6 ms
```

Abandonner une future, c'est la détruire entre deux `.await` : elle
s'arrête là où elle attendait, et ses valeurs locales sont libérées.
C'est commode, et c'est un piège : une future qui avait écrit la moitié
d'un message, ou retiré un article du stock avant d'attendre, s'arrête au
milieu. La documentation de Tokio précise, pour chaque fonction, si elle est
« sûre à l'abandon » (*cancel safe*).

> [!NOTE]
> `tokio::time::timeout(Duration, future)` fait la même chose que ce
> `select!`, en une ligne, et rend un `Result`.
