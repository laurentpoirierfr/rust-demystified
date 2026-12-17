---
title: "III.2.3 Chemins et erreurs"
weight: 3
---

# III.2.3 Chemins et erreurs

## `Path` et `PathBuf`

Un chemin n'est pas une chaîne. Sous Linux, un nom de fichier est une suite
d'octets quelconque, pas forcément de l'UTF-8 ; sous Windows, une suite
d'unités UTF-16. Rust a donc ses propres types : `Path` (emprunté, comme
`&str`) et `PathBuf` (possédé, comme `String`), construits sur `OsStr`.

```text
-- rustc --edition 2024 refus/chemin_str.rs
error[E0308]: mismatched types
  --> refus/chemin_str.rs:10:14
   |
10 |     afficher(&chemin);
   |     -------- ^^^^^^^ expected `&str`, found `&PathBuf`
   |     |
   |     arguments to this function are incorrect
```

Pour passer d'un monde à l'autre : `chemin.to_str()` rend un `Option`
(`None` si le nom n'est pas en UTF-8), `chemin.display()` affiche en
remplaçant ce qui n'est pas affichable. Dans l'autre sens, toute fonction
qui accepte un chemin prend un `impl AsRef<Path>` : `&str`, `String` et
`PathBuf` conviennent tous.

Les chemins se manipulent par **composants**, jamais en concaténant des
chaînes avec « / ». Sortie du script [`demo.sh`](../lire/demo.sh) :
[`resultats.txt`](resultats.txt).

```text
== 3. chemins et erreurs
-- cargo run --release --bin importer -- ~/tmp/imports
-- chemin : fournisseurs/cafe-du-monde.csv
   parent Some("fournisseurs") · nom Some("cafe-du-monde.csv") · racine Some("cafe-du-monde") · extension Some("csv")
   sauvegarde : Some("cafe-du-monde.csv.bak")
```

`join` ajoute un composant avec le bon séparateur pour le système ;
`parent`, `file_name`, `file_stem` et `extension` rendent des `Option`,
car un chemin comme `/` n'a ni parent ni nom.

## Des erreurs qui disent où

Une `io::Error` seule dit « No such file or directory », sans dire quel
fichier. L'import l'enveloppe dans une erreur qui garde le chemin, le
numéro de ligne et le contenu fautif
([`src/lib.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/fichiers/src/lib.rs)) :

```rust
pub fn importer(chemin: &Path) -> Result<Vec<Produit>, ErreurImport> {
    let fichier = File::open(chemin).map_err(|source| ErreurImport::Ouverture {
        chemin: chemin.to_path_buf(),
        source,
    })?;
    let mut lecteur = BufReader::new(fichier);
    let mut tampon = String::new();
    let mut produits = Vec::new();
    let mut numero = 0;
    loop {
        tampon.clear();
        numero += 1;
        let lus = lecteur
            .read_line(&mut tampon)
            .map_err(|source| ErreurImport::Lecture {
                chemin: chemin.to_path_buf(),
                ligne: numero,
                source,
            })?;
        if lus == 0 {
            break;
        }
```

Quatre fichiers déposés par les fournisseurs :

```text
-- import : 5 produits, le premier Produit { reference: "REF-0000000", libelle: "Produit n°0", centimes: 100 }
-- …/prix.csv:3 : prix invalide : "REF-2;Filtre;0,20"
-- …/champs.csv:3 : 3 champs attendus : "REF-2;Filtre"
-- …/latin1.csv:2 : lecture impossible : stream did not contain valid UTF-8
-- …/absent.csv : ouverture impossible : No such file or directory (os error 2)
```

Chaque message suit la forme `fichier:ligne`, que les éditeurs savent
ouvrir directement. Le fichier en Latin-1 (« Théière » codé `E9`, `E8`) est
refusé à la lecture, ligne 2 : `read_line` vérifie l'UTF-8 (chapitre
III.1). Pour accepter ces fichiers, lire des octets (`read_until(b'\n')`)
et les convertir avec la crate `encoding_rs`.

Ici, l'erreur est écrite à la main, pour montrer ce qu'elle contient ;
`thiserror` (chapitre II.7) en écrirait l'essentiel.

## Ce qu'il faut retenir du chapitre

- **Lire ligne à ligne avec un `BufReader`** : même temps que tout charger,
  2,4 Mo au lieu de 36 Mo, quelle que soit la taille du fichier.
- **`read_line` avec un tampon réutilisé** évite une allocation par ligne.
- **Un `File` n'a pas de tampon** : sans `BufWriter`, `writeln!` fait un
  appel système par morceau, 8 millions pour un million de lignes, et va
  trente fois moins vite.
- **`flush()` explicite** : `Drop` ignore les erreurs d'écriture.
- **Un chemin n'est pas une chaîne** : `Path`, `PathBuf`, `join`, et
  `display()` pour l'afficher.
- **Une erreur d'entrée-sortie doit dire le fichier et la ligne.**
