---
title: "A.1 La syntaxe"
weight: 1
---

# A.1 La syntaxe

Les extraits viennent de [`src/syntaxe.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/aide-memoire/src/syntaxe.rs). Le script
[`demo.sh`](demo.sh) les compile et les teste ; sortie :
[`resultats.txt`](resultats.txt).

## Variables et types

Immuable par défaut, `mut` pour modifier, le masquage pour changer de type
sous le même nom ([chapitre II.1](../../../langage/variables/)).

```rust
let quantite = 3; // immuable, type déduit (i32)
let mut stock: u32 = 10; // modifiable, type écrit
stock -= quantite;
let stock = stock.to_string(); // masquage : un nouveau `stock`, d'un autre type
const TVA_POUR_MILLE: u32 = 200; // constante, type obligatoire
static BOUTIQUE: &str = "Rust & Thé"; // une seule adresse en mémoire
```

```rust
let prix: u64 = 3490; // entiers : i8 à i128, u8 à u128, isize, usize
let note: f64 = 4.5; // flottants : f32, f64
let payee: bool = true;
let initiale: char = 'é'; // un point de code Unicode, 4 octets
let ligne: (&str, u32) = ("CAF-0042", 2); // tuple
let tailles: [u32; 3] = [250, 500, 1000]; // tableau, taille fixe
let deux: &[u32] = &tailles[..2]; // tranche : une vue sur des éléments contigus
let nom: &str = "Moulin"; // tranche de texte, empruntée
let libelle: String = format!("{nom} à {},{:02} €", prix / 100, prix % 100); // texte possédé
```

| Je veux | J'écris |
|---|---|
| un entier qui ne déborde pas en silence | `a.checked_add(b)`, `a.saturating_sub(b)` |
| un nombre de sa base | `0xFF`, `0o17`, `0b1010`, `1_000_000` |
| le type d'un littéral | `3490u64`, `2.5f32` |
| un alias de type | `type Centimes = u64;` |

## Fonctions

Les types des paramètres et du résultat sont toujours écrits ; la dernière
expression est la valeur rendue ([chapitre II.2](../../../langage/expressions/)).

```rust
/// Le prix TTC, arrondi au centime. La dernière expression, sans `;`, est la valeur rendue.
fn ttc(ht_centimes: u64, tva_pour_mille: u64) -> u64 {
    (ht_centimes * (1000 + tva_pour_mille) + 500) / 1000
}

/// Rendre tôt avec `return` ; plusieurs valeurs avec un tuple.
fn decouper(centimes: u64) -> (u64, u64) {
    if centimes == 0 {
        return (0, 0);
    }
    (centimes / 100, centimes % 100)
}
```

## Structures et méthodes

`&self` lit, `&mut self` modifie, `self` consomme ; une fonction sans
`self` est une fonction associée, appelée par `Produit::new`
([chapitre II.6](../../../langage/enumerations/)).

```rust
#[derive(Debug, Clone, PartialEq)]
pub struct Produit {
    pub reference: String,
    pub prix_centimes: u64,
    stock: u32, // privé : visible dans ce module seulement
}

impl Produit {
    /// Fonction associée (sans `self`) : un constructeur, par convention `new`.
    pub fn new(reference: &str, prix_centimes: u64) -> Self {
        Produit {
            reference: reference.to_string(),
            prix_centimes,
            stock: 0,
        }
    }

    /// Méthode qui lit : `&self`.
    pub fn disponible(&self) -> bool {
        self.stock > 0
    }

    /// Méthode qui modifie : `&mut self`.
    pub fn reapprovisionner(&mut self, quantite: u32) {
        self.stock += quantite;
    }
}

/// Structure tuple : un type enveloppe (newtype).
pub struct Centimes(pub u64);
```

## Énumérations et filtrage

Chaque variante porte ses données ; `match` doit couvrir tous les cas, et
`@` lie une valeur filtrée par intervalle
([chapitre II.6](../../../langage/enumerations/filtrage/)).

```rust
pub enum Paiement {
    Carte { fin: String },
    Virement,
    EnPlusieursFois(u8),
}

fn libelle(p: &Paiement) -> String {
    match p {
        Paiement::Carte { fin } => format!("carte se terminant par {fin}"),
        Paiement::Virement => "virement".to_string(),
        Paiement::EnPlusieursFois(n @ 2..=4) => format!("en {n} fois"),
        Paiement::EnPlusieursFois(n) => format!("{n} fois : refusé"),
    }
}

fn frais(poids_grammes: u32) -> Option<u64> {
    let tranche = match poids_grammes {
        0 => return None,
        1..=1000 => 490,
        1001..=5000 => 890,
        _ => 1490,
    };
    Some(tranche)
}
```

| Je veux | J'écris |
|---|---|
| tester un seul motif | `if let Some(x) = valeur { … }` |
| sortir si le motif ne correspond pas | `let Some(x) = valeur else { return … };` |
| un booléen à partir d'un motif | `matches!(etat, Etat::Payee \| Etat::Expediee)` |
| ignorer le reste d'une structure | `Produit { reference, .. }` |

## Boucles

`for` parcourt tout ce qui est itérable, `loop` rend une valeur, une
étiquette sort de plusieurs boucles à la fois
([chapitre II.2](../../../langage/expressions/boucles/)).

```rust
let mut total = 0;
for quantite in [1, 3, 2] {
    total += quantite;
}
for i in 0..3 {
    total += i; // de 0 à 2 ; `0..=3` inclut 3
}

let mut pile = vec![3490, 890];
while let Some(prix) = pile.pop() {
    if prix < 1000 {
        continue;
    }
}

let mut essais = 0;
let delai = loop {
    essais += 1;
    if essais == 3 {
        break 100 * essais; // `loop` rend une valeur
    }
};

let creneaux = [[false, false], [false, true]];
let mut trouve = None;
'jours: for (jour, heures) in creneaux.iter().enumerate() {
    for libre in heures {
        if *libre {
            trouve = Some(jour);
            break 'jours; // sortir des deux boucles
        }
    }
}
```

## Fermetures

Une fermeture capture son environnement par référence, par référence
modifiable, ou par valeur avec `move`. Ses traits `Fn`, `FnMut` et `FnOnce`
disent laquelle ([chapitre II.10](../../../langage/iterateurs/fermetures/)).

```rust
let remise = 10; // capturée par la fermeture
let remiser = |prix: u64| prix - prix * remise / 100;
let soldes: Vec<u64> = [3490, 890].into_iter().map(remiser).collect();

