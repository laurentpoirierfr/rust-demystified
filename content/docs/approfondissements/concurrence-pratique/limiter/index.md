---
title: "V.2.3 Limiter les appels simultanés"
weight: 3
---

# V.2.3 Limiter les appels simultanés

## Le prestataire de paiement

Cent paiements à envoyer. Le prestataire met 10 ms par paiement et n'en
accepte que **huit à la fois** par client ; au-delà, il répond `429 Too
Many Requests`. C'est le cas de presque toutes les API externes. Le
prestataire est simulé, il compte les paiements en cours
([`src/bin/limiter.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/concurrence-pratique/src/bin/limiter.rs)).

Sortie du script [`demo.sh`](../repartition/demo.sh) :
[`resultats.txt`](resultats.txt).

```text
== 3. limiter les appels simultanés
-- cargo run --release --bin limiter
-- 100 paiements ; le prestataire : 10 ms chacun, 8 à la fois au plus, sinon 429
   stratégie                          refus  simultanés  tâches vivantes      durée
   un par un                              0           1                0    1123 ms
   tous en même temps                    92           8               10      11 ms
```

Un par un, tout passe, en 1,1 seconde. Tous en même temps (une tâche
`tokio::spawn` par paiement, réunies dans un `JoinSet`), 92 paiements sur
100 sont refusés en 11 ms : le prestataire en a accepté 8 et refusé les
autres aussitôt.

## Le sémaphore

`tokio::sync::Semaphore` distribue un nombre fixe de **jetons**. Un
paiement prend un jeton avant d'appeler le prestataire et le rend en
terminant, quand le jeton est détruit :

```rust
        let jeton_avant = if avant {
            Some(Arc::clone(&jetons).acquire_owned().await.unwrap())
```

```text
   Semaphore(8), jeton dans la tâche      0           8              100     146 ms
   Semaphore(8), jeton avant spawn        0           8                8     147 ms
```

Aucun refus, en 146 ms : 13 vagues de 8 paiements de 10 ms, plus le temps
de réveil des tâches. Les deux variantes donnent le même résultat au
prestataire, mais pas à la mémoire du service :

- **jeton dans la tâche** : les 100 tâches sont créées d'un coup et 92
  attendent leur jeton. Avec un million de paiements, un million de tâches
  attendraient.
- **jeton avant `spawn`** : la boucle attend un jeton avant de créer la
  tâche. Jamais plus de 8 tâches vivantes, et la boucle qui produit les
  paiements ralentit d'elle-même : c'est la contre-pression de la page
  précédente, version asynchrone.

## Une limite trop haute

```text
   Semaphore(12), jeton avant spawn      92           8                9      11 ms
```

Avec 12 jetons pour un prestataire qui en accepte 8, on s'attend à quelques
refus. Il y en a 92, autant que sans limite. Un paiement refusé **rend son
jeton aussitôt**, et le suivant part, est refusé à son tour : toute la file
s'écoule en refus pendant que les 8 premiers paiements occupent le
prestataire. Une limite n'aide que si elle est **sous** celle du service ;
et un refus doit être suivi d'une attente (une nouvelle tentative après un
délai croissant, chapitre III.6), pas d'un appel immédiat.

## Quel outil pour quelle situation

| Situation | Outil | Pourquoi |
|---|---|---|
| calcul sur des données en mémoire | rayon, `par_iter` | vol de travail, aucun thread à gérer |
| calcul aux coûts très inégaux | rayon et `with_max_len`, travail trié | rayon ne découpe plus un morceau commencé |
| quelques threads de longue durée | `std::thread::scope` ou `spawn` | simple, sans dépendance |
| étapes reliées par des files | canaux bornés, crossbeam si plusieurs consommateurs | contre-pression, `select!` |
| entrées-sorties nombreuses (réseau, base) | tâches Tokio, `JoinSet` | des milliers d'attentes pour quelques threads |
| ressource externe limitée | `Semaphore`, jeton pris avant `spawn` | borne les appels et les tâches |
| calcul lourd dans un service Tokio | `spawn_blocking` ou rayon, résultat par `oneshot` | ne pas geler l'exécuteur (chapitre III.5) |

## Ce qu'il faut retenir du chapitre

- **Des parts égales d'éléments ne sont pas des parts égales de travail** :
  16 tranches fixes donnent × 1,8, la tranche la plus lourde fixe la durée.
- **rayon répartit, mais cesse de découper** un morceau commencé :
  `with_max_len(1)` fait passer le calcul inégal de × 2,6 à × 5,9 ; sur un
  travail égal, `par_iter` atteint × 12.
- **Plusieurs consommateurs** : un récepteur `mpsc` derrière un `Mutex`
  est quatre fois plus lent que le canal mpmc de crossbeam.
- **Un canal borné** impose la contre-pression : 64 commandes en attente au
  plus, contre 19 988 sans borne.
- **`select!` choisit au hasard** parmi les branches prêtes ;
  `select_biased!` donne une priorité.
- **Un sémaphore** sous la limite du prestataire : 0 refus au lieu de 92,
  et un jeton pris avant `spawn` borne aussi le nombre de tâches. Au-dessus
  de la limite, les refus libèrent les jetons et tout échoue.
