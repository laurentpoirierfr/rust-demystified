---
title: "V.7.3 Des journaux reliés aux traces"
weight: 3
---

# V.7.3 Des journaux reliés aux traces

## Des journaux JSON

Le chapitre III.7 a montré des journaux structurés lisibles par un humain.
En production, ils sont lus par une machine (Loki, Elasticsearch, le
service de journaux du fournisseur de nuage) : une ligne JSON par
événement, avec les champs du span courant. Sortie du script
[`demo.sh`](../traces/demo.sh) : [`resultats.txt`](resultats.txt).

```text
-- journal de vitrine, une ligne JSON
```

```text
   {"timestamp":"2026-12-18T12:15:11.537330Z","level":"INFO","message":"fiche demandée","reference":"THE-0001","span":{"http.request.method":"GET","http.route":"/fiche/{reference}","otel.kind":"server","otel.name":"GET /fiche/{reference}","trace_id":"c02cc94806c81ab1dc3a1c01fe5fc5be","name":"requete"}}
```

Le champ qui compte est `trace_id` : le middleware l'enregistre dans le
span de chaque requête, et chaque ligne de journal émise pendant cette
requête le porte.

## D'un journal à la trace, et retour

Une alerte signale des 404 sur la vitrine. On prend l'identifiant de trace
de la ligne en cause, et on le cherche dans les journaux des **deux**
services :

```text
-- grep c02cc94806c81ab1dc3a1c01fe5fc5be dans les journaux des deux services
   INFO  fiche demandée  (/fiche/{reference})
   WARN  produit sans stock connu  (/fiche/{reference})
   WARN  référence inconnue  (/stock/{reference})
```

Toute l'histoire de la requête, dans l'ordre, à travers les services. Le
même identifiant ouvre la trace dans Jaeger, pour voir les durées. Les
outils d'observabilité font ce lien en un clic : un bouton « voir la trace »
sur chaque ligne de journal, et « voir les journaux » sur chaque span. Le
service stock n'a rien fait pour connaître cet identifiant : il l'a reçu
dans l'en-tête `traceparent`.

## Le programme qui perd ses traces

L'exportateur n'envoie pas chaque span tout de suite : il les accumule et
les envoie par lots, toutes les quelques secondes, depuis une tâche de
fond. Un programme court (une tâche planifiée, un outil en ligne de
commande, une fonction serverless) peut se terminer avant le premier
envoi ([`src/bin/courte.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/observabilite/src/bin/courte.rs)) :

```text
-- courte avec
-- courte sans
-- services connus de Jaeger : {"services":["courte-avec"]}
```

`courte-sans` a bien produit son span, mais il est resté dans la file
quand le programme s'est terminé. La correction est une ligne, à ne jamais
oublier en fin de `main`, y compris dans un service qui s'arrête sur un
signal :

```rust
    if mode == "avec" {
        fournisseur.shutdown().unwrap();
    }
```

`shutdown()` vide la file et attend l'envoi. Les services de la
démonstration l'appellent après l'arrêt propre d'axum
(`with_graceful_shutdown`, chapitre III.5) : sans lui, les traces des
dernières requêtes avant un déploiement disparaîtraient, juste quand on
en a besoin.

## Ce qu'il faut retenir du chapitre

- **Trois signaux, une norme** : traces, métriques et journaux, émis via
  OpenTelemetry et `tracing`, envoyés en OTLP à l'outil de son choix.
- **Une trace traverse les services** grâce à l'en-tête `traceparent`,
  injecté et extrait dans une couche commune ; un oubli coupe la trace en
  deux.
- **Les métriques RED** : un compteur et un histogramme par route, qu'on
  additionne entre instances.
- **Une étiquette a peu de valeurs** : la route, jamais le chemin ni un
  identifiant (12 séries contre 2 400).
- **Le `trace_id` dans chaque journal** relie une ligne de journal à sa
  trace, et aux journaux des autres services.
- **`shutdown()`** en fin de programme, sans quoi les derniers spans sont
  perdus.
