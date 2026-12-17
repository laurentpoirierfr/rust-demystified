---
title: "III.7.2 Les spans d'une commande"
weight: 2
---

# III.7.2 Les spans d'une commande

## Trois commandes à la fois

Trois commandes sont traitées en même temps par trois futurs, sur un seul
thread : la réservation, le paiement (10, 25 ou 30 ms), le bon de
préparation. D'abord avec des événements seuls
([`src/bin/spans.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/traces/src/bin/spans.rs)).
Sortie du script [`demo.sh`](../evenements/demo.sh) :
[`resultats.txt`](resultats.txt).

```text
== 2. les spans d'une commande
-- cargo run --release --bin spans
-- sans span
 INFO stock réservé
 INFO stock réservé
 INFO stock réservé
 INFO paiement accepté
 INFO bon de préparation émis
 INFO paiement accepté
 INFO paiement accepté
 INFO bon de préparation émis
 INFO bon de préparation émis
```

Neuf lignes, et aucun moyen de savoir quel paiement correspond à quelle
commande. Ajouter `numero` à chaque événement ne suffit pas : la fonction
qui paie ne connaît pas forcément le numéro, et une bibliothèque appelée
au milieu encore moins.

## `#[instrument]`

Un **span** est une période : il s'ouvre, se ferme, et peut contenir
d'autres spans. Tout événement émis pendant un span en hérite le contexte.
`#[instrument]` ouvre un span à chaque appel de la fonction, nommé comme
elle, avec ses arguments comme champs :

```rust
#[instrument(skip(paiement_ms))]
async fn payer(montant_centimes: u64, paiement_ms: u64) {
    attendre(paiement_ms).await;
    info!("paiement accepté");
}
```

```rust
#[instrument(skip(paiement_ms))]
async fn traiter(numero: u32, client: &str, paiement_ms: u64) {
    reserver(numero % 3 + 1).await;
    payer(3490, paiement_ms).await;
    attendre(10).await;
    info!("bon de préparation émis");
}
```

```text
-- avec #[instrument]
 INFO traiter{numero=1043 client="c-08"}:reserver: stock réservé articles=3
 INFO traiter{numero=1044 client="c-23"}:reserver: stock réservé articles=1
 INFO traiter{numero=1042 client="c-17"}:reserver: stock réservé articles=2
 INFO traiter{numero=1043 client="c-08"}:payer{montant_centimes=3490}: paiement accepté
 INFO traiter{numero=1043 client="c-08"}: bon de préparation émis
 INFO traiter{numero=1044 client="c-23"}:payer{montant_centimes=3490}: paiement accepté
 INFO traiter{numero=1042 client="c-17"}:payer{montant_centimes=3490}: paiement accepté
 INFO traiter{numero=1044 client="c-23"}: bon de préparation émis
 INFO traiter{numero=1042 client="c-17"}: bon de préparation émis
```

Chaque ligne porte le chemin de ses spans : `traiter{numero=1043}` puis
`payer`. `payer` n'a pas eu à connaître le numéro.

Ce n'est pas une variable de thread : les trois commandes partagent le même
thread, et leurs lignes s'intercalent. Un `#[instrument]` sur une fonction
`async` **entre** dans le span à chaque reprise du futur et en **sort** à
chaque `.await`. Pour un futur construit à la main, `.instrument(span)` fait
de même. En revanche, `span.enter()` gardé à travers un `.await` attacherait
le span à tout ce que le thread exécute entre-temps, d'autres commandes
comprises : c'est l'erreur classique, et la documentation de `tracing` la
signale.

## Une couche de plus : les durées

L'abonné est une pile de **couches** (`Layer`) : l'une écrit, une autre
filtre, une troisième exporte vers OpenTelemetry. On peut écrire la sienne ;
celle-ci note l'heure d'ouverture de chaque span et affiche sa durée à la
fermeture :

```rust
    fn on_close(&self, id: Id, ctx: Context<'_, S>) {
        let span = ctx.span(&id).unwrap();
        let debut = *span.extensions().get::<Instant>().unwrap();
        println!(
            "   fin de {:<9} {:>3} ms",
            span.name(),
            (debut.elapsed().as_millis() + 5) / 10 * 10
        );
    }
```

La requête HTTP ouvre elle-même un span, qui contient celui de la commande :

```text
-- une couche de plus : la durée de chaque span
 INFO requete{methode="POST" chemin="/commandes"}:traiter{numero=1045 client="c-41"}:reserver: stock réservé articles=2
   fin de reserver    0 ms
 INFO requete{methode="POST" chemin="/commandes"}:traiter{numero=1045 client="c-41"}:payer{montant_centimes=3490}: paiement accepté
   fin de payer      50 ms
 INFO requete{methode="POST" chemin="/commandes"}:traiter{numero=1045 client="c-41"}: bon de préparation émis
   fin de traiter    60 ms
   fin de requete    60 ms
```

C'est exactement ce qu'envoie une couche OpenTelemetry
(`tracing-opentelemetry`) à Jaeger ou Tempo : des spans imbriqués, avec
leurs champs et leurs durées, qui montrent que la requête a passé 50 de ses
60 ms à attendre la banque. Avec la propagation du contexte dans les
en-têtes HTTP, la trace continue dans le service appelé.
