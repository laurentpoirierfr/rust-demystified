---
title: "V.1.2 L'état dans le type"
weight: 2
---

# V.1.2 L'état dans le type

## Une commande à trois états

Une commande passe par trois états : panier, payée, expédiée. On ne paie
qu'un panier, on n'expédie qu'une commande payée. Avec un champ `etat: Etat`
et une énumération, chaque méthode doit vérifier l'état et renvoyer une
erreur s'il ne convient pas : la règle est vérifiée **à l'exécution**, et un
oubli passe la compilation.

L'autre façon : faire de l'état un **paramètre de type**. `Commande<Panier>`,
`Commande<Payee>` et `Commande<Expediee>` sont trois types différents, et
chacun n'a que les méthodes de son état
([`src/etats.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/idiomatique/src/etats.rs)) :

```rust
/// Les états possibles, sans données : de simples marqueurs de type.
pub struct Panier;
pub struct Payee;
pub struct Expediee;

pub struct Commande<Etat> {
    pub numero: u32,
    lignes: Vec<(Reference, Centimes, Quantite)>,
    transporteur: Option<String>,
    etat: PhantomData<Etat>,
}
```

```rust
impl Commande<Panier> {
    /// Payer consomme le panier et rend une commande payée.
    pub fn payer(self) -> Commande<Payee> {
```

```rust
impl Commande<Payee> {
    pub fn expedier(mut self, transporteur: &str) -> Commande<Expediee> {
```

`PhantomData<Etat>` dit au compilateur que la structure « utilise » `Etat`
sans en stocker : il ne prend aucune place. `payer` prend `self` **par
valeur** : le panier est consommé (chapitre II.3), et l'ancienne variable ne
peut plus servir. Sortie du script [`demo.sh`](../types/demo.sh) :
[`resultats.txt`](resultats.txt).

```text
== 2. l'état dans le type
-- cargo run --bin etats
-- idiomatique::etats::Commande<idiomatique::etats::Panier> : total 54,90 €
-- idiomatique::etats::Commande<idiomatique::etats::Payee>
-- idiomatique::etats::Commande<idiomatique::etats::Expediee> : commande 1042 confiée à Colissimo
   taille de Commande<Panier> = Commande<Expediee> : 56 octets
```

Expédier un panier non payé :

```rust
    let panier = nouvelle(1042);
    let _ = panier.expedier("Colissimo");
```

```text
-- cargo build --features demonstrations --example expedier_panier
error[E0599]: no method named `expedier` found for struct `Commande<Panier>` in the current scope
 --> idiomatique/demonstrations/expedier_panier.rs:6:20
  |
6 |     let _ = panier.expedier("Colissimo");
  |                    ^^^^^^^^ method not found in `Commande<Panier>`
  |
  = note: the method was found for `Commande<Payee>`
```

Le compilateur indique même où se trouve la méthode. La règle « on n'expédie
qu'une commande payée » est vérifiée sur tout le code, à chaque compilation,
sans test.

**Les limites** : l'état doit être connu à la compilation. Une commande lue
en base peut être dans n'importe quel état ; il faut alors une énumération
à l'entrée (`enum CommandeLue { Panier(Commande<Panier>), Payee(…), … }`),
puis un `match`. L'état dans le type sert pour les **séquences d'étapes**
dans le code (une connexion qu'on authentifie avant de l'utiliser, une
requête qu'on construit avant de l'envoyer), pas pour remplacer la base.

## Le constructeur

Une livraison a une adresse obligatoire et des options : express,
instructions, créneau. Rust n'a ni paramètres nommés ni valeurs par défaut.
Une fonction à sept paramètres, dont des `Option` et des booléens, se lit
mal à l'appel : `Livraison::new("Lyon", true, None, Some((9, 12)))`.

Le **constructeur** (*builder*) nomme chaque option par une méthode, et
valide le tout à la fin :

```rust
impl Livraison {
    pub fn adresse(mut self, a: impl Into<String>) -> Self {
        self.adresse = Some(a.into());
        self
    }
    pub fn express(mut self) -> Self {
        self.express = true;
        self
    }
```

```text
-- le constructeur de la livraison
   Ok(LivraisonPrete { adresse: "12 rue des Lilas, Lyon", express: true, instructions: None, creneau: (9, 12) })
   Ok(LivraisonPrete { adresse: "3 place du Marché, Nantes", express: false, instructions: Some("code 4512"), creneau: (8, 18) })
   Err("adresse manquante")
   Err("créneau invalide : 18h-9h")
```

Les méthodes prennent et rendent `self` par valeur, ce qui permet de les
enchaîner. `#[derive(Default)]` fournit le point de départ, toutes options
absentes. `construire` renvoie un `Result` : une adresse oubliée ou un
créneau à l'envers sont des erreurs, pas des paniques. Les crates
`bon` et `typed-builder` génèrent ce code par une macro, et peuvent même
rendre l'adresse obligatoire **à la compilation**, en combinant le
constructeur et l'état dans le type.

> **En Go** : on écrirait des *functional options*
> (`NewLivraison("Lyon", WithExpress(), WithCreneau(9, 12))`) ou une
> structure de configuration dont la valeur zéro sert de défaut. Le
> constructeur de Rust joue le même rôle.
