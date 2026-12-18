---
title: "V.7.1 Des traces distribuées"
weight: 1
---

# V.7.1 Des traces distribuées

## Spans et traces

Un **span** est une opération chronométrée : une requête reçue, un appel
sortant, une lecture en base. Il a un nom, un début, une durée, des
attributs, un parent. Une **trace** est l'arbre de tous les spans d'une
même requête, **à travers tous les services** qu'elle traverse.

Avec `tracing`, un span s'écrit comme au chapitre III.7 ; la couche
`tracing-opentelemetry` le transforme en span OpenTelemetry, et
l'exportateur OTLP l'envoie, par lots, au collecteur. Les noms d'attributs
suivent les **conventions sémantiques** d'OpenTelemetry
(`http.route`, `db.system`…), que tous les outils comprennent
([`src/lib.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/observabilite/src/lib.rs)) :

```rust
    let span = tracing::info_span!(
        "requete",
        otel.name = format!("{methode} {route}"),
        otel.kind = "server",
        http.request.method = %methode,
        http.route = %route,
        http.response.status_code = field::Empty,
        otel.status_code = field::Empty,
        trace_id = field::Empty,
    );
```

Le nom du span est la **route** (`/fiche/{reference}`), pas le chemin
(`/fiche/CAF-0042`) : un nom par opération, pas un par produit. On y
reviendra avec les métriques.

## Une requête, deux services

Trois requêtes, puis le programme
[`traces`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/observabilite/src/bin/traces.rs) lit les traces dans l'API de Jaeger
et les affiche en arbre. Sortie du script [`demo.sh`](demo.sh) :
[`resultats.txt`](resultats.txt).

```text
-- curl /fiche/CAF-0042
   CAF-0042 : 3490 centimes, stock 1 [200]
-- curl /fiche/THE-0001
    [404]
-- curl /fiche/FIL-0007?lent
   FIL-0007 : 3490 centimes, stock 500 [200]
-- traces vitrine
-- Jaeger : 3 trace(s) pour le service vitrine
```

```text
   vitrine  GET /fiche/{reference}                310 ms
              · INFO fiche demandée
   vitrine    calcul_prix                           6 ms
   vitrine    GET /stock/{reference}              304 ms
   stock        GET /stock/{reference}            302 ms
   stock          lecture_base                    301 ms
```

La réponse à la plainte se lit d'un coup d'œil : sur 310 ms, 301 sont
passées dans la lecture en base du service stock. Ni le calcul du prix, ni
le réseau, ni la vitrine. Sans trace, il aurait fallu comparer les journaux
des deux services à l'heure près, en espérant que les horloges s'accordent.

Les journaux émis pendant un span deviennent ses **événements** (`·`), et
le span dont la réponse est une erreur est marqué :

```text
   vitrine  GET /fiche/{reference}                 30 ms  ERREUR
              · INFO fiche demandée
              · WARN produit sans stock connu
   vitrine    calcul_prix                           6 ms
   vitrine    GET /stock/{reference}               23 ms
   stock        GET /stock/{reference}             22 ms  ERREUR
                  · WARN référence inconnue
   stock          lecture_base                     22 ms
```

## La propagation du contexte

Comment le span du service stock sait-il qu'il est l'enfant de l'appel de
la vitrine ? Par un en-tête HTTP, `traceparent` (norme W3C Trace
Context), qui porte l'identifiant de la trace et celui du span parent :

```text
traceparent: 00-<trace id, 32 hex>-<span id, 16 hex>-01
```

La vitrine l'**injecte** dans chaque requête sortante ; le stock
l'**extrait** de chaque requête entrante :

```rust
        let contexte = tracing::Span::current().context();
        global::get_text_map_propagator(|p| {
            p.inject_context(
                &contexte,
                &mut opentelemetry_http::HeaderInjector(&mut entetes),
            )
        });
```

```rust
    let parent = global::get_text_map_propagator(|p| {
        p.extract(&opentelemetry_http::HeaderExtractor(requete.headers()))
    });
    let _ = span.set_parent(parent);
```

Il suffit d'un client HTTP qui oublie l'injection pour couper la trace en
deux :

```text
-- sans propagation de traceparent (PROPAGER=non), sur un Jaeger neuf
…
-- Jaeger : 1 trace(s) pour le service vitrine
   trace 3579feea… : 3 spans, services vitrine
…
-- Jaeger : 1 trace(s) pour le service stock
   trace 37af4132… : 2 spans, services stock
```

Deux traces, deux identifiants, aucun lien : sur un vrai système, avec des
milliers de requêtes par seconde, impossible de savoir quel appel au stock
correspond à quelle fiche. C'est pourquoi la propagation se fait dans une
couche commune (un middleware, un client HTTP partagé), jamais à la main
dans chaque gestionnaire. Les files de messages ont le même besoin : le
`traceparent` voyage dans les en-têtes du message (chapitre V.12).
