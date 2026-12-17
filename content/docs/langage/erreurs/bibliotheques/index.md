---
title: "II.7.3 thiserror et anyhow"
weight: 3
---

# II.7.3 thiserror et anyhow

## thiserror : l'erreur d'une bibliothèque, sans le code répétitif

Écrire `ErreurCommande` à la main demande l'énumération, `Display` pour les
messages, `Error` pour la source, et un `From` par conversion. La crate
[thiserror](https://docs.rs/thiserror) écrit tout cela à partir d'attributs
([`src/lib.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/erreurs/src/lib.rs),
module `avec_thiserror`) :

```rust
#[derive(Debug, thiserror::Error)]
pub enum ErreurCommande {
    #[error("quantité illisible")]
    Quantite(#[from] ParseIntError),
    #[error("produit inconnu : {0}")]
    ProduitInconnu(String),
    #[error("stock insuffisant pour {produit} : {demande} demandés, {disponible} en stock")]
    StockInsuffisant {
        produit: String,
        demande: u32,
        disponible: u32,
    },
    #[error("le paiement a échoué")]
    Paiement(#[from] ErreurPaiement),
}
```

`#[error(…)]` donne le message, `#[from]` écrit la conversion et déclare la
source. Le résultat est un type ordinaire, identique pour l'appelant à la
version écrite à la main : thiserror ne s'impose pas aux utilisateurs de la
bibliothèque. Un test vérifie que les deux versions produisent les mêmes
messages. Sortie du script [`demo.sh`](../resultat/demo.sh) :
[`resultats.txt`](resultats.txt).

```text
== 3. thiserror et anyhow
-- lignes non vides de ErreurCommande : à la main 48, avec thiserror 15
-- cargo test
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

## anyhow : l'erreur d'un programme, avec du contexte

Une bibliothèque doit offrir des erreurs précises, que l'appelant peut
filtrer. Un programme, lui, a surtout besoin de remonter l'erreur jusqu'à
`main`, et de raconter ce qui s'est passé. La crate
[anyhow](https://docs.rs/anyhow) fournit un type d'erreur unique,
`anyhow::Error`, qui accepte n'importe quelle erreur, et `context` pour
ajouter une phrase à chaque étape
([`src/bin/application.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/erreurs/src/bin/application.rs)) :

```rust
fn main() -> Result<()> {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let [reference, quantite, carte] = arguments.as_slice() else {
        anyhow::bail!("usage : application RÉFÉRENCE QUANTITÉ CARTE");
    };
    let recu = commander(&catalogue(), reference, quantite, carte)
        .with_context(|| format!("impossible de commander {quantite} × {reference}"))?;
    println!(
        "accepté : {} × {}, {}",
        recu.quantite, recu.produit, recu.paiement
    );
    Ok(())
}
```

`main` peut rendre un `Result`. S'il rend une erreur, Rust l'affiche et
quitte avec le code 1 ; anyhow affiche alors toute la chaîne des causes :

```text
-- cargo run --bin application -- CAF-03 3 4000-0000
Error: impossible de commander 3 × CAF-03

Caused by:
    0: le paiement a échoué
    1: paiement refusé : provision insuffisante
(code de sortie : 1)
-- cargo run --bin application -- FIL-10 dix 4970-1234
Error: impossible de commander dix × FIL-10

Caused by:
    0: quantité illisible
    1: invalid digit found in string
(code de sortie : 1)
```

Trois niveaux, trois auteurs : le programme (« impossible de commander »), la
bibliothèque de la boutique (« le paiement a échoué »), et le service de
paiement (« provision insuffisante »). Chacun n'a écrit que ce qu'il savait.

## Laquelle choisir

| | thiserror | anyhow |
|---|---|---|
| pour | une **bibliothèque** | un **programme** |
| type d'erreur | une énumération par domaine | un seul, `anyhow::Error` |
| l'appelant peut | filtrer chaque variante | afficher, ajouter du contexte |
| ajoute | des messages et des conversions, écrits par la macro | le contexte, la chaîne des causes, `bail!` |

Les deux se combinent : la bibliothèque `erreurs` déclare ses erreurs (à la
main ou avec thiserror), et le programme `application` les reçoit dans un
`anyhow::Error`, sans conversion à écrire.

> [!WARNING]
> `anyhow::Error` efface le type de l'erreur : l'appelant ne peut plus
> filtrer `Injoignable` pour réessayer, sauf à fouiller la chaîne avec
> `downcast_ref`. Dans le code qui doit **réagir** à une erreur précise,
> garder le type précis ; n'utiliser anyhow que là où l'on ne fait plus que
> raconter.

## Ce qu'il faut retenir du chapitre

- **Une erreur attendue est une valeur, un bug est une panique.** `Result`
  pour la saisie invalide ou la carte refusée ; panique pour l'impossible.
- **`unwrap` et `expect` transforment une erreur en panique.** À réserver
  aux tests, aux prototypes, et aux cas impossibles justifiés par `expect`.
- **Un `Result` ignoré déclenche un avertissement** ; l'ignorer exprès
  s'écrit `let _ =`.
- **`?` propage l'erreur et la convertit par `From`.** Chaque point de
  sortie se voit dans le code ; la conversion manquante est refusée (E0277).
- **La chaîne des sources** sépare le message pour l'utilisateur de la cause
  pour le journal.
- **thiserror pour une bibliothèque, anyhow pour un programme** : des types
  précis là où l'appelant doit réagir, du contexte là où l'on raconte.
