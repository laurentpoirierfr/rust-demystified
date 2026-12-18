//! Les tests de contrat : une même suite, jouée contre chaque adaptateur d'un
//! port. Le faux en mémoire doit se comporter comme l'adaptateur réel, sinon
//! les tests du domaine qui l'utilisent ne prouvent rien.

use hexa_domaine::{Catalogue, Commande, Commandes, Ligne};
use hexa_service::memoire::{MemoireCatalogue, MemoireCommandes};
use hexa_service::postgres::{PgCatalogue, PgCommandes};
use sqlx::PgPool;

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
    assert_eq!(
        c.prix_et_stock("CAF-0042").await.unwrap(),
        Some((3490, 1)),
        "un refus ne touche pas au stock"
    );
    assert!(c.reserver("CAF-0042", 1).await.unwrap());
    assert_eq!(c.prix_et_stock("CAF-0042").await.unwrap(), Some((3490, 0)));
    assert!(
        !c.reserver("CAF-0042", 1).await.unwrap(),
        "réserver un stock vide"
    );
    c.liberer("CAF-0042", 1).await.unwrap();
    assert_eq!(c.prix_et_stock("CAF-0042").await.unwrap(), Some((3490, 1)));
}

/// Le contrat du port Commandes : des numéros distincts et croissants.
async fn contrat_commandes(r: &impl Commandes) {
    let c = Commande {
        numero: None,
        client: "alice".into(),
        lignes: vec![Ligne {
            reference: "CAF-0042".into(),
            quantite: 1,
            prix_centimes: 3490,
        }],
    };
    let a = r.enregistrer(&c).await.unwrap();
    let b = r.enregistrer(&c).await.unwrap();
    assert!(b > a, "numéros croissants : {a} puis {b}");
}

#[tokio::test]
async fn catalogue_memoire() {
    contrat_catalogue(&MemoireCatalogue::avec(&[("CAF-0042", 3490, 1)])).await;
}

#[tokio::test]
async fn commandes_memoire() {
    contrat_commandes(&MemoireCommandes::default()).await;
}

#[sqlx::test]
#[ignore = "demande un PostgreSQL (DATABASE_URL)"]
async fn catalogue_postgres(base: PgPool) {
    let c = PgCatalogue(base);
    c.ajouter("CAF-0042", 3490, 1).await.unwrap();
    contrat_catalogue(&c).await;
}

#[sqlx::test]
#[ignore = "demande un PostgreSQL (DATABASE_URL)"]
async fn commandes_postgres(base: PgPool) {
    PgCatalogue(base.clone())
        .ajouter("CAF-0042", 3490, 1)
        .await
        .unwrap();
    contrat_commandes(&PgCommandes(base)).await;
}
