---
title: "V.5.3 Les tests de contrat"
weight: 3
---

# V.5.3 Les tests de contrat

## Un faux peut mentir

Les tests du domaine utilisent des faux. Ils ne valent que si les faux se
comportent comme les vrais adaptateurs. Un faux du catalogue qui retire du
stock sans vérifier qu'il y en a assez rendrait les tests du domaine verts,
et la production fausse.

Un **test de contrat** est une suite écrite une seule fois, pour le port,
et jouée contre **chaque** adaptateur
([`service/tests/contrat.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/hexagonale/service/tests/contrat.rs)) :

```rust
/// Le contrat du port Catalogue, sur un catalogue qui contient un seul moulin.
async fn contrat_catalogue(c: &impl Catalogue) {
    assert_eq!(
        c.prix_et_stock("THE-0001").await.unwrap(),
        None,
        "produit inconnu"
    );
    assert_eq!(c.prix_et_stock("CAF-0042").await.unwrap(), Some((3490, 1)));
    assert!(
        !c.reserver("CAF-0042", 2).await.unwrap(),
        "réserver plus que le stock"
    );
```

```rust
#[sqlx::test]
#[ignore = "demande un PostgreSQL (DATABASE_URL)"]
async fn catalogue_postgres(base: PgPool) {
    let c = PgCatalogue(base);
    c.ajouter("CAF-0042", 3490, 1).await.unwrap();
    contrat_catalogue(&c).await;
}
```

Sortie du script [`demo.sh`](../domaine/demo.sh) :
[`resultats.txt`](resultats.txt).

```text
== 3. les tests de contrat
-- DATABASE_URL=…/postgres cargo test -p hexa-service -- --include-ignored
   test catalogue_memoire ... ok
   test catalogue_postgres ... ok
   test commandes_memoire ... ok
   test commandes_postgres ... ok
   test une_panne_devient_503_sans_detail_technique ... ok
```

Le dernier test branche sur l'adaptateur HTTP un catalogue qui tombe en
panne avec un message contenant une adresse IP, et vérifie que la réponse
est un 503 qui ne la contient pas.

## Le faux naïf, repéré

La fonctionnalité `faux-naif` remplace la réservation en mémoire par une
version qui retire sans vérifier :

```text
-- cargo test -p hexa-service --features faux-naif
   test catalogue_memoire ... FAILED
…
   réserver plus que le stock
```

Le contrat l'arrête. Sans lui, voici ce qu'aurait montré le scénario de la
page précédente, joué avec ce faux :

```text
-- cargo run --features faux-naif --bin scenario -- memoire
-- adaptateurs en mémoire
   POST /commandes (alice) → 201 Created {"numero":1,"total_centimes":5490}
   POST /commandes (bruno) → 201 Created {"numero":2,"total_centimes":5490}
…
   stock FIL-0007 : 480
```

Bruno reçoit un moulin qui n'existe pas, et le domaine n'y est pour rien :
sa règle est juste, c'est le faux qui ment. Tous les tests du domaine
passeraient.

## La pyramide

| Niveau | Quoi | Avec | Combien |
|---|---|---|---|
| domaine | les règles | des faux, sans exécuteur | beaucoup, en microsecondes |
| contrat | chaque adaptateur secondaire | la vraie technologie | une suite par port |
| adaptateur primaire | traduction HTTP et statuts | adaptateurs en mémoire, `oneshot` | un par forme d'erreur |
| bout en bout | le service assemblé | conteneurs | quelques-uns |

Le contrat est ce qui autorise les autres niveaux à utiliser des faux en
toute confiance.

## Ce qu'il faut retenir du chapitre

- **Le domaine dans sa propre crate, sans dépendance** : le compilateur
  refuse qu'il importe sqlx (E0432), la règle n'a plus besoin de revue.
- **Un port est un trait** défini par le domaine ; `-> impl Future + Send`
  pour qu'il serve dans axum.
- **Le cas d'usage est générique** sur ses ports : résolu à la compilation,
  sans coût.
- **Les adaptateurs traduisent** : erreurs sqlx en `ErreurInfra`, erreurs
  du domaine en statuts HTTP, sans fuite de détail technique.
- **Une racine de composition** choisit les adaptateurs : le même scénario
  donne 7 lignes identiques en mémoire et sur PostgreSQL.
- **Les tests de contrat** jouent une même suite contre chaque adaptateur :
  le faux naïf est repéré avant de tromper les tests du domaine.
