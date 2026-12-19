---
title: "A.2 Les idiomes"
weight: 2
---

# A.2 Les idiomes

Ce qui revient dans chaque programme, et qu'on écrit vite une fois qu'on l'a
vu. Les extraits viennent de [`src/idiomes.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/aide-memoire/src/idiomes.rs) ; la
démonstration est celle de la [page précédente](../syntaxe/demo.sh), sortie :
[`resultats.txt`](resultats.txt). Le [chapitre V.1](../../../approfondissements/idiomatique/)
développe le style idiomatique sur un programme entier.

## Conversions

`From` pour ce qui ne peut pas échouer, `TryFrom` pour le reste ; `as` ne
sert qu'entre nombres, et tronque sans prévenir
([chapitres II.1](../../../langage/variables/debordement/) et
[II.8](../../../langage/traits/standard/)).

```rust
#[derive(Debug, PartialEq)]
pub struct Centimes(pub u64);

impl From<u32> for Centimes {
    fn from(c: u32) -> Self {
        Centimes(c as u64) // sans perte : `From`
    }
}

impl TryFrom<i64> for Centimes {
    type Error = String;
    fn try_from(c: i64) -> Result<Self, String> {
        u64::try_from(c)
            .map(Centimes)
            .map_err(|_| format!("montant négatif : {c}")) // avec échec : `TryFrom`
    }
}

fn conversions() -> (Centimes, Result<Centimes, String>, u8, u8) {
    let a: Centimes = 3490u32.into(); // `Into` vient avec `From`
    let b = Centimes::try_from(-5i64);
    let tronque = 300u32 as u8; // `as` tronque sans prévenir : 44
    let refuse = u8::try_from(300u32).unwrap_or(u8::MAX); // `try_from` prévient
    (a, b, tronque, refuse)
}
```

## Texte

Prendre `&str` en paramètre, rendre `String`
([chapitres II.11](../../../langage/collections/chaines/) et
[III.1](../../../bibliotheque/texte/)).

```rust
fn saluer(nom: &str) -> String {
    format!("Bonjour {nom}") // prendre `&str`, rendre `String`
}
let possede: String = String::from("Ana");
let message = saluer(&possede); // `&String` devient `&str` tout seul

let mut texte = String::with_capacity(32);
texte.push_str("CAF-0042");
texte.push(';');
let champs: Vec<String> = texte
    .split(';')
    .filter(|c| !c.is_empty())
    .map(str::to_string)
    .collect();

let quantite = "12".parse::<u32>(); // `parse` rend un `Result`
```

| Je veux | J'écris |
|---|---|
| le nombre de caractères, pas d'octets | `texte.chars().count()` |
| comparer sans la casse | `a.to_lowercase() == b.to_lowercase()` |
| écrire dans une `String` existante | `use std::fmt::Write; write!(texte, "{n};")?` |

## `Option` et `Result`

Les combinateurs évitent un `match` par étape ; `?` propage, `let … else`
sort tôt ([chapitre II.7](../../../langage/erreurs/resultat/)).

```rust
let remise: Option<u64> = Some(10);
let a_payer = remise.map(|r| 3490 - 3490 * r / 100).unwrap_or(3490);

let stock: HashMap<&str, u64> = HashMap::from([("CAF-0042", 3)]);
let reste = stock
    .get("CAF-0042")
    .copied()
    .and_then(|s| s.checked_sub(1));
let trouve = stock.get("THE-0007").copied().ok_or("référence inconnue");

let note: Option<String> = trouve.as_ref().ok().map(|n| n.to_string()); // ici : None
let affichee = note.unwrap_or_default(); // la valeur par défaut du type : ""
if let Some(r) = remise {
    assert_eq!(r, 10);
}
let Some(_) = remise else {
    panic!("pas de remise")
};
```

| J'ai | Je veux | J'écris |
|---|---|---|
| `Option<T>` | une valeur de repli | `.unwrap_or(v)`, `.unwrap_or_default()`, `.unwrap_or_else(\|\| …)` |
| `Option<T>` | un `Result` | `.ok_or(erreur)` |
| `Result<T, E>` | une `Option` | `.ok()` |
| `Result<T, E>` | une autre erreur | `.map_err(\|e\| …)` |
| `Option<&T>` | `Option<T>` | `.copied()` ou `.cloned()` |
| `&Option<String>` | `Option<&str>` | `.as_deref()` |

## Itérateurs

Une chaîne d'adaptateurs paresseux, terminée par un consommateur
([chapitre II.10](../../../langage/iterateurs/)).

```rust
let total: u64 = lignes.iter().map(|&(_, prix, q)| prix * q).sum();
let initiales: Vec<(usize, char)> = ["café", "thé"]
    .iter()
    .enumerate()
    .map(|(i, n)| (i, n.chars().next().unwrap()))
    .collect();

let mut par_categorie: HashMap<&str, u32> = HashMap::new();
for &(categorie, _, q) in &lignes {
    *par_categorie.entry(categorie).or_insert(0) += q as u32;
}

let prix = [3490i64, 3290, 3590];
let ecarts: Vec<i64> = prix.windows(2).map(|w| w[1] - w[0]).collect();
let tout_en_stock = [3, 1, 4].iter().all(|&s| s > 0);
```

| Je veux | J'écris |
|---|---|
| le premier qui convient | `.find(\|x\| …)`, `.position(\|x\| …)` |
| transformer et filtrer d'un coup | `.filter_map(\|x\| …)` |
| aplatir | `.flat_map(\|x\| …)`, `.flatten()` |
| un `Result<Vec<_>, _>` qui s'arrête à la première erreur | `.collect::<Result<Vec<_>, _>>()` |
| trier par une clé | `v.sort_by_key(\|x\| x.prix)`, `v.sort_unstable()` |
| regrouper par clé | `*table.entry(cle).or_insert(0) += 1` |

## Possession

Emprunter pour lire, cloner seulement quand il faut deux propriétaires,
`mem::take` pour prendre sans laisser de trou
([chapitres II.3](../../../langage/possession/) et
[II.4](../../../langage/emprunts/)).

```rust
fn possession() -> (String, String, Vec<u32>, String) {
    let nom = String::from("Moulin");
    let copie = nom.clone(); // copie explicite, sur le tas
    let longueur = |s: &str| s.len(); // emprunter quand on ne fait que lire
    assert_eq!(longueur(&nom), 6);

    let mut panier = vec![1, 2, 3];
    let vide = std::mem::take(&mut panier); // prendre en laissant la valeur par défaut
    panier.push(4);

    let mut statut = String::from("en attente");
    let ancien = std::mem::replace(&mut statut, "payée".into()); // échanger
    assert_eq!(ancien, "en attente");
    (copie, nom, vide, statut)
}
```

## Construire une valeur

`Default` et la mise à jour de structure (`..`) remplacent les
constructeurs à dix paramètres.

```rust
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Recherche {
    pub texte: String,
    pub prix_max: Option<u64>,
    pub en_stock: bool,
    pub page: u32,
}

fn construire() -> Recherche {
    Recherche {
        texte: "moulin".into(),
        en_stock: true,
        ..Default::default()
    } // le reste par défaut
}
```

## Quel pointeur choisir

| Besoin | Type | Chapitre |
|---|---|---|
| une valeur sur le tas, un seul propriétaire, un type récursif | `Box<T>` | [II.12](../../../langage/pointeurs/boite/) |
| plusieurs propriétaires, un seul fil | `Rc<T>` | [II.12](../../../langage/pointeurs/partage/) |
| modifier à travers une référence partagée, un seul fil | `Cell<T>`, `RefCell<T>` | [II.12](../../../langage/pointeurs/partage/) |
| un lien qui ne possède pas (parent, cache) | `Weak<T>` | [II.12](../../../langage/pointeurs/cycles/) |
| plusieurs propriétaires, plusieurs fils | `Arc<T>` | [II.13](../../../langage/concurrence/) |
| modifier depuis plusieurs fils | `Arc<Mutex<T>>` | [II.13](../../../langage/concurrence/) |
| emprunter ou posséder selon le cas | `Cow<'a, str>` | [III.4](../../../bibliotheque/serialisation/montants/) |

## Ce que vérifie la démonstration

```text
-- cargo test -p aide-memoire idiomes::
   test idiomes::tests::construction_ ... ok
   test idiomes::tests::conversions_ ... ok
   test idiomes::tests::iterateurs_ ... ok
   test idiomes::tests::options_ ... ok
   test idiomes::tests::possession_ ... ok
   test idiomes::tests::textes_ ... ok
   test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; … filtered out; finished in …s
```
