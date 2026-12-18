---
title: "V.5.2 Deux jeux d'adaptateurs"
weight: 2
---

# V.5.2 Deux jeux d'adaptateurs

## Les adaptateurs secondaires

Les adaptateurs **secondaires** sont ceux que le domaine appelle : stock,
commandes, notifications. Deux jeux implémentent les mêmes ports :

- **en mémoire** ([`service/src/memoire.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/hexagonale/service/src/memoire.rs)) :
  une table protégée par un `Mutex`, pour les tests et le développement ;
- **PostgreSQL** ([`service/src/postgres.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/hexagonale/service/src/postgres.rs)) :
  la réservation est une mise à jour conditionnelle, atomique dans la base.

```rust
    async fn reserver(&self, reference: &str, quantite: u32) -> Result<bool, ErreurInfra> {
        let r = sqlx::query(
            "update produit set stock = stock - $2 where reference = $1 and stock >= $2",
        )
```

Les erreurs de sqlx s'arrêtent à la frontière de l'adaptateur, converties
en `ErreurInfra`.

## L'adaptateur primaire

L'adaptateur **primaire** appelle le domaine : ici HTTP, avec axum
([`service/src/http.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/hexagonale/service/src/http.rs)). Il désérialise la
demande, appelle le cas d'usage, et traduit chaque erreur du domaine en
statut : une règle métier en 409 ou 422, une panne en 503. Il ne contient
aucune règle ; un second adaptateur primaire (une file de messages, une
ligne de commande) appellerait le même cas d'usage.

## L'assemblage

Le choix des adaptateurs se fait en un seul endroit, la **racine de
composition** : le `main`
([`service/src/bin/scenario.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/hexagonale/service/src/bin/scenario.rs)).

```rust
            let cas = PasserCommande {
                catalogue: MemoireCatalogue::avec(&PRODUITS),
                commandes: MemoireCommandes::default(),
                notifications: JournalNotifications::default(),
            };
```

Le même scénario, quatre commandes envoyées à l'adaptateur HTTP, avec
chacun des deux jeux. Sortie du script [`demo.sh`](../domaine/demo.sh) :
[`resultats.txt`](resultats.txt).

```text
== 2. deux jeux d'adaptateurs
-- cargo run --bin scenario -- memoire
-- adaptateurs en mémoire
   POST /commandes (alice) → 201 Created {"numero":1,"total_centimes":5490}
   POST /commandes (bruno) → 409 Conflict {"erreur":"stock insuffisant pour CAF-0042 : 1 demandé(s), 0 disponible(s)"}
   POST /commandes (chloé) → 422 Unprocessable Entity {"erreur":"produit inconnu : THE-0001"}
   POST /commandes (david) → 422 Unprocessable Entity {"erreur":"commande vide"}
   stock CAF-0042 : 0
   stock FIL-0007 : 490
   notification à alice : commande 1 confirmée, 54,90 €
-- DATABASE_URL=…/postgres cargo run --bin scenario -- postgres
-- adaptateurs PostgreSQL
…
-- les deux sorties, sans leur première ligne
   identiques : 7 lignes sur 7
```

Bruno demande dix filtres puis un moulin. Les filtres sont réservés, le
moulin manque, et le domaine rend les filtres : le stock de filtres finit à
490 (les dix d'Alice), pas à 480. Avec PostgreSQL comme en mémoire.

## Ce que coûte l'hexagone

L'architecture a un prix : un trait par port, un adaptateur par
technologie, des conversions d'erreurs à chaque frontière. Pour un service
qui ne fait que lire une table et la servir en JSON, c'est trop : axum et
sqlx dans un même module suffisent. Elle paie quand les règles métier sont
riches, qu'elles doivent être testées seules, ou qu'une technologie risque
de changer. La règle de la réservation, ici, est vérifiée en microsecondes
sans base, et la même suite vérifie que la base se comporte pareil : c'est
la page suivante.
