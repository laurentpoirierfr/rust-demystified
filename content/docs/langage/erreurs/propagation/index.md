---
title: "II.7.2 Propager avec ?"
weight: 2
---

# II.7.2 Propager avec `?`

## Une erreur à variantes

Les quatre façons d'échouer d'une commande deviennent les variantes d'une
énumération
([`src/lib.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/erreurs/src/lib.rs)) :

```rust
pub enum ErreurCommande {
    Quantite(ParseIntError),
    ProduitInconnu(String),
    StockInsuffisant {
        produit: String,
        demande: u32,
        disponible: u32,
    },
    Paiement(ErreurPaiement),
}
```

Deux variantes enveloppent l'erreur d'origine : celle de la lecture de la
quantité, `ParseIntError`, et celle du service de paiement, `ErreurPaiement`.
Les deux autres portent ce qu'il faut pour expliquer l'échec au client.

## `?` : rendre l'erreur à l'appelant

```rust
pub fn commander(
    catalogue: &[Produit],
    reference: &str,
    quantite: &str,
    carte: &str,
) -> Result<Recu, ErreurCommande> {
    let quantite: u32 = quantite.trim().parse()?;
    let produit = catalogue
        .iter()
        .find(|p| p.reference == reference)
        .ok_or_else(|| ErreurCommande::ProduitInconnu(reference.to_string()))?;
    if produit.stock < quantite {
        return Err(ErreurCommande::StockInsuffisant {
            produit: produit.nom.to_string(),
            demande: quantite,
            disponible: produit.stock,
        });
    }
    let paiement = payer(produit.centimes * quantite, carte)?;
    Ok(Recu {
        produit: produit.nom,
        quantite,
        paiement,
    })
}
```

`expression?` vaut la valeur si l'expression est un `Ok`. Si c'est un `Err`,
la fonction s'arrête et rend l'erreur, **convertie** dans le type d'erreur de
la fonction par le trait `From`. `parse()` produit un `ParseIntError`, `payer`
un `ErreurPaiement` : chacun devient un `ErreurCommande` grâce à une
conversion écrite une fois :

```rust
impl From<ErreurPaiement> for ErreurCommande {
    fn from(e: ErreurPaiement) -> Self {
        ErreurCommande::Paiement(e)
    }
}
```

`find` rend un `Option` : `ok_or_else` le transforme en `Result`, en disant
quelle erreur produire quand le produit est absent.

Le chemin de l'erreur reste visible : chaque `?` marque un point où la
fonction peut s'arrêter. C'est la différence avec une exception, qui peut
partir de n'importe quel appel sans que rien ne l'indique à la lecture.

## L'appelant choisit

Sortie du script [`demo.sh`](../resultat/demo.sh) :
[`resultats.txt`](resultats.txt).

```text
== 2. propager avec ?
-- cargo run --bin commandes
   FIL-10 × 10   → accepté : 10 × Filtre, PAY-200
   FIL-10 × dix  → refusé : quantité illisible ← invalid digit found in string
   THE-99 × 1    → refusé : produit inconnu : THE-99
   MOU-01 × 2    → refusé : stock insuffisant pour Moulin : 2 demandés, 1 en stock
   CAF-03 × 3    → refusé : le paiement a échoué ← paiement refusé : provision insuffisante
   CAF-03 × 3    → mise en attente (le paiement a échoué ← service de paiement injoignable)
```

Le programme
([`src/bin/commandes.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/erreurs/src/bin/commandes.rs))
filtre les erreurs comme n'importe quelle énumération, et traite à part le
service injoignable :

```rust
match commander(&catalogue, reference, quantite, carte) {
    Ok(recu) => println!(
        "accepté : {} × {}, {}",
        recu.quantite, recu.produit, recu.paiement
    ),
    // Le service est indisponible : on réessaiera plus tard.
    Err(e @ ErreurCommande::Paiement(ErreurPaiement::Injoignable)) => {
        println!("mise en attente ({})", chaine(&e))
    }
    Err(erreur) => println!("refusé : {}", chaine(&erreur)),
}
```

Les flèches `←` montrent la **chaîne des sources** : chaque erreur peut
désigner celle qui l'a causée, par la méthode `source()` du trait
`std::error::Error`. « Le paiement a échoué » est le message pour le client ;
« provision insuffisante » est la cause, pour le journal.

## Ce que le compilateur vérifie

`?` n'est permis que dans une fonction qui rend un `Result` (ou un
`Option`) :

```text
-- rustc --edition 2024 refus/main_unite.rs
error[E0277]: the `?` operator can only be used in a function that returns `Result` or `Option` (or another type that implements `FromResidual`)
 --> refus/main_unite.rs:3:38
  |
2 | fn main() {
  | --------- this function should return `Result` or `Option` to accept `?`
3 |     let quantite: u32 = "dix".parse()?;
  |                                      ^ cannot use the `?` operator in a function that returns `()`
```

Et la conversion doit exister. Sans `From<ParseIntError>`, `?` refuse :

```text
-- rustc --edition 2024 refus/sans_from.rs
error[E0277]: `?` couldn't convert the error to `ErreurCommande`
 --> refus/sans_from.rs:8:40
  |
7 | fn lire_quantite(texte: &str) -> Result<u32, ErreurCommande> {
  |                                  --------------------------- expected `ErreurCommande` because of this
8 |     let quantite = texte.parse::<u32>()?;
  |                          --------------^ the trait `From<ParseIntError>` is not implemented for `ErreurCommande`
…
  = note: the question mark operation (`?`) implicitly performs a conversion on the error value using the `From` trait
```

Ajouter une nouvelle cause d'échec à une fonction oblige donc à l'ajouter au
type d'erreur, et chaque `match` exhaustif sur ce type le signale
(chapitre II.6).
