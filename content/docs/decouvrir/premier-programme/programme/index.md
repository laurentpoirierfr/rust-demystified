---
title: "I.5.1 Un paquet et un programme"
weight: 1
---

# I.5.1 Un paquet et un programme

## `cargo new`

Le script [`demo.sh`](demo.sh) rejoue tout le chapitre dans un dossier vide.
Sortie de cette page : [`resultats.txt`](resultats.txt).

```text
== 1. cargo new panier
    Creating binary (application) `panier` package
note: see more `Cargo.toml` keys and their definitions at https://doc.rust-lang.org/cargo/reference/manifest.html
./Cargo.toml
./.gitignore
./src/main.rs
-- Cargo.toml
[package]
name = "panier"
version = "0.1.0"
edition = "2024"

[dependencies]
```

Trois fichiers, et un dépôt git déjà initialisé :

- **`Cargo.toml`**, le manifeste : le nom du paquet, sa version, l'édition du
  langage (voir le [chapitre I.1](../../introduction/versions/)), et ses
  dépendances, vides pour l'instant ;
- **`src/main.rs`**, le point d'entrée : un programme qui affiche
  `Hello, world!` ;
- **`.gitignore`**, qui écarte `target/`, le dossier où Cargo range tout ce
  qu'il construit.

```text
-- cargo run
   Compiling panier v0.1.0 (~/projets/panier)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.08s
     Running `target/debug/panier`
Hello, world!
```

`cargo run` compile, puis exécute. Le profil `dev` compile vite, sans
optimisation, avec les informations de débogage. `cargo build --release`
produit la version optimisée, dans `target/release/`.

## Un programme et une bibliothèque

Un paquet peut contenir une bibliothèque (`src/lib.rs`) et un ou plusieurs
programmes (`src/main.rs`, `src/bin/*.rs`). Le calcul va dans la
bibliothèque, pour être testé sans passer par la ligne de commande. Le
programme ne fait que lire les arguments et afficher.

La première version de la bibliothèque, avec les prix en `f64`
([`etapes/flottant/lib.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/premier-programme/etapes/flottant/lib.rs)) :

```rust
#[derive(Debug, PartialEq)]
pub struct Ligne {
    pub produit: String,
    pub quantite: u32,
    pub prix: f64,
}

pub fn lire_ligne(texte: &str) -> Result<Ligne, ErreurLigne> {
    let mut morceaux = texte.rsplitn(3, ':');
    let (Some(prix), Some(quantite), Some(produit)) =
        (morceaux.next(), morceaux.next(), morceaux.next())
    else {
        return Err(ErreurLigne::Format);
    };
    Ok(Ligne {
        produit: produit.to_string(),
        quantite: quantite
            .parse()
            .map_err(|_| ErreurLigne::Quantite(quantite.to_string()))?,
        prix: prix
            .parse()
            .map_err(|_| ErreurLigne::Prix(prix.to_string()))?,
    })
}

pub fn total(lignes: &[Ligne]) -> f64 {
    lignes.iter().map(|l| l.quantite as f64 * l.prix).sum()
}
```

Quelques traits du langage, que la partie II détaille :

- `pub` rend un élément visible hors du module ; tout est privé par défaut ;
- `#[derive(Debug, PartialEq)]` fait écrire au compilateur l'affichage de
  débogage et la comparaison (chapitre II.8) ;
- `lire_ligne` rend un **`Result`** : soit la ligne (`Ok`), soit une erreur
  (`Err`). Une erreur ne peut pas être ignorée par mégarde, et l'opérateur `?`
  la fait remonter à l'appelant (chapitre II.7) ;
- `let … else` déstructure, ou sort de la fonction si le motif ne correspond
  pas (chapitre II.6) ;
- `rsplitn(3, ':')` découpe en partant de la droite : un nom de produit peut
  contenir lui-même un deux-points.

Le programme ([`src/main.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/premier-programme/src/main.rs))
appelle la bibliothèque, et quitte avec le code 2 sur une ligne invalide :

```rust
for argument in env::args().skip(1) {
    match lire_ligne(&argument) {
        Ok(ligne) => lignes.push(ligne),
        Err(erreur) => {
            eprintln!("ligne « {argument} » refusée : {erreur}");
            process::exit(2);
        }
    }
}
```

## Le premier bug

```text
== 2. première version : les prix en f64
-- cargo run -q -- "Café en grains:3:10.10" "Filtre:1:0.20"
3 × Café en grains à 10.1 €
1 × Filtre à 0.2 €
total : 30.499999999999996 €
-- cargo run -q -- "Filtre:trois:4.50"
ligne « Filtre:trois:4.50 » refusée : quantité invalide : trois
(code de sortie : 2)
```

La ligne invalide est bien refusée. Mais le total vaut
`30.499999999999996 €` au lieu de 30,50 €. Un `f64` est un nombre à virgule
flottante binaire : 10,10 n'y a pas de représentation exacte, pas plus
qu'un tiers n'en a en décimal. L'erreur est minuscule, mais elle s'affiche,
elle s'accumule sur des milliers de lignes, et deux totaux « égaux » peuvent
ne pas l'être.

> [!WARNING]
> Ce n'est pas propre à Rust : Go, Java, Python et JavaScript donnent le même
> résultat avec leurs flottants. Un montant d'argent ne se stocke jamais en
> virgule flottante binaire : en centimes entiers, ou dans un type décimal.

Arrondir à l'affichage (`{:.2}`) masquerait le symptôme sans régler le
problème. La [page suivante](../test/) écrit d'abord un test qui le met en
évidence.
