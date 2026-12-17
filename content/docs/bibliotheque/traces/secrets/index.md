---
title: "III.7.3 Pas de données sensibles"
weight: 3
---

# III.7.3 Pas de données sensibles

## Ce que `#[instrument]` journalise sans qu'on le demande

Par défaut, `#[instrument]` enregistre **tous** les arguments de la fonction,
avec leur `Debug`. Et `#[derive(Debug)]` affiche tous les champs
([`src/bin/secrets.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/traces/src/bin/secrets.rs)) :

```rust
#[instrument]
fn payer_naif(client: &ClientNaif, montant_centimes: u64) {
    info!("paiement accepté");
}
```

Sortie du script [`demo.sh`](../evenements/demo.sh) :
[`resultats.txt`](resultats.txt).

```text
== 3. pas de données sensibles
-- cargo run --release --bin secrets
-- #[instrument] sur des types naïfs
 INFO payer_naif{client=ClientNaif { id: "c-17", email: "alice.martin@example.org", carte: "4970101234569012" } montant_centimes=3490}: paiement accepté
```

Une ligne anodine, « paiement accepté », et voilà dans les journaux une
adresse électronique (une donnée personnelle, au sens du RGPD) et un numéro
de carte complet (interdit par la norme PCI DSS). Les journaux sont copiés,
indexés, conservés des mois, lus par bien plus de monde que la base de
données. Personne n'a écrit `info!(carte)` : un attribut et un `derive` y
ont suffi.

## Choisir ce qu'on journalise

Trois défenses, cumulées :

```rust
#[instrument(skip(client), fields(client = %client.id, carte = %fin_de_carte(&client.carte)))]
fn payer(client: &Client, montant_centimes: u64) {
    info!("paiement accepté");
    info!(?client, "pour mémoire");
}
```

- **`skip`** (ou `skip_all`) écarte un argument ; **`fields`** dit
  exactement ce qu'on en garde : l'identifiant du client, les quatre
  derniers chiffres de la carte. Une règle d'équipe simple :
  `#[instrument(skip_all, fields(…))]` partout où passe une donnée client.
- **`Secret<T>`** enveloppe une valeur sensible, avec un `Debug` qui ne
  l'affiche jamais
  ([`src/lib.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/traces/src/lib.rs)).
  Même un `?client` oublié ne fuit plus :

```text
-- skip(client), champs choisis, Secret<T>
 INFO payer{montant_centimes=3490 client=c-17 carte=****9012}: paiement accepté
 INFO payer{montant_centimes=3490 client=c-17 carte=****9012}: pour mémoire client=Client { id: "c-17", email: [masqué], carte: [masqué] }
```

- **Pas de `Display`** : `Secret<T>` ne l'implémente pas, si bien que
  l'afficher avec `%` est refusé à la compilation :

```text
-- cargo build --features refus --example secret_affiche
error[E0277]: `Secret<String>` doesn't implement `std::fmt::Display`
   --> traces/refus/secret_affiche.rs:6:5
    |
  6 |     tracing::info!(%carte, "paiement");
    |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    |     |
    |     the trait `std::fmt::Display` is not implemented for `Secret<String>`
    |     required by a bound introduced by this call
```

Pour lire la valeur, il faut appeler `exposer()`, un mot qu'une revue de
code repère. La crate `secrecy` offre ce type, et efface en plus la valeur
de la mémoire à sa destruction. Le système de types (chapitre II.8) fait ici
ce qu'une consigne ne garantit pas : la donnée sensible ne peut sortir que
par un chemin visible.

## Ce qu'il faut retenir du chapitre

- **`tracing` sépare l'instrumentation et l'abonné** : le code émet, le
  programme choisit le filtre, le format et la destination.
- **Un message fixe et des champs typés** : `info!(numero, "commande
  acceptée")`, pas `info!("commande {numero} acceptée")`. En JSON, les
  champs gardent leur type.
- **Le filtre se règle à l'exécution** (`RUST_LOG=warn,stock=debug`) ; un
  événement désactivé coûte moins d'une nanoseconde, un événement écrit
  600 à 700 ns.
- **Les spans donnent le contexte** : `#[instrument]` ou `.instrument()`,
  qui suivent le futur d'un `.await` à l'autre, jamais `enter()` à travers
  un `.await`.
- **Des couches** : écrire, filtrer, mesurer, exporter vers OpenTelemetry.
- **`#[instrument]` journalise tous les arguments par leur `Debug`** : une
  adresse et un numéro de carte en clair, sans un seul `info!(carte)`.
  `skip_all` et des `fields` choisis ; `Secret<T>` sans `Display`, refusé
  à la compilation.
