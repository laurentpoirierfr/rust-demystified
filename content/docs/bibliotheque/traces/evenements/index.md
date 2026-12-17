---
title: "III.7.1 Des événements structurés"
weight: 1
---

# III.7.1 Des événements structurés

## Un message et des champs

([`src/bin/evenements.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/traces/src/bin/evenements.rs))

```rust
fn traiter(numero: u32, articles: u32, total_centimes: u64) {
    debug!(target: "stock", numero, articles, "réservation du stock");
    info!(numero, total_centimes, "commande acceptée");
    if total_centimes > 100_000 {
        warn!(numero, total_centimes, "montant inhabituel");
    }
}
```

Un événement a un **niveau** (`trace`, `debug`, `info`, `warn`, `error`), une
**cible** (par défaut le chemin du module ; ici `stock` pour la
réservation), un **message** fixe, et des **champs** nommés. Le message ne
contient pas les valeurs : `"commande acceptée"` est le même pour toutes les
commandes, et l'outil de recherche peut les compter ; le numéro est un champ,
qu'on filtre (`numero=1043`). Un champ s'écrit `nom` (une variable du même
nom), `nom = expression`, `%nom` (avec `Display`) ou `?nom` (avec `Debug`).

## Filtrer à l'exécution

Le filtre se lit en général dans la variable `RUST_LOG`
(`EnvFilter::from_default_env()`), sans recompiler. Le programme en essaie
trois. Sortie du script [`demo.sh`](demo.sh) : [`resultats.txt`](resultats.txt).

```text
== 1. des événements structurés
-- cargo run --release --bin evenements
-- filtre "info"
 INFO evenements: commande acceptée numero=1042 total_centimes=3690
 INFO evenements: commande acceptée numero=1043 total_centimes=250000
 WARN evenements: montant inhabituel numero=1043 total_centimes=250000
-- filtre "debug"
DEBUG stock: réservation du stock numero=1042 articles=2
 INFO evenements: commande acceptée numero=1042 total_centimes=3690
DEBUG stock: réservation du stock numero=1043 articles=1
 INFO evenements: commande acceptée numero=1043 total_centimes=250000
 WARN evenements: montant inhabituel numero=1043 total_centimes=250000
-- filtre "warn,stock=debug"
DEBUG stock: réservation du stock numero=1042 articles=2
DEBUG stock: réservation du stock numero=1043 articles=1
 WARN evenements: montant inhabituel numero=1043 total_centimes=250000
```

Le troisième filtre est celui d'un incident : tout le service au niveau
`warn`, sauf le module soupçonné, au niveau `debug`. Les dépendances
(`hyper`, `sqlx`…) sont instrumentées avec `tracing` elles aussi, et se
règlent de la même façon (`warn,hyper=info`).

## Pour les machines : JSON

Changer de format, c'est changer d'abonné ; l'instrumentation ne bouge pas :

```text
-- format JSON, filtre "info"
{"level":"INFO","fields":{"message":"commande acceptée","numero":1043,"total_centimes":250000},"target":"evenements"}
{"level":"WARN","fields":{"message":"montant inhabituel","numero":1043,"total_centimes":250000},"target":"evenements"}
```

Les champs gardent leur type : `numero` est un nombre JSON, pas un morceau de
texte à découper par une expression régulière. Les horodatages sont
désactivés ici (`without_time`) pour que la sortie soit reproductible ; en
production, on les garde.

## Ce que coûte un événement

```text
-- coût par appel, filtre "info", sortie vers io::sink
   debug!, désactivé                       0.7 ns
   info!, formaté et écrit               600.0 ns
   format! de la même ligne               38.7 ns
```

- Un événement **désactivé** coûte moins d'une nanoseconde : chaque appel
  garde en cache, dans une variable statique, l'avis de l'abonné. Les
  arguments ne sont pas évalués. On peut laisser des `debug!` partout.
- Un événement **écrit** coûte 600 à 700 ns (deux exécutions), quinze fois
  un `format!` : filtrage, visite des champs, mise en forme, verrou de la
  sortie. À 10 000 requêtes par seconde et 5 lignes chacune, c'est 3 % d'un
  cœur. Au-delà, on écrit dans un thread à part (`tracing-appender`), et l'on
  garde le niveau `info` pour ce qui sert vraiment.
