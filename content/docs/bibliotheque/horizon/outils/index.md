---
title: "III.9.1 clap, uuid et regex"
weight: 1
---

# III.9.1 clap, uuid et regex

## clap : la ligne de commande décrite par un type

Comme serde décrit un format par un type, **clap** décrit une ligne de
commande. Les commentaires `///` deviennent l'aide, les types disent ce qui
est obligatoire et comment lire la valeur
([`src/bin/boutique.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/horizon/src/bin/boutique.rs)) :

```rust
#[derive(Subcommand)]
enum Commande {
    /// Importe un catalogue
    Importer {
        /// Le fichier à importer
        fichier: PathBuf,
        /// Vérifie sans rien écrire
        #[arg(long)]
        essai: bool,
        #[arg(long, value_enum, default_value_t = Format::Csv)]
        format: Format,
    },
```

Sortie du script [`demo.sh`](demo.sh) : [`resultats.txt`](resultats.txt).

```text
-- cargo run --release --bin boutique -- importer --help
Importe un catalogue

Usage: boutique importer [OPTIONS] <FICHIER>

Arguments:
  <FICHIER>  Le fichier à importer

Options:
      --essai            Vérifie sans rien écrire
  -v, --verbeux...       Plus de détails (-v, -vv)
      --format <FORMAT>  [default: csv] [possible values: csv, json]
  -h, --help             Print help
-- cargo run --release --bin boutique -- -vv importer catalogue.csv --essai
import de catalogue.csv (Csv), à blanc, verbosité 2
```

Les erreurs sont rédigées par clap, avec une suggestion pour une faute de
frappe, et le code de sortie 2 des conventions Unix :

```text
-- cargo run --release --bin boutique -- imprter catalogue.csv
error: unrecognized subcommand 'imprter'

  tip: a similar subcommand exists: 'importer'
…
(code de sortie : 2)
-- cargo run --release --bin boutique -- importer catalogue.csv --format xml
error: invalid value 'xml' for '--format <FORMAT>'
  [possible values: csv, json]
…
-- cargo run --release --bin boutique -- identifiants -n 500
error: invalid value '500' for '-n <N>': 500 is not in 1..=100
```

Le programme reçoit une valeur de type `Cli` déjà validée : un `PathBuf`, un
`Format` qui ne peut valoir que `Csv` ou `Json`, un `u32` entre 1 et 100.
Aucune ligne de code ne lit `std::env::args()`.

## uuid : v4 ou v7

Un identifiant de commande créé par le service, sans aller-retour vers la
base, unique sur toutes les machines : un UUID. La version 4 est entièrement
aléatoire ; la version 7 commence par l'heure en millisecondes. Cinq
identifiants créés à une milliseconde d'intervalle, puis triés (le hasard
est fixé par une graine, pour la reproductibilité) :

```text
-- cargo run --release --bin boutique -- identifiants -n 5 --graine 7
   n°1 befba86a-e9e0-4207-865f-7e24e8349d4e (version 4)
   n°2 cdbc8b0f-4632-4424-99a0-dfa60568e28a (version 4)
   n°3 b621629e-ad61-4245-a06b-b0bc4f577df3 (version 4)
   n°4 d2f49798-ab0d-4b2c-8ade-5abea069bb41 (version 4)
   n°5 a7975378-db74-4e20-ab71-7e602f2534b9 (version 4)
   triés : n°[5, 3, 1, 2, 4]
-- cargo run --release --bin boutique -- identifiants -n 5 --graine 7 --v7
   n°1 019de368-f601-7efb-a86a-e9e0c207865f (version 7)
   n°2 019de368-f602-7dbc-8b0f-4632842499a0 (version 7)
   n°3 019de368-f603-7621-a29e-ad61c245e06b (version 7)
   n°4 019de368-f604-72f4-9798-ab0deb2c8ade (version 7)
   n°5 019de368-f605-7797-9378-db740e206b71 (version 7)
   triés : n°[1, 2, 3, 4, 5]
```

Les v7 se trient dans l'ordre de création : `019de368-f6` est l'heure, puis
`01` à `05` la milliseconde. Dans un index B-tree, chaque nouvelle commande
s'ajoute à la fin, comme avec un entier auto-incrémenté, au lieu de tomber
n'importe où et de disperser les écritures sur tout l'index. Pour une clé
primaire, v7.

## regex : un temps linéaire garanti

Une référence produit : trois majuscules, un tiret, quatre chiffres, et une
variante facultative. La regex est compilée une fois, à la première
utilisation (`LazyLock`, chapitre II.13)
([`src/bin/motifs.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/horizon/src/bin/motifs.rs)) :

```rust
static REFERENCE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(?<rayon>[A-Z]{3})-(?<numero>\d{4})(?:-(?<variante>[a-z]+))?$").unwrap()
});
```

```text
-- des références produit
   "CAF-0042"        valide : rayon CAF, numéro 0042, variante None
   "CAF-0042-noir"   valide : rayon CAF, numéro 0042, variante Some("noir")
   "caf-0042"        invalide
   "CAF-42"          invalide
   "CAF-0042 "       invalide
   "THÉ-0001"        invalide
```

`[A-Z]` ne contient pas `É` : les classes de caractères sont précises.

Les moteurs de Python, Java, Perl, PCRE ou JavaScript essaient les
possibilités une à une, et **reviennent en arrière** quand l'une échoue. Sur
un motif comme `(a+)+$`, le nombre de façons de découper les « a » double à
chaque caractère :

```text
-- python3 : re.match(r"(a+)+$", "a" * n + "b")
    18 « a » + b : None en     11 ms
    20 « a » + b : None en     42 ms
    22 « a » + b : None en    175 ms
    24 « a » + b : None en    693 ms
```

×4 tous les deux caractères : à 40 caractères, ce serait une demi-journée. Un
motif de validation mal écrit et un champ de formulaire suffisent à bloquer
un serveur (on parle de ReDoS). La crate regex utilise des automates finis,
qui lisent chaque caractère une fois au plus :

```text
-- un motif piège : (a+)+$
…
        1000 « a »     : find = Some(1000)      en      3800 ns
      100000 « a » + b : find = None            en       100 ns
      100000 « a »     : find = Some(100000)    en    358300 ns
     1000000 « a » + b : find = None            en       400 ns
     1000000 « a »     : find = Some(1000000)   en   4103300 ns
```

Un million de caractères en 4 ms, proportionnel à la longueur. Le prix de
cette garantie : ce qui exige un retour en arrière n'existe pas.

```text
-- ce que la crate regex refuse
   (\w+) \1     error: backreferences are not supported
   prix(?=€)    error: look-around, including look-ahead and look-behind, is not supported
```

Pour ces cas rares, la crate `fancy-regex` les accepte, avec le risque qui
va avec.
