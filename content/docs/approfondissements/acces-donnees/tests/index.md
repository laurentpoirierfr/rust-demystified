---
title: "V.4.3 Une base par test"
weight: 3
---

# V.4.3 Une base par test

## `#[sqlx::test]`

Tester l'accès aux données demande une vraie base : une simulation ne dit
rien des contraintes, des verrous ou des types de PostgreSQL. Mais des tests
qui partagent une base se gênent : l'un insère ce que l'autre compte.

`#[sqlx::test]` donne à **chaque test sa propre base** : il la crée sur le
serveur de `DATABASE_URL`, y applique les migrations du projet, charge les
**fixtures** demandées, passe une réserve de connexions au test, et
supprime la base si le test réussit
([`tests/commandes.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/acces-donnees/tests/commandes.rs)) :

```rust
#[sqlx::test(fixtures("catalogue"))]
#[ignore = "demande un PostgreSQL (DATABASE_URL)"]
async fn sans_stock_rien_n_est_ecrit(base: PgPool) -> sqlx::Result<()> {
```

La fixture est un fichier SQL, `tests/fixtures/catalogue.sql`, qui insère
deux produits, dont un seul moulin. Les tests sont marqués `#[ignore]` :
`cargo test` les saute sans base, `cargo test -- --ignored` les lance.
Ils compilent hors ligne grâce au cache `.sqlx`, et ne demandent un
serveur qu'à l'exécution. Sortie du script
[`demo.sh`](../verifiees/demo.sh) : [`resultats.txt`](resultats.txt).

```text
== 3. une base par test
-- SQLX_OFFLINE=true DATABASE_URL=…/postgres cargo test -- --ignored --nocapture
   commander_baisse_le_stock : base _sqlx_test_…
   sans_stock_rien_n_est_ecrit : base _sqlx_test_…
   vingt_clients_pour_le_dernier_moulin : base _sqlx_test_…
   test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in …s
-- bases de test restantes : 0
```

Trois tests, trois bases au nom aléatoire (masqué ici), exécutés en
parallèle comme tous les tests Rust, puis supprimés. Une base qui reste
après un échec permet d'aller voir ce qu'elle contient.

## La concurrence, sur une vraie base

Le dernier test lance vingt commandes simultanées du dernier moulin :

```rust
    for i in 0..20 {
        let base = base.clone();
        taches.spawn(async move { commander(&base, &format!("client-{i}"), "CAF-0042", 1).await });
    }
```

Une seule est acceptée, et le stock finit à 0, jamais à -1 : la mise à jour
conditionnelle `where stock >= $2` est atomique dans PostgreSQL. Ce test
n'aurait aucun sens contre une simulation en mémoire : c'est le
comportement de la base qu'on vérifie.

## Ou se trouve le serveur ?

`#[sqlx::test]` demande un serveur PostgreSQL ; il ne le démarre pas. Trois
façons de le fournir :

| Approche | Pour | Contre |
|---|---|---|
| un conteneur démarré par le script ou la CI (ici) | simple, un seul serveur pour tous les tests | une étape avant `cargo test` |
| `testcontainers` dans le test (chapitre III.8) | `cargo test` suffit | un conteneur par test ou par binaire de test, plus lent |
| un service de la CI (`services: postgres` de GitHub Actions) | rien à écrire | lié à la CI |

Les deux se combinent : un conteneur démarré une fois par `testcontainers`,
dont l'adresse sert de `DATABASE_URL` à `#[sqlx::test]`.

## Ce qu'il faut retenir du chapitre

- **`query!` interroge la base à la compilation** : colonne inconnue, type
  trop étroit, colonne nullable et type illisible deviennent des erreurs de
  compilation.
- **Les conversions suivent `From`** : un `int` dans un `i64` passe, un
  `bigint` dans un `i32` est refusé.
- **Le cache `.sqlx`** permet de compiler sans base, mais il peut décrire
  un schéma périmé : la CI lance `cargo sqlx prepare --check` sur une base
  migrée.
- **Les migrations** sont incluses dans le binaire et appliquées une fois ;
  une migration publiée ne se modifie plus, et une migration ratée est
  annulée en entier par PostgreSQL.
- **Étendre puis contracter** pour changer le schéma sans arrêter le
  service.
- **`#[sqlx::test]`** : une base neuve par test, migrée et remplie par des
  fixtures, supprimée après succès.
