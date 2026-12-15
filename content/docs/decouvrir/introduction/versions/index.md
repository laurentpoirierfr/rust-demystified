---
title: "I.1.3 Stabilité, éditions et versions"
weight: 3
---

# I.1.3 Stabilité, éditions et versions

## Une version toutes les six semaines

Rust 1.0 est sorti le 15 mai 2015. Depuis, une nouvelle version stable paraît
**toutes les six semaines**, quoi qu'il arrive : ce livre est écrit avec
Rust 1.100. Une fonctionnalité qui n'est pas prête attend simplement le train
suivant. Le code avance sur trois canaux (*channels*) :

| Canal | Contenu | Pour qui |
|---|---|---|
| `nightly` | construit chaque nuit, avec les fonctionnalités instables derrière des `#![feature(…)]` | ceux qui essaient ce qui vient |
| `beta` | la prochaine version stable, six semaines avant sa sortie | les tests de non-régression |
| `stable` | la version publiée | tout le monde |

La promesse est celle de la **stabilité sans stagnation** : un programme qui
compile sur une version stable compile sur les suivantes. Avant chaque
version, l'outil *crater* compile et teste la nouvelle version du compilateur
sur l'ensemble des paquets publiés sur crates.io, pour repérer ce qui
casserait. Les seules exceptions admises sont la correction d'un trou de
sûreté, ou un changement d'inférence de type minime, annoncé et mesuré.

## Les éditions

Un langage qui ne casse jamais rien finit pourtant par traîner ses erreurs de
jeunesse. Rust a une soupape : les **éditions**. Une édition peut réserver un
mot-clé, changer une règle de résolution, durcir un avertissement. Elle est
choisie **par paquet**, dans son `Cargo.toml` :

```toml
[package]
name = "introduction"
edition = "2024"
```

| Édition | Depuis | Ce qu'elle a changé, en bref |
|---|---|---|
| 2015 | Rust 1.0 | le langage d'origine |
| 2018 | Rust 1.31 | nouveau système de chemins des modules, `async` et `dyn` réservés |
| 2021 | Rust 1.56 | captures fines dans les closures, `IntoIterator` pour les tableaux |
| 2024 | Rust 1.85 | `gen` réservé, capture des durées de vie dans `impl Trait`, `unsafe extern` |

Chaque édition est détaillée dans la partie IV.

Le même fichier source peut donc être correct dans une édition et refusé dans
la suivante. Le script [`demo.sh`](demo.sh) compile
[`refus/gen.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/introduction/refus/gen.rs),
où une variable s'appelle `gen`, dans les éditions 2021 et 2024. Sortie
complète : [`resultats.txt`](resultats.txt).

```text
== rustc --edition 2021 refus/gen.rs
catalogue de génération 3
(code de sortie : 0)

== rustc --edition 2024 refus/gen.rs
error: expected identifier, found reserved keyword `gen`
 --> refus/gen.rs:4:9
  |
4 |     let gen = 3; // numéro de génération du catalogue
  |         ^^^ expected identifier, found reserved keyword
  |
help: escape `gen` to use it as an identifier
  |
4 |     let r#gen = 3; // numéro de génération du catalogue
  |         ++
```

Le compilateur propose lui-même la correction : l'**identifiant brut**
`r#gen`, qui désigne un identifiant même quand il est réservé. La commande
`cargo fix --edition` applique ce genre de correction à tout un paquet, avant
de changer d'édition.

## Deux éditions dans le même programme

Changer d'édition ne force personne à suivre. Un paquet en édition 2024 peut
dépendre d'une bibliothèque restée en 2015, et les deux sont compilés dans le
même exécutable. Dans l'exemple, la bibliothèque `ancienne`, écrite en
2015, a une fonction nommée `async`, mot ordinaire à l'époque
([`ancienne/src/lib.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/introduction/ancienne/src/lib.rs)) :

```rust
pub fn async(commande: u32) -> String {
    format!("confirmation de la commande {} mise en file", commande)
}
```

Le programme, en édition 2024, l'appelle par son identifiant brut
([`src/bin/editions.rs`](https://github.com/laurentpoirierfr/rust-demystified/blob/main/exemples/introduction/src/bin/editions.rs)) :

```rust
fn main() {
    println!("{}", ancienne::r#async(1042));
}
```

```text
== cargo run --bin editions (paquet 2024, bibliothèque 2015)
confirmation de la commande 1042 mise en file
(code de sortie : 0)
```

C'est ce qui permet à l'écosystème d'avancer sans se scinder : il n'y a pas
de « Rust 2 » incompatible avec « Rust 1 », comme Python 3 avec Python 2. Une
édition ne change que la surface du langage, que le compilateur traduit vers
une représentation commune.

> [!NOTE]
> Une bibliothèque peut annoncer la version minimale de Rust qu'elle exige,
> avec `rust-version = "1.100"` dans son `Cargo.toml`. Un projet peut fixer
> la version de son compilateur avec un fichier `rust-toolchain.toml`, que
> rustup respecte (chapitre I.4).

## Ce qu'il faut retenir du chapitre

- **Environ 70 % des failles graves sont des erreurs de mémoire.** Microsoft
  et Chromium arrivent au même chiffre, malgré les relectures et les outils.
- **Le ramasse-miettes règle la sûreté mémoire, pas l'aliasing.** En Go, le
  panier ne plante pas, mais la modification se perd sans bruit.
- **Plusieurs lecteurs ou un seul écrivain, jamais les deux.** Cette règle des
  emprunts, vérifiée à la compilation, refuse le bug du panier comme la course
  sur le dernier moulin.
- **Le contrôle ne coûte rien à l'exécution.** Pas de ramasse-miettes, une
  libération déterministe en fin de portée ; le prix se paie à la compilation
  et à l'apprentissage.
- **Rust évolue sans casser le code existant.** Une version toutes les six
  semaines, et des éditions choisies par paquet qui cohabitent dans un même
  programme.
