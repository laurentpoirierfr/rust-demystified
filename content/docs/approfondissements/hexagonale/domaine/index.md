---
title: "V.5.1 Un domaine sans dépendance"
weight: 1
---

# V.5.1 Un domaine sans dépendance

## Deux crates

Le service est découpé en deux crates d'un même espace de travail :
`hexa-domaine` (les règles et les ports) et `hexa-service` (les
adaptateurs et l'assemblage). Le `Cargo.toml` du domaine n'a **aucune**
dépendance. Sortie du script [`demo.sh`](demo.sh) :
[`resultats.txt`](resultats.txt).

```text
== 1. un domaine sans dépendance
-- cargo tree -p hexa-domaine
   hexa-domaine v0.1.0
-- cargo tree -p hexa-service --depth 1
   hexa-service v0.1.0
   ├── axum v0.8.9
   ├── hexa-domaine v0.1.0
…
   ├── sqlx v0.9.1
   ├── tokio v1.54.2
   └── tower v0.5.3
   crates en tout sous hexa-service : 140
```

La règle « le domaine ne dépend pas de l'infrastructure » n'est plus une
convention que la revue de code doit faire respecter : un développeur qui
voudrait y utiliser sqlx en est empêché.

```text
-- cargo build -p hexa-domaine --example fuite
error[E0432]: unresolved import `sqlx`
 --> hexagonale/domaine/demonstrations/fuite.rs:2:5
  |
2 | use sqlx::PgPool;
  |     ^^^^ use of unresolved module or unlinked crate `sqlx`
```

Il pourrait l'ajouter au `Cargo.toml`, mais ce changement-là se voit en
revue. Dans un seul paquet, avec des modules, rien ne l'arrêterait : la
visibilité `pub(crate)` règle qui appelle quoi, pas qui importe quoi.

## Les ports sont des traits

Le domaine dit ce dont il a besoin, dans ses mots
([`domaine/src/ports.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/hexagonale/domaine/src/ports.rs)) :

```rust
/// Les produits, leur prix et leur stock.
pub trait Catalogue {
    /// Prix en centimes et stock disponible, ou `None` si le produit n'existe pas.
    fn prix_et_stock(
        &self,
        reference: &str,
    ) -> impl Future<Output = Result<Option<(u64, u32)>, ErreurInfra>> + Send;
```

Deux détails :

- les méthodes sont asynchrones, mais écrites `-> impl Future + Send`
  plutôt que `async fn`. Un `async fn` dans un trait ne promet pas que
  son futur est `Send`, et axum en a besoin pour déplacer la requête d'un
  thread à l'autre (chapitre II.14). Les implémentations, elles, peuvent
  écrire `async fn` ;
- l'erreur est une `ErreurInfra` du domaine, pas une `sqlx::Error` : le
  domaine sait qu'une panne peut arriver, pas d'où elle vient.

## Le cas d'usage

`PasserCommande` est générique sur ses trois ports
([`domaine/src/commande.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/hexagonale/domaine/src/commande.rs)) :

```rust
impl<C: Catalogue, R: Commandes, N: Notifications> PasserCommande<C, R, N> {
    pub async fn executer(
        &self,
        client: &str,
        demandes: &[(&str, u32)],
    ) -> Result<Commande, ErreurCommande> {
```

Les génériques sont résolus à la compilation : aucun appel indirect, et le
compilateur optimise à travers les ports comme s'il n'y en avait pas.
`Box<dyn Catalogue>` est possible quand l'adaptateur se choisit à
l'exécution, mais un trait avec `impl Future` n'est pas utilisable en
`dyn` sans aide (la crate `async-trait`, ou un futur emballé à la main) :
les génériques sont le choix naturel.

## Tester sans exécuteur

Les tests du domaine utilisent des faux écrits à la main, qui répondent
immédiatement ([`domaine/tests/regles.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/hexagonale/domaine/tests/regles.rs)).
Un futur qui n'attend jamais rien se termine au premier `poll` : quatre
lignes remplacent Tokio, et le domaine reste sans dépendance même dans ses
tests.

```rust
fn bloquer<F: Future>(f: F) -> F::Output {
    let mut f = std::pin::pin!(f);
    match f.as_mut().poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(v) => v,
        Poll::Pending => panic!("un faux a attendu"),
    }
}
```

```text
-- cargo test -p hexa-domaine
   test un_produit_inconnu_est_refuse ... ok
   test un_stock_insuffisant_rend_les_lignes_deja_reservees ... ok
   test une_commande_acceptee_est_enregistree_puis_confirmee ... ok
   test une_commande_vide_est_refusee ... ok
   test une_panne_remonte_sans_etre_confondue_avec_une_regle ... ok
   test une_quantite_nulle_est_refusee ... ok
```

Le faux tient un journal des appels : le test du stock insuffisant vérifie
non seulement l'erreur, mais l'ordre exact des opérations, dont la
libération de la ligne déjà réservée.