let mut compteur = 0;
let mut compter = || compteur += 1; // capture modifiable : FnMut
compter();
compter();

let nom = String::from("Moulin");
let tache = move || nom.len(); // `move` : la fermeture prend `nom`
```

## Traits et génériques

Un trait est un contrat ; un générique contraint par un trait est résolu à la
compilation, un `dyn Trait` à l'exécution
([chapitres II.8](../../../langage/traits/) et
[II.9](../../../langage/generiques/)).

```rust
pub trait Affichable {
    fn titre(&self) -> String;

    /// Méthode par défaut, remplaçable par chaque type.
    fn bandeau(&self) -> String {
        format!("** {} **", self.titre())
    }
}

impl Affichable for Produit {
    fn titre(&self) -> String {
        self.reference.clone()
    }
}

/// Générique, résolu à la compilation (une version par type).
fn le_moins_cher<T: PartialOrd + Copy>(prix: &[T]) -> Option<T> {
    prix.iter()
        .copied()
        .reduce(|a, b| if b < a { b } else { a })
}

/// Les contraintes longues s'écrivent dans une clause `where`.
fn bandeaux<A>(articles: &[A]) -> Vec<String>
where
    A: Affichable,
{
    articles.iter().map(|a| a.bandeau()).collect()
}

/// Objet de trait : le type exact est choisi à l'exécution, l'appel passe par une table.
fn titres(articles: &[Box<dyn Affichable>]) -> Vec<String> {
    articles.iter().map(|a| a.titre()).collect()
}
```

## Erreurs

Une erreur est une valeur : `Result<T, E>` pour ce qui peut échouer,
`Option<T>` pour ce qui peut manquer, `?` pour propager
([chapitre II.7](../../../langage/erreurs/)).

```rust
#[derive(Debug, PartialEq)]
pub enum ErreurCommande {
    QuantiteIllisible(String),
    StockInsuffisant { demande: u32, disponible: u32 },
}

fn commander(saisie: &str, stock: u32) -> Result<u32, ErreurCommande> {
    let quantite: u32 = saisie
        .trim()
        .parse()
        .map_err(|_| ErreurCommande::QuantiteIllisible(saisie.into()))?;
    if quantite > stock {
        return Err(ErreurCommande::StockInsuffisant {
            demande: quantite,
            disponible: stock,
        });
    }
    Ok(stock - quantite)
}

/// `?` marche aussi sur `Option` : `None` est rendu aussitôt.
fn premiere_reference(lignes: &[&str]) -> Option<char> {
    let ligne = lignes.first()?;
    ligne.chars().next()
}
```

| Je veux | J'écris |
|---|---|
| une bibliothèque avec des erreurs filtrables | une `enum` et `#[derive(thiserror::Error)]` |
| un programme qui raconte l'erreur | `anyhow::Result<T>` et `.context("…")?` |
| arrêter sur un bogue impossible | `.expect("la raison pour laquelle c'est impossible")` |
| ignorer un `Result` exprès | `let _ = envoyer();` |

## Modules et visibilité

Tout est privé par défaut ; `pub` ouvre au parent, `pub(crate)` à la crate,
`pub use` construit une façade ([chapitre II.15](../../../langage/modules/)).

```rust
pub mod catalogue {
    pub struct Fiche; // visible partout où `catalogue` l'est

    pub(crate) fn indexer() {} // visible dans la crate seulement

    fn verifier() {} // privé au module

    pub mod promotions {
        pub fn du_jour() -> u8 {
            super::verifier(); // le module parent
            20
        }
    }
}

pub use catalogue::Fiche;
use catalogue::promotions::du_jour; // raccourci local // réexportation : `aide_memoire::syntaxe::Fiche`
```

## Ce que vérifie la démonstration

Chaque extrait de cette page est appelé par un test :

```text
-- cargo test -p aide-memoire syntaxe::
   test syntaxe::tests::controle ... ok
   test syntaxe::tests::enumerations ... ok
   test syntaxe::tests::erreurs ... ok
   test syntaxe::tests::fonctions ... ok
   test syntaxe::tests::modules ... ok
   test syntaxe::tests::structures ... ok
   test syntaxe::tests::traits_et_generiques ... ok
   test syntaxe::variables::types ... ok
   test syntaxe::variables::variables ... ok
   test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; … filtered out; finished in …s
```
