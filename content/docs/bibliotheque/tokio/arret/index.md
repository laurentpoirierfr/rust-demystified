---
title: "III.5.3 L'arrêt propre"
weight: 3
---

# III.5.3 L'arrêt propre

## Pourquoi

À chaque déploiement, l'orchestrateur (Kubernetes, systemd) envoie
**SIGTERM** au processus, attend un délai de grâce (30 s par défaut pour
Kubernetes), puis le tue avec SIGKILL. Un service qui s'arrête au premier
signal perd les commandes en cours de préparation ; un service qui l'ignore
est tué au bout du délai, en plein travail.

L'arrêt propre tient en quatre temps : **ne plus accepter** de travail,
**finir** celui en cours, **abandonner** au-delà d'un délai, **sortir**.

## Annuler, en Rust

Un futur qu'on cesse d'attendre est **abandonné** (`drop`) : il ne reprend
jamais, ses destructeurs s'exécutent. `select!` attend plusieurs futurs et
abandonne les autres dès que l'un se termine. Pour annuler de l'extérieur,
`tokio_util` fournit un **jeton** (`CancellationToken`) que chaque tâche
surveille, et un **suivi** (`TaskTracker`) qui attend toutes les tâches
lancées par lui
([`src/bin/arret.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/tokio-boutique/src/bin/arret.rs)).

L'accueil des commandes surveille le jeton à chaque tour :

```rust
                tokio::select! {
                    _ = arret.cancelled() => break,
                    _ = intervalle.tick() => {
                        numero += 1;
                        let terminees = terminees.clone();
                        suivi.spawn(async move {
                            tokio::time::sleep(Duration::from_millis(duree_preparation)).await;
                            terminees.fetch_add(1, Ordering::Relaxed);
                        });
                    }
                }
```

`main` attend un signal, annule, puis attend les préparations, une seconde
au plus :

```rust
    arret.cancel();
    let acceptees = accueil.await.unwrap();
    suivi.close();
    let en_cours = suivi.len();
```

```rust
    match tokio::time::timeout(Duration::from_secs(1), suivi.wait()).await {
```

## Deux arrêts

Le script lance le service, lui envoie un signal au bout de 330 ms : SIGINT
(Ctrl-C) avec des préparations de 200 ms, puis SIGTERM avec des
préparations de 3 s. Sortie du script [`demo.sh`](../taches/demo.sh) :
[`resultats.txt`](resultats.txt).

```text
== 3. l'arrêt propre
-- arret 200 ; kill -INT après 330 ms
   0 ms : démarrage, préparation 200 ms
   330 ms : SIGINT reçu
   330 ms : accueil fermé après 7 commandes
   330 ms : 4 commandes en préparation, attente (1 s au plus)
   500 ms : arrêt propre, 7/7 commandes terminées
-- arret 3000 ; kill -TERM après 330 ms
   0 ms : démarrage, préparation 3000 ms
   330 ms : SIGTERM reçu
   330 ms : accueil fermé après 7 commandes
   330 ms : 7 commandes en préparation, attente (1 s au plus)
   1330 ms : délai dépassé, arrêt forcé, 0/7 commandes terminées
```

- **Premier cas** : l'accueil se ferme dans la milliseconde ; les quatre
  préparations en cours se terminent en 170 ms ; aucune commande perdue.
- **Second cas** : les préparations sont trop longues. Au bout du délai, le
  service abandonne : `main` se termine, et l'exécuteur abandonne les tâches
  restantes. Les 7 commandes acceptées ne sont pas finies : elles doivent
  pouvoir être reprises, ce qui suppose qu'elles aient été enregistrées
  avant d'être acceptées : c'est le motif de la boîte d'envoi, expliqué
  dans [Basic Knowledge](https://laurentpoirierfr.github.io/basic-knowledge/).

Le délai interne (1 s ici) doit rester **inférieur** au délai de grâce de
l'orchestrateur, pour que le service sorte de lui-même, en journalisant ce
qu'il abandonne, plutôt que d'être tué sans trace.

## Ce qu'il faut retenir du chapitre

- **Tokio est l'exécuteur** : `#[tokio::main]`, `tokio::spawn`, des tâches
  légères réparties sur un thread par cœur.
- **Ne jamais bloquer dans une tâche** : trois battements sur cinq perdus
  pendant un appel de 350 ms. `spawn_blocking` pour le calcul et les appels
  synchrones.
- **Ce qui traverse un `.await` doit être `Send`** : `Arc` et non `Rc`,
  le `Mutex` de Tokio ou un verrou relâché avant le `.await`.
- **Des canaux bornés** : la contre-pression ralentit le producteur au lieu
  de remplir la mémoire. `oneshot` pour une réponse, `watch` pour une
  configuration.
- **Un délai sur chaque attente** : `timeout` distingue réponse, abandon et
  dépassement.
- **Annuler, c'est abandonner un futur** : `select!`, `CancellationToken`.
- **L'arrêt propre** : sur SIGTERM, fermer l'accueil, finir le travail en
  cours (`TaskTracker`), abandonner après un délai inférieur à celui de
  l'orchestrateur.
